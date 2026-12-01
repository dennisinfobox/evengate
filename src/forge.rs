//! The hosting boundary: push a task's branch to a real repository and open a
//! pull request through the host's API. Like `llm`, this module is impure; the
//! resulting URL is recorded in `PrOpened`, so replay never calls the network.

use std::env;
use std::time::Duration;

use serde::{Deserialize, Serialize};

const DEFAULT_API_URL: &str = "https://api.github.com";
const TIMEOUT: Duration = Duration::from_secs(30);

/// Hosting configuration read from the environment for one project.
///
/// `push_url` is what the `git push` commands target. `repo` is the host's
/// `owner/name` identifier, not a path: the API needs it separately because the
/// push URL may be SSH or HTTPS while the API is always HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GitHost {
    pub push_url: String,
    pub repo: String,
    pub token: String,
    pub api_url: String,
}

/// Read the hosting configuration for `project`. `None` keeps the offline
/// per-task bare remote that v0 used, so an unconfigured run is unchanged.
pub fn config(project: &str) -> Result<Option<GitHost>, String> {
    config_from(project, |name| env::var(name).ok())
}

fn config_from(
    project: &str,
    get: impl Fn(&str) -> Option<String>,
) -> Result<Option<GitHost>, String> {
    let Some(template) = non_empty(get("EVENGATE_GIT_REMOTE")) else {
        return Ok(None);
    };
    let push_url = render(&template, project);
    reject_embedded_credentials(&push_url)?;

    let token = non_empty(get("EVENGATE_GIT_TOKEN")).ok_or(
        "EVENGATE_GIT_REMOTE is set but EVENGATE_GIT_TOKEN is missing; \
         hosting needs a token to open the pull request",
    )?;
    let api_url = non_empty(get("EVENGATE_GIT_API_URL"))
        .unwrap_or_else(|| DEFAULT_API_URL.to_string())
        .trim_end_matches('/')
        .to_string();
    if !(api_url.starts_with("https://") || api_url.starts_with("http://")) {
        return Err(format!(
            "EVENGATE_GIT_API_URL must start with http:// or https://, got `{api_url}`"
        ));
    }
    let repo = match non_empty(get("EVENGATE_GIT_REPO")) {
        Some(template) => render(&template, project),
        None => parse_repo(&push_url)?,
    };
    validate_repo(&repo)?;
    Ok(Some(GitHost {
        push_url,
        repo,
        token,
        api_url,
    }))
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn render(template: &str, project: &str) -> String {
    template.replace("{project}", project)
}

/// A credential in the push URL would be recorded verbatim by
/// `CommandExecuted`, so it is refused before git ever sees it. SSH user info
/// (`git@host`) is a username, not a secret, and stays allowed.
fn reject_embedded_credentials(url: &str) -> Result<(), String> {
    if let Some((scheme, rest)) = url.split_once("://") {
        let authority = rest.split('/').next().unwrap_or("");
        let Some((userinfo, _host)) = authority.rsplit_once('@') else {
            return Ok(());
        };
        let web = scheme.eq_ignore_ascii_case("http") || scheme.eq_ignore_ascii_case("https");
        if web || userinfo.contains(':') {
            return Err(
                "the git remote must not embed credentials: use an SSH remote or a \
                 credential helper, so the token never enters the event log"
                    .into(),
            );
        }
    }
    Ok(())
}

/// Extract `owner/name` from an SSH (`git@host:owner/name.git`), SSH URL
/// (`ssh://git@host/owner/name.git`), or HTTPS URL.
fn parse_repo(url: &str) -> Result<String, String> {
    let path = if let Some((_scheme, rest)) = url.split_once("://") {
        let (_authority, path) = rest.split_once('/').ok_or_else(|| {
            format!("cannot read owner/name from git remote `{url}`; set EVENGATE_GIT_REPO")
        })?;
        path
    } else if let Some((_host, path)) = url.split_once(':') {
        path
    } else {
        return Err(format!(
            "cannot read owner/name from git remote `{url}`; set EVENGATE_GIT_REPO"
        ));
    };
    let path = path.trim_end_matches('/');
    let path = path.strip_suffix(".git").unwrap_or(path);
    let mut parts = path.split('/').filter(|part| !part.is_empty());
    let owner = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("");
    if owner.is_empty() || name.is_empty() || parts.next().is_some() {
        return Err(format!(
            "cannot read owner/name from git remote `{url}`; set EVENGATE_GIT_REPO"
        ));
    }
    Ok(format!("{owner}/{name}"))
}

fn validate_repo(repo: &str) -> Result<(), String> {
    let allowed = |segment: &str| {
        !segment.is_empty()
            && segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'))
    };
    let mut parts = repo.split('/');
    let owner = parts.next().unwrap_or("");
    let name = parts.next().unwrap_or("");
    if !allowed(owner) || !allowed(name) || parts.next().is_some() {
        return Err(format!(
            "invalid repository `{repo}`; expected owner/name with letters, digits, `.`, `-`, or `_`"
        ));
    }
    Ok(())
}

/// Open a pull request for `branch` against `main` and return its web URL.
/// GitHub answers 422 when the branch already has an open pull request; that
/// is an idempotent retry, not an error, so the existing URL is looked up.
pub fn open_pull_request(
    host: &GitHost,
    branch: &str,
    title: &str,
    body: &str,
) -> Result<String, String> {
    let agent = agent();
    let url = format!("{}/repos/{}/pulls", host.api_url, host.repo);
    let request = NewPullRequest {
        title,
        head: branch,
        base: "main",
        body,
    };
    let response = agent
        .post(&url)
        .header("Authorization", format!("Bearer {}", host.token))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "evengate")
        .send_json(&request)
        .map_err(|e| format!("pull request request to {url} failed: {e}"))?;
    let status = response.status().as_u16();
    let text = response
        .into_body()
        .read_to_string()
        .map_err(|e| format!("cannot read the pull request response: {e}"))?;
    if (200..300).contains(&status) {
        let pull: PullRequest = serde_json::from_str(&text).map_err(|e| {
            format!(
                "the pull request response is not JSON: {e}: {}",
                snippet(&text)
            )
        })?;
        return Ok(pull.html_url);
    }
    if status == 422 {
        if let Some(url) = find_open(host, &agent, branch) {
            return Ok(url);
        }
    }
    Err(format!(
        "the pull request endpoint returned {status}: {}",
        snippet(&text)
    ))
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(TIMEOUT))
        .http_status_as_error(false)
        .build()
        .new_agent()
}

/// The host's merge commit for `pr_url`, or `None` while the pull request is
/// not merged (open, closed, or closed unmerged). `ev approve` uses this so a
/// hosted task records the commit the host actually created, not the local
/// project HEAD.
pub fn merged_commit(host: &GitHost, pr_url: &str) -> Result<Option<String>, String> {
    let number = pull_number(pr_url)?;
    let agent = agent();
    let url = format!("{}/repos/{}/pulls/{number}", host.api_url, host.repo);
    let response = agent
        .get(&url)
        .header("Authorization", format!("Bearer {}", host.token))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "evengate")
        .call()
        .map_err(|e| format!("pull request lookup {url} failed: {e}"))?;
    let status = response.status().as_u16();
    let text = response
        .into_body()
        .read_to_string()
        .map_err(|e| format!("cannot read the pull request response: {e}"))?;
    if !(200..300).contains(&status) {
        return Err(format!(
            "the pull request endpoint returned {status}: {}",
            snippet(&text)
        ));
    }
    let pull: PullRequestDetail = serde_json::from_str(&text).map_err(|e| {
        format!(
            "the pull request response is not JSON: {e}: {}",
            snippet(&text)
        )
    })?;
    if !pull.merged {
        return Ok(None);
    }
    pull.merge_commit_sha
        .filter(|commit| !commit.is_empty())
        .map(Some)
        .ok_or_else(|| "the host reported a merged pull request without a merge commit".to_string())
}

/// The trailing `/pull/<number>` in a recorded web URL.
fn pull_number(url: &str) -> Result<&str, String> {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    let path = path.trim_end_matches('/');
    let mut parts = path.rsplit('/');
    let number = parts.next().unwrap_or("");
    let kind = parts.next().unwrap_or("");
    if kind != "pull" || number.is_empty() || !number.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("cannot read the pull request number from `{url}`"));
    }
    Ok(number)
}

fn find_open(host: &GitHost, agent: &ureq::Agent, branch: &str) -> Option<String> {
    let owner = host.repo.split('/').next().unwrap_or("");
    let head = encode_query(&format!("{owner}:{branch}"));
    let url = format!(
        "{}/repos/{}/pulls?state=open&head={head}",
        host.api_url, host.repo
    );
    let response = agent
        .get(&url)
        .header("Authorization", format!("Bearer {}", host.token))
        .header("Accept", "application/vnd.github+json")
        .header("X-GitHub-Api-Version", "2022-11-28")
        .header("User-Agent", "evengate")
        .call()
        .ok()?;
    if !(200..300).contains(&response.status().as_u16()) {
        return None;
    }
    let text = response.into_body().read_to_string().ok()?;
    let pull: Vec<PullRequest> = serde_json::from_str(&text).ok()?;
    pull.into_iter().next().map(|pull| pull.html_url)
}

fn encode_query(value: &str) -> String {
    let mut encoded = String::with_capacity(value.len());
    for byte in value.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                encoded.push(byte as char);
            }
            _ => encoded.push_str(&format!("%{byte:02X}")),
        }
    }
    encoded
}

fn snippet(text: &str) -> String {
    const LIMIT: usize = 300;
    let text = text.trim();
    match text.char_indices().nth(LIMIT) {
        Some((cut, _)) => format!("{}...", &text[..cut]),
        None => text.to_string(),
    }
}

#[derive(Serialize)]
struct NewPullRequest<'a> {
    title: &'a str,
    head: &'a str,
    base: &'a str,
    body: &'a str,
}

#[derive(Deserialize)]
struct PullRequest {
    html_url: String,
}

#[derive(Deserialize)]
struct PullRequestDetail {
    merged: bool,
    #[serde(default)]
    merge_commit_sha: Option<String>,
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::thread;

    use super::*;

    fn env(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
        let pairs: Vec<(String, String)> = pairs
            .iter()
            .map(|(name, value)| (name.to_string(), value.to_string()))
            .collect();
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| key == name)
                .map(|(_, value)| value.clone())
        }
    }

    #[test]
    fn config_is_absent_without_a_remote() {
        assert!(config_from("hello", env(&[])).unwrap().is_none());
        assert!(config_from("hello", env(&[("EVENGATE_GIT_REMOTE", "  ")]))
            .unwrap()
            .is_none());
    }

    #[test]
    fn config_renders_the_project_and_derives_the_repository() {
        let config = config_from(
            "sum-cli",
            env(&[
                ("EVENGATE_GIT_REMOTE", "git@github.com:dennis/{project}.git"),
                ("EVENGATE_GIT_TOKEN", "secret"),
            ]),
        )
        .unwrap()
        .unwrap();
        assert_eq!(config.push_url, "git@github.com:dennis/sum-cli.git");
        assert_eq!(config.repo, "dennis/sum-cli");
        assert_eq!(config.api_url, DEFAULT_API_URL);
        assert_eq!(config.token, "secret");
    }

    #[test]
    fn config_honors_the_repo_and_api_overrides() {
        let config = config_from(
            "sum-cli",
            env(&[
                ("EVENGATE_GIT_REMOTE", "C:/remotes/{project}.git"),
                ("EVENGATE_GIT_TOKEN", "secret"),
                ("EVENGATE_GIT_REPO", "dennis/{project}"),
                ("EVENGATE_GIT_API_URL", "http://127.0.0.1:9/"),
            ]),
        )
        .unwrap()
        .unwrap();
        assert_eq!(config.repo, "dennis/sum-cli");
        assert_eq!(config.api_url, "http://127.0.0.1:9");
    }

    #[test]
    fn config_requires_a_token_a_repo_and_a_web_api_url() {
        let error = config_from(
            "hello",
            env(&[("EVENGATE_GIT_REMOTE", "git@github.com:dennis/{project}.git")]),
        )
        .unwrap_err();
        assert!(error.contains("EVENGATE_GIT_TOKEN"), "{error}");

        let error = config_from(
            "hello",
            env(&[
                ("EVENGATE_GIT_REMOTE", "file:///tmp/remotes/{project}.git"),
                ("EVENGATE_GIT_TOKEN", "secret"),
            ]),
        )
        .unwrap_err();
        assert!(error.contains("EVENGATE_GIT_REPO"), "{error}");

        let error = config_from(
            "hello",
            env(&[
                ("EVENGATE_GIT_REMOTE", "git@github.com:dennis/{project}.git"),
                ("EVENGATE_GIT_TOKEN", "secret"),
                ("EVENGATE_GIT_API_URL", "ftp://example.invalid"),
            ]),
        )
        .unwrap_err();
        assert!(error.contains("http"), "{error}");
    }

    #[test]
    fn config_refuses_credentials_in_the_push_url() {
        let error = config_from(
            "hello",
            env(&[
                (
                    "EVENGATE_GIT_REMOTE",
                    "https://x-access-token:ghp_secret@github.com/dennis/{project}.git",
                ),
                ("EVENGATE_GIT_TOKEN", "secret"),
            ]),
        )
        .unwrap_err();
        assert!(error.contains("must not embed credentials"), "{error}");

        let error = config_from(
            "hello",
            env(&[
                (
                    "EVENGATE_GIT_REMOTE",
                    "https://ghp_secret@github.com/dennis/{project}.git",
                ),
                ("EVENGATE_GIT_TOKEN", "secret"),
            ]),
        )
        .unwrap_err();
        assert!(error.contains("must not embed credentials"), "{error}");

        // An SSH username is not a secret.
        config_from(
            "hello",
            env(&[
                (
                    "EVENGATE_GIT_REMOTE",
                    "ssh://git@github.com/dennis/{project}.git",
                ),
                ("EVENGATE_GIT_TOKEN", "secret"),
            ]),
        )
        .unwrap();
    }

    #[test]
    fn parse_repo_reads_ssh_and_https_forms() {
        for url in [
            "git@github.com:dennis/sum-cli.git",
            "ssh://git@github.com/dennis/sum-cli.git",
            "https://github.com/dennis/sum-cli.git",
            "https://github.com/dennis/sum-cli",
            "git@github.com:dennis/sum-cli.git/",
        ] {
            assert_eq!(parse_repo(url).unwrap(), "dennis/sum-cli", "{url}");
        }
        for url in [
            "https://github.com/dennis",
            "https://github.com/dennis/a/b.git",
            "git@github.com:sum-cli.git",
            "/tmp/remote.git",
        ] {
            assert!(parse_repo(url).is_err(), "{url}");
        }
    }

    #[test]
    fn repo_validation_rejects_paths_and_whitespace() {
        assert!(validate_repo("dennis/sum-cli").is_ok());
        for repo in ["dennis", "dennis/", "/sum-cli", "dennis/a/b", "den nis/x"] {
            assert!(validate_repo(repo).is_err(), "{repo}");
        }
    }

    fn stub_server(
        responses: Vec<(&'static str, String)>,
    ) -> (String, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let handle = thread::spawn(move || {
            let mut seen = Vec::new();
            for (status, payload) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut line = String::new();
                reader.read_line(&mut line).unwrap();
                seen.push(line.trim().to_string());
                let mut content_length = 0usize;
                let mut authorized = false;
                loop {
                    let mut header = String::new();
                    if reader.read_line(&mut header).unwrap() == 0 {
                        break;
                    }
                    if header == "\r\n" || header == "\n" {
                        break;
                    }
                    if let Some((name, value)) = header.split_once(':') {
                        if name.trim().eq_ignore_ascii_case("content-length") {
                            content_length = value.trim().parse().unwrap();
                        }
                        if name.trim().eq_ignore_ascii_case("authorization") {
                            authorized = value.trim() == "Bearer secret";
                        }
                    }
                }
                let mut body = vec![0u8; content_length];
                reader.read_exact(&mut body).unwrap();
                if line.starts_with("POST ") {
                    let sent: serde_json::Value = serde_json::from_slice(&body).unwrap();
                    assert_eq!(sent["head"], "ev/sum-cli");
                    assert_eq!(sent["base"], "main");
                    assert_eq!(sent["title"], "Sum CLI");
                    assert!(authorized, "the API request must carry the token");
                }
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{payload}",
                    payload.len()
                );
                stream.write_all(response.as_bytes()).unwrap();
                stream.flush().unwrap();
            }
            seen
        });
        (format!("http://{addr}"), handle)
    }

    fn host(api_url: String) -> GitHost {
        GitHost {
            push_url: "git@github.com:dennis/sum-cli.git".into(),
            repo: "dennis/sum-cli".into(),
            token: "secret".into(),
            api_url,
        }
    }

    #[test]
    fn opens_a_pull_request_and_returns_its_url() {
        let (api_url, handle) = stub_server(vec![(
            "201 Created",
            r#"{"html_url":"https://github.com/dennis/sum-cli/pull/1"}"#.to_string(),
        )]);
        let url = open_pull_request(&host(api_url), "ev/sum-cli", "Sum CLI", "goal").unwrap();
        assert_eq!(url, "https://github.com/dennis/sum-cli/pull/1");
        let requests = handle.join().unwrap();
        assert_eq!(requests, vec!["POST /repos/dennis/sum-cli/pulls HTTP/1.1"]);
    }

    #[test]
    fn an_existing_pull_request_is_recovered_instead_of_failing() {
        let (api_url, handle) = stub_server(vec![
            (
                "422 Unprocessable Entity",
                r#"{"message":"A pull request already exists for dennis:ev/sum-cli."}"#.to_string(),
            ),
            (
                "200 OK",
                r#"[{"html_url":"https://github.com/dennis/sum-cli/pull/7"}]"#.to_string(),
            ),
        ]);
        let url = open_pull_request(&host(api_url), "ev/sum-cli", "Sum CLI", "goal").unwrap();
        assert_eq!(url, "https://github.com/dennis/sum-cli/pull/7");
        let requests = handle.join().unwrap();
        assert_eq!(
            requests,
            vec![
                "POST /repos/dennis/sum-cli/pulls HTTP/1.1",
                "GET /repos/dennis/sum-cli/pulls?state=open&head=dennis%3Aev%2Fsum-cli HTTP/1.1",
            ]
        );
    }

    #[test]
    fn a_rejected_request_reports_the_host_message() {
        let (api_url, handle) = stub_server(vec![(
            "401 Unauthorized",
            r#"{"message":"Bad credentials"}"#.to_string(),
        )]);
        let error = open_pull_request(&host(api_url), "ev/sum-cli", "Sum CLI", "goal").unwrap_err();
        assert!(error.contains("401"), "{error}");
        assert!(error.contains("Bad credentials"), "{error}");
        handle.join().unwrap();
    }

    #[test]
    fn merged_commit_reads_the_host_merge_sha() {
        let (api_url, handle) = stub_server(vec![(
            "200 OK",
            r#"{"merged":true,"merge_commit_sha":"9f2c1a"}"#.to_string(),
        )]);
        let commit =
            merged_commit(&host(api_url), "https://github.com/dennis/sum-cli/pull/7").unwrap();
        assert_eq!(commit.as_deref(), Some("9f2c1a"));
        let requests = handle.join().unwrap();
        assert_eq!(requests, vec!["GET /repos/dennis/sum-cli/pulls/7 HTTP/1.1"]);
    }

    #[test]
    fn an_unmerged_pull_request_has_no_merge_commit() {
        let (api_url, handle) = stub_server(vec![(
            "200 OK",
            r#"{"merged":false,"merge_commit_sha":null}"#.to_string(),
        )]);
        let commit =
            merged_commit(&host(api_url), "https://github.com/dennis/sum-cli/pull/7").unwrap();
        assert_eq!(commit, None);
        handle.join().unwrap();
    }

    #[test]
    fn a_merged_pull_request_without_a_sha_is_an_error() {
        let (api_url, handle) = stub_server(vec![(
            "200 OK",
            r#"{"merged":true,"merge_commit_sha":null}"#.to_string(),
        )]);
        let error =
            merged_commit(&host(api_url), "https://github.com/dennis/sum-cli/pull/7").unwrap_err();
        assert!(error.contains("without a merge commit"), "{error}");
        handle.join().unwrap();
    }

    #[test]
    fn merge_lookup_rejects_a_url_without_a_pull_number() {
        for url in [
            "https://github.com/dennis/sum-cli",
            "https://github.com/dennis/sum-cli/pull/",
            "https://github.com/dennis/sum-cli/pull/abc",
            "https://github.com/dennis/sum-cli/pulls/7",
        ] {
            assert!(pull_number(url).is_err(), "{url}");
        }
        assert_eq!(
            pull_number("https://github.com/dennis/sum-cli/pull/7/").unwrap(),
            "7"
        );
        assert_eq!(
            pull_number("https://github.com/dennis/sum-cli/pull/7?diff=split").unwrap(),
            "7"
        );
    }

    #[test]
    fn query_encoding_escapes_the_branch_separator() {
        assert_eq!(encode_query("dennis:ev/sum-cli"), "dennis%3Aev%2Fsum-cli");
    }
}
