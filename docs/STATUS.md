# Status

Last updated: 2026-12-02

**Phase:** v1 hosting. Hosting is opt-in: with `EVENGATE_GIT_REMOTE` set, `OpenPullRequest` pushes to a real repository and opens a GitHub pull request, recording its URL; unset keeps the offline bare remote. Spec is v0.31.

**Done since last handoff:**
- `src/forge.rs` reads `EVENGATE_GIT_REMOTE` (`{project}` template), `EVENGATE_GIT_TOKEN`, optional `EVENGATE_GIT_REPO` and `EVENGATE_GIT_API_URL`, pushes `main` + `ev/<project>`, posts the pull request, reuses an existing open one on `422`, and records `html_url` in `PrOpened`.
- The token only travels in the `Authorization` header; a push URL with embedded credentials is refused before git runs, so `CommandExecuted` cannot record it. Self-edits keep the local bare remote.
- `tasks/deepseek-smoke` remains merged with its evidence committed (`4be301f`); the queue is empty.
- Tests: 149 per target, including 11 forge tests and a hosted push/API integration test. `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.
- Docs: spec v0.31 (§6.2, §7.4, §7.10, §13.3, §13.4, §12), README, ADR-0040.

**In flight:** nothing.

**Next:**
1. Owner decision: create an empty private repository and a token, export `EVENGATE_GIT_REMOTE`/`EVENGATE_GIT_TOKEN`, and run one generated task end-to-end to prove the hosted flow.
2. Optional slice: `ev approve` currently records the human decision without checking the host; tie the recorded merge to the host's merged pull request (merge commit) if that evidence matters.

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
