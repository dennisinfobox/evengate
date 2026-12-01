# Decisions

Append-only. Newest at the bottom. One entry per real decision; do not edit past entries — supersede them with a new one.

Format:

```
## ADR-NNNN — Title
Date: YYYY-MM-DD
Status: accepted | superseded by ADR-NNNN
Decision: one sentence.
Why: the constraint that forced it.
Rejected: alternatives and why they lost.
```

---

## ADR-0001 — Repository documentation is English-only
Date: 2026-11-24
Status: accepted
Decision: All repository artifacts — docs, specs, ADRs, comments, commit messages, status notes — are written in English, regardless of the language used in conversation.
Why: Mixed-language documentation fragments search, diffing, and agent context; English is the common denominator for tooling and future contributors.
Rejected: Bilingual docs (duplication drifts); Russian-only (narrows tooling and audience).

## ADR-0002 — Documentation layout: spec, status, decisions, contract
Date: 2026-11-24
Status: accepted
Decision: Design truth lives in `docs/spec.md`; session handoff in `docs/STATUS.md`; rationale in `docs/DECISIONS.md`; agent/contributor rules in `AGENTS.md`; `README.md` is the human entry point only.
Why: One owner per kind of information prevents divergence. `STATUS.md` is rewritten each session; specs and ADRs change only deliberately.
Rejected: Single monolithic document (status churn pollutes design history); wiki/issue-tracker-only (outside the repo, not versioned with the code).

## ADR-0003 — Sandbox: Docker with a locally built Rust image
Date: 2026-11-24
Status: accepted
Decision: Gates run in Docker containers from `evengate-sandbox:1.100`, built once from `sandbox/Dockerfile`. Containers run with `--network=none`, a bind mount of a throwaway copy of the project, a 300 s timeout, and 1 MiB output caps.
Why: Docker is available on the target Windows machine, unlike `bwrap`. The official `rust:1.100` image ships without clippy and rustfmt, so those components are installed at image-build time and never at gate time; gates therefore stay offline and repeatable.
Rejected: `bwrap` (Linux-only); pulling the official image per gate (no clippy/rustfmt); installing components during a gate (needs network, breaks determinism).

## ADR-0004 — v0 pull requests are pushed branches in a local bare repository
Date: 2026-11-24
Status: accepted
Decision: `OpenPullRequest` commits the generated project on a branch named `ev/<project>` and pushes it to `tasks/<task>/artifacts/remote.git`; the `PrOpened` event records a `file://` URL with the branch. Git hosting (open question 3 in the spec) stays out of the kernel until week 3.
Why: The seed kernel must run offline and deterministically. A local bare remote exercises the real git CLI path — branch, commit, push — without credentials, network, or repository-creation APIs.
Rejected: GitHub API (adds network, tokens, and a repo-creation side effect to the kernel); `git request-pull` files (not a branch that can be reviewed or merged).

## ADR-0005 — Concurrency: task-level parallelism behind a coordination layer
Date: 2026-11-25
Status: accepted
Decision: v0 stays strictly sequential. Future parallelism runs N independent per-task state machines and adds only a coordination layer — a factory-level `factory.jsonl`, task claiming, a shared budget/rate limiter, and per-task git worktrees — leaving `Event`, `State`, `Command`, `reduce`, and `next_command` unchanged.
Why: Each task is already an independent event-sourced aggregate with its own log and replay, so the existing design parallelizes at the task boundary without touching schemas. A global sequence number would be a coordination point with no consumer; per-task order, wall-clock timestamps, and explicit `TaskDependsOn` events suffice. Building the scheduler before two `ev` processes run in two worktrees would automate an unproven design.
Rejected: Global event log or sequence number (serializes independent tasks, no consumer); reworking per-task logs (unnecessary); scheduling two workers on one task, cross-task dependencies, and distributed workers (each is a separate spec, out of scope for v0 and v1).

## ADR-0006 — Agent output is a JSON file manifest over an OpenAI-compatible endpoint
Date: 2026-11-27
Status: accepted
Decision: Every `LlmClient` returns a `{"files": {"relative/path": "contents"}}` manifest; the executor validates it, replaces `project/`, and only then runs gates. `LiveClient` speaks OpenAI-compatible chat completions configured entirely by environment variables; `TemplateClient` stays the deterministic offline default, and `RecordedClient` replays logged responses only when the role and prompt hash match.
Why: Gates judge files, not prose, so the agent boundary must produce a project tree in one recorded, bounded, diffable answer. A path→contents manifest is trivial to validate and record verbatim; the OpenAI-compatible wire format keeps spec §13.1 (provider and budget) a configuration decision, while `ureq` keeps the control plane blocking and free of an async runtime.
Rejected: Unified diffs (need a repository-state contract and fail opaquely); tool-call loops (scheduler-like complexity and more hidden state for no v0 consumer); hardcoding one vendor's API (forecloses §13.1); keeping the template copy outside the agent boundary (would leave response recording with no production consumer).

## ADR-0007 — ReviewAgent is a mandatory fourth gate that reviews the project tree
Date: 2026-11-27
Status: accepted
Decision: `ReviewAgent` is the last mandatory v0 gate. It runs after `Compiles`, `TestsPass`, and `LintsClean`, sends the task spec plus every project text file (excluding `.git` and `target`) to the Reviewer model, records the request and raw response as `AgentInvoked`/`AgentResponded` with role `reviewer`, and maps `{approve, issues[]}` to `Pass` or `Fail`. A withheld approval stops the run for a human immediately instead of re-asking the same tree; an unusable verdict becomes `NeedsHuman`. Without a model the gate refuses to run, and the task resumes at this gate once one is configured.
Why: The spec's gate table requires an LLM-backed review before the PR, and gates must judge the real artifact rather than the executing agent's summary. Re-sending a rejected artifact to the same model burns tokens without changing the artifact, so the human is the next step; recording the verdict and its token usage keeps replay deterministic and cost visible. A missing model must never become an implicit approval.
Rejected: A unified-diff input (needs a base tree that does not exist before the PR is opened, and adds a second artifact contract); automatic executor re-invocation on review failure (needs a revision phase and feedback-in-prompt plumbing; not in this slice); treating `TemplateClient` as a reviewer (self-certification by the executing agent); retrying the review gate (same artifact, extra cost, nondeterministic verdict).

## ADR-0008 — Gate failure recovery is a bounded, human-initiated revision
Date: 2026-11-27
Status: accepted
Decision: A task blocked by a gate (a verdict still failing after `MAX_GATE_ATTEMPTS`, or a review rejection) accepts `RevisionRequested` only in `Verifying`. The reducer snapshots the non-passing verdicts plus optional human guidance into `State`, clears all gate verdicts and attempt counters, increments a revision counter, and enters `Revising`; `next_command` re-invokes the executor once with those failures in its context, and the response returns the task to `Verifying` so every gate reruns on the new tree. Revisions are capped at `MAX_REVISIONS = 2`. `HumanAbandoned` ends any non-terminal task without a PR; `TaskAbandoned` stays the consequence of a human PR rejection.
Why: A blocked run with no path forward leaves the only recovery outside the event log (deleting state, editing files by hand). Revision keeps the loop inside the same contract: the executor is still the only producer of the artifact, the gates re-judge it, and the human decides when to spend another round. Snapshotting the verdicts in the reducer makes the re-invocation prompt a pure function of state and keeps replay byte-identical. Clearing attempts per revision is safe only because the revision count is bounded; together they cap total retries.
Rejected: Automatic re-invocation without a human event (the gate would become advisory and burn tokens indefinitely); carrying stale gate verdicts across revisions (the executor might replace the tree while the old passes still count); unbounded revisions (a broken template or endpoint could loop forever); a separate `RetryGate` command that resends the same tree (the review verdict is about the artifact, not the request); editing `project/` by hand between runs (unrecorded state outside the log).

## ADR-0009 — Committed task logs keep absolute home paths
Date: 2026-11-27
Status: accepted
Decision: `tasks/<task>/events.jsonl` and `state.json` may contain absolute paths from the owner's machine, such as `C:\Users\Dennis\...`, in recorded command output. These paths are not treated as sensitive and stay in the repository history. The pre-push scan still blocks API keys, tokens, private keys, passwords, credential files, and authenticated URLs.
Why: The event log is the evidence of a run and must replay byte-identically; rewriting recorded paths would either alter that evidence or require a history rewrite. A local username alone is low risk in the owner's personal repository, and the generated `project/` and `artifacts/` trees that produce most paths are already gitignored.
Rejected: Rewriting history and force-pushing (breaks every clone and commit SHA for a username); excluding logs from git (loses the replay evidence and `git log` trace); normalizing paths at write time (changes recorded command output and diverges from what the process actually printed).

## ADR-0010 — Lessons travel from the review verdict into the next executor prompt
Date: 2026-11-27
Status: accepted
Decision: The review protocol gains `lessons: [String]` (3–5 bullets). When the reviewer returns lessons, the executor writes `lessons/<task-id>.md` under the lessons root (`lessons/` in the working directory by default, `EVENGATE_LESSONS_DIR` overrides), overwriting the file on a revision. Executor prompt assembly reads the five most recent `*.md` files, newest first by modification time with file-name ties, and renders them under `# Lessons from previous tasks` with an explicit statement that the current spec and constraints win. No new event is added: the raw verdict stays in `AgentResponded`, which is the log source for the file. `rules/<project>.md` and `codebase-map.md` remain future slices.
Why: The reviewer is already the critic that judges the artifact, so asking it for lessons costs no extra call and keeps one agent boundary. Lessons must outlive `project/`, which is gitignored and replaced on every revision, so they live in a separate versioned directory. Recording the raw verdict preserves replay: `ev replay` stays a pure fold, while an execution replay can rebuild the file. Recency is the spec's designated order for v0; reading mtimes happens only in the impure executor, never in `reduce` or `next_command`.
Rejected: A separate planner call for lessons (extra tokens and a second protocol for the same critic); a `LessonRecorded` event (duplicates the verdict already in `AgentResponded` and has no state-machine consumer); writing lessons inside `project/` (destroyed by every revision and gitignored); a similarity index (spec defers it); ordering lessons by task id or a global counter (no global order exists without a coordination layer).

## ADR-0011 — Execution replay rebuilds project/ and lessons from the log
Date: 2026-11-27
Status: accepted
Decision: `ev materialize <task-dir>` applies `AgentResponded` events in log order to disk: each executor manifest replaces `project/`, and the last usable reviewer verdict rewrites `lessons/<task-id>.md`. It never calls a model, spawns a process, mutates `state.json`, or appends events.
Why: `project/` and the lesson file are gitignored derivatives of the log, so a fresh clone must be able to reproduce the artifact a human reviewed without spending tokens or trusting a hand-edited directory. Keeping it a separate command preserves the pure-fold contract of `ev replay`: replay proves state equality, materialize proves artifact equality. The executor already owns manifest validation and lesson writing, so reconstruction uses the same code path as the live run.
Rejected: Extending `ev replay` with side effects (makes the determinism check depend on disk state and weakens the name); rebuilding from `CommandExecuted` output (contains compiler noise, not the manifest); recording a separate materialized event (duplicates the log and has no reducer consumer); requiring the network or a model (defeats the purpose of deriving from the log).

## ADR-0012 — Gate containers are read-only and resource-capped
Date: 2026-11-28
Status: accepted
Decision: Every gate container runs with `--init`, `--network=none`, `--read-only`, a read-only project bind mount, a 1 GiB executable `/tmp` tmpfs, `--memory`/`--memory-swap` 2 GiB, `--pids-limit` 256, `--cpus` 2, `--cap-drop=ALL`, and `no-new-privileges`. Memory, CPU, and PID caps are overridable with `EVENGATE_SANDBOX_MEMORY`, `EVENGATE_SANDBOX_CPUS`, and `EVENGATE_SANDBOX_PIDS`.
Why: Model-generated crates are untrusted code. The existing no-network, timeout, and output caps did not stop a build script or test from consuming host memory, forking without bound, spinning every core, or writing outside the disposable copy. A read-only root and project mount leave a bounded tmpfs as the only writable surface, and dropping capabilities removes privileged operations a root process in the container would otherwise retain. Docker 27 on the target Windows host accepts these flags, and a real `cargo test`/`cargo clippy` run passes with them.
Rejected: Leaving the rootfs writable (a build script can modify the image layer or `/etc`); a writable project mount (tests can mutate the artifact outside the log); swap instead of a hard memory cap (hides pressure and slows the host); per-gate bespoke limits (one policy, environment-overridable); `bwrap`/`firejail` (Linux-only, ADR-0003).

## ADR-0013 — Project rules are prompt context for the executor and the reviewer
Date: 2026-11-28
Status: accepted
Decision: The executor and the review gate read `rules/<project>.md` at prompt-assembly time, where `<project>` is the spec-title slug and the root is `rules/` or `EVENGATE_RULES_DIR`. A present file becomes a `# Project rules` section after the task spec; a missing or blank file adds nothing; an unreadable file fails the invocation. Rules are never cached in `State`.
Why: Rules are human-authored project constraints, so a task must see them on first generation and on every revision, and the critic that approves the artifact must check the same constraints. Reading them inside the impure executor keeps `machine.rs` and `state.rs` pure, adds no event, and lets a human edit apply to the next invocation while the recorded prompt hash still proves which prompt produced the response. `codebase-map.md` stays out because v0 has no planner consumer.
Rejected: Storing rules in `State` (needs an event and a reducer rule for external, editable configuration); folding rules into `Spec` (breaks the immutable spec input and forces log rewrites when a rule changes); executor-only wiring (the reviewer could approve an artifact that violates a project rule); a `RuleRead` event (no reducer consumer and duplicates the file); silently ignoring an unreadable rules file (a gate-adjacent constraint must fail loudly).

## ADR-0014 — Lesson promotion pauses the task before its PR
Date: 2026-11-28
Status: accepted
Decision: After a review writes lessons, the executor counts each canonical lesson once per lesson file across `lessons/*.md` and records `LessonRepeated` for counts of at least 3 that are not already bullets in `rules/<project>.md`. The reducer stores those counts. Once every gate passes, `machine.rs` emits `RequestHumanReview` with artifact kind `promotion` before `OpenPullRequest`. `ev promote` appends the lesson to `rules/<project>.md` and records `LessonPromoted`; `ev dismiss` records `LessonDismissed` only. One lesson is decided per invocation, in canonical key order; the task then asks for the next decision or continues.
Why: The spec requires a human decision on repeated lessons and the machine is pure, so repetition must reach `State` through events. Counting in the impure executor can see every task's lesson file; recording only the aggregate keeps `reduce` free of I/O and replay a pure fold. Pausing after the gates means the artifact already exists and no tokens are spent after the proposal. `RequestHumanReview` already means "stop for a human", so reusing it keeps one interaction path. Dismissal is task-scoped because per-task logs have no factory projection (ADR-0005); the next task proposes an unpromoted lesson again.
Rejected: Counting inside `reduce` (reads files, breaks purity and byte-identical replay); a global promotion log (coordination layer out of scope, ADR-0005); writing `rules/` automatically (promotion is a human decision); a separate `Promote` command variant (duplicates the review stop and its CLI path); appending dismissed lessons to rules (would make them binding prompt content); blocking before the review gate (the decision could change the rules after a review call was already paid for).

## ADR-0015 — The seed-kernel hello log is frozen historical evidence
Date: 2026-11-28
Status: accepted
Decision: `tasks/hello` stays in the repository unchanged as the record of the week-1–2 seed run. Its committed `state.json` is not regenerated, and `ev replay tasks/hello` reports the `merged without passed gates and human approval` anomaly because the log predates the mandatory `ReviewAgent` gate (ADR-0007). The byte-identical replay guarantee is scoped to the reducer that produced the snapshot; a later gate-set change surfaces as an anomaly, never as a rewritten snapshot.
Why: The log is the first end-to-end proof of the name — template, sandbox gates, PR, human merge — and deleting or overwriting it destroys the only record of that milestone. Regenerating it needs a live reviewer, spends tokens, and contradicts the task's own spec ("No review agent") while replacing the historical snapshot with a different run. Appending a synthetic `ReviewAgent` pass would be gate circumvention by definition. Replaying the log remains a pure fold; the mismatch is the honest signal that the mandatory gate set grew.
Rejected: Regenerating the snapshot with a live model (cost, credentials, and it replaces evidence with a new artifact); appending a `review_agent` pass event (fabricated completion, violates "gates define completion"); deleting the task (loses the seed-run record); grandfathering tasks by creation time (weakens the mandatory gate set for every future replay).

## ADR-0016 — Lesson repetition is lexical similarity, not exact text
Date: 2026-11-28
Status: accepted
Decision: `count_lessons` groups bullets by the Dice coefficient of their stemmed content-token sets (threshold 3/5), after lowercasing, dropping stopwords and generic advice framing, and folding simple English plurals. A negation (`not`, `no`, `never`, `avoid`, `cannot`) on one side and not the other blocks a match. A group counts once per task file; its representative is the exact spelling found in the most files, ties broken by canonical key. Rule deduplication, the "already promoted" check, and `--lesson` selection use the same matcher. This supersedes the exact-text sentence in ADR-0014.
Why: exact canonical matching required three independent reviews to emit a byte-identical sentence, which made the promotion pause practically unreachable — the reviewer sees the spec and artifact, not prior lessons, so it has no reason to repeat wording. Paraphrases are the normal case. Lexical grouping makes the designed feedback loop observable without a model, a vector index, or a new crate, and promotion stays a human decision, so a false merge is reviewed rather than applied.
Rejected: exact matching (never fires in practice); lowering `PROMOTION_THRESHOLD` to 2 (changes how much evidence a rule needs and still misses paraphrases); embeddings or an external NLP crate (network, dependency budget, non-determinism, and the vector store the spec defers); a full stemming algorithm (more surface for false merges than the conservative plural fold needs); transitive single-linkage clustering (a chain of weak overlaps can merge unrelated advice, so each group is anchored to its most-supported spelling).

## ADR-0017 — The review agent sees recent lessons and reuses their wording
Date: 2026-11-28
Status: accepted
Decision: The review prompt carries the five most recent `lessons/*.md` files — the same section the executor sees — and instructs the reviewer to copy an earlier lesson's text exactly when it still applies. New issues still get new wording.
Why: Promotion counts a lesson across tasks, but the reviewer's information set did not include prior lessons, so it reworded every observation. Three real runs produced three lesson files with a maximum cross-file Dice of 0.44, so the promotion pause never fired. Repetition is only meaningful if the critic knows what has already been said; verbatim reuse also keeps the promoted rule stable instead of choosing one paraphrase arbitrarily. The reviewer still judges the current artifact, not the earlier verdicts, and the current spec and rules win.
Rejected: Relying on lexical similarity alone (real paraphrases are too divergent — measured); a lower threshold (it would approach 0.2 and merge distinct advice); semantic embeddings (dependency, network, non-determinism, and the deferred vector store); letting the executor copy lessons (the critic, not the executor, owns the lesson verdict); a per-prior-lesson "still applies" boolean in the response schema (changes the contract and needs a merge rule for the promoted text).

## ADR-0018 — LiveClient requests JSON object responses
Date: 2026-11-28
Status: accepted
Decision: Every `LiveClient` request sets `response_format: {"type":"json_object"}`. Both roles already promise one JSON object; the server now enforces it.
Why: Local OpenAI-compatible servers emitted JSON with unescaped quotes inside Rust source (`println!("{}", sum)`), so the manifest could not parse and no event was recorded. JSON mode constrains decoding at the server and fixed it without post-processing model text. The field is standard in the OpenAI-compatible wire format; providers that ignore it behave as before.
Rejected: Repairing invalid JSON client-side (cannot distinguish a structural quote from a content quote); retrying until the model escapes correctly (nondeterministic and wasteful); base64 or a line envelope for file contents (larger protocol change for the same result); making JSON mode optional (both roles require JSON, so there is no case for off).

## ADR-0019 — FormatClean is the fourth deterministic gate
Date: 2026-11-28
Status: accepted
Decision: `GateId::FormatClean` runs `cargo fmt --check` in the sandbox, after `LintsClean` and before `ReviewAgent`. The mandatory v0 set grows to five gates. The repository tree is rustfmt-clean under the pinned 1.100 toolchain, and `gate.rs` tests assert the command, slug, label, diff-line failure detail, and that the mandatory set only grows.
Why: Formatting is deterministic, offline, and cheap, and `cargo fmt --check` prints the first offending location, which is useful revision feedback. The sandbox image already installs rustfmt at build time (ADR-0003), so the gate needs no image, network, or dependency change. This is the first Month 2 self-edit.
Rejected: Running `cargo fmt` without `--check` (a gate must judge, never mutate the artifact); folding formatting into clippy (clippy does not check rustfmt output); formatting inside the executor (the executing agent would be marking its own work); a separate formatting service or tool (new dependency for a command already in the image).

## ADR-0020 — Gate sets are recorded per task, and drift needs a reasoned override
Date: 2026-11-28
Status: accepted
Decision: `TaskCreated` records the mandatory gate set in force (`gates`). `State.gates` carries that set for the task and `machine.rs` iterates it; logs written before the field fold to `LEGACY_V0` (the pre-`FormatClean` four) and serialize without the field, so replay stays byte-identical. Every phase change resets `State.phase_invocations`, and `next_command` stops with `RequestHumanReview` after `MAX_AGENT_INVOCATIONS_PER_PHASE = 5`. A task whose recorded set differs from the running binary's `MANDATORY_V0` cannot reach `Finalize { Merged }` on a bare approval: `ev approve --reason <text>` records `HumanApproved { reviewer, reason }`, the only override. A test asserts `LEGACY_V0` remains a subset of `MANDATORY_V0`.
Why: Adding `FormatClean` to a global list would have made every previously merged log fail `all_mandatory_passed`, turn its `Merged` event into an anomaly, and break the byte-identical replay guarantee. Recording the set in the event is the event-sourced answer: a task is judged by the gates it was created under, and gate-set history becomes explicit instead of implicit in the binary. The subset test is what rejects a self-edit that removes a historical gate: the artifact's own `TestsPass` gate fails. The reasoned approval is the merge-time guard for any drift the test cannot see, with no silent reconciliation. The per-phase counter is derived by the reducer, reset on every transition, and omitted when zero, so committed terminal snapshots and old logs stay unchanged.
Rejected: Reinterpreting old logs under the current set (breaks replay and rewrites evidence); recording a separate `GateSetVersion` event (duplicates `TaskCreated` and adds a second reducer input); making every approval carry a reason (noise, since only a real set difference needs one); keeping the counter in the executor (would break the pure `next_command` contract); diffing the artifact in `machine.rs` to detect gate edits (the machine has no base tree and the executor cannot certify its own artifact); relying on review alone (a gate weakening would be invisible to the machine and to replay).

## ADR-0021 — Self-edit tasks are marked by `## Target` and start from a repository copy
Date: 2026-11-28
Status: accepted
Decision: `Spec` gains an optional `target` list parsed from a `## Target` section. A target equal to `src` or starting with `src/` makes the task a self-edit. On its first invocation the executor finds the nearest ancestor of the task directory that contains `.git`, `Cargo.toml`, and `src/`, copies that repository into `project/` (skipping `.git`, `target`, `.tmp`, and generated `tasks/*/project` and `tasks/*/artifacts`), and sends the copied tree to the model. The prompt requires the complete tree back because the manifest replaces `project/`; the offline `TemplateClient` refuses the task. Targets must exist in the copy. Empty targets serialize like a legacy spec, so old logs replay byte-identically.
Why: The self-edit workflow needs a base artifact, and the event log must record how the task was classified. Deriving the base from the task directory rather than the caller's working directory keeps the copy deterministic and independent of where `ev` is invoked. A spec field is recorded inside `TaskCreated`, unlike an environment variable or CLI flag, so replay reaches the same conclusion. The copy is the separate checkout the gates judge: `project/` is gitignored and disposable, and the live tree is never mutated. Refusing `TemplateClient` prevents a self-edit from silently replacing the repository with `templates/bin`.
Rejected: An `EVENGATE_SELF_EDIT` environment variable or `--self-edit` flag (unrecorded, so replay could not reconstruct the decision); inferring a self-edit from the project slug (magic and easy to rename); copying from the process working directory (breaks when `ev` runs from another directory); keeping the live tree as `project/` (gates would mutate the repository); overlay manifests with deletions (needs a base-tree contract in the log; a full-tree manifest keeps `materialize` self-contained); refusing without a model but still seeding (leaves a misleading checkout after a failed run).

## ADR-0022 — The sandbox image pre-fetches Evengate's locked dependencies
Date: 2026-11-28
Status: accepted
Decision: `sandbox/Dockerfile` is built with the repository root as context, installs clippy and rustfmt, then runs `cargo fetch --locked` in `/opt/evengate-deps` against `Cargo.toml` and `Cargo.lock`. `.dockerignore` excludes `.git`, `.tmp`, `target`, and generated task trees. Gate containers remain `--network=none` with `CARGO_NET_OFFLINE=true`. `validate_path` also rejects `:` so a Windows drive prefix is rejected identically on Linux.
Why: A self-edit gate compiles Evengate, whose sources depend on `serde`, `serde_json`, and `ureq`; the previous image had an empty registry and failed with `no matching package named serde found`, so the self-edit path could not reach a gate. Fetching at image-build time is the only place network is available while gates stay offline and repeatable. The cross-platform colon check surfaced because the same tests now run in Linux. Updating the build context is required for the image to see the manifests.
Rejected: Running self-edit gates on the host (breaks the sandbox invariant and pushes network into the gate); mounting the host cargo registry (environment-specific and non-reproducible); vendoring crates into `project/` (huge manifests, binary-ish files in the PR, and review noise); allowing network during gates (nondeterministic); accepting the failing test on Linux (the artifact's own `TestsPass` gate would block every self-edit).

## ADR-0023 — Self-edits record a base tree and return partial manifests
Date: 2026-11-28
Status: accepted; supersedes the full-tree requirement in ADR-0021
Decision: `ev run` records the repository tree as `SelfEditBase` immediately after `TaskCreated`, before any model call, excluding `.git`, `target`, `.tmp`, and generated task trees. The executor prompt carries only the `## Target` files plus a repository path map; the model returns only the changed files. A self-edit manifest overlays `project/` instead of replacing it, and deletions are unsupported in v0. `ev materialize` writes `SelfEditBase` first and then overlays every executor manifest. The review prompt carries the repository path map and only the files that differ from the base. The offline `TemplateClient` still refuses self-edits.
Why: The full-tree protocol was unusable with the available local model. The repository prompt was about 414 KB (roughly 103k tokens) while `qwen2.5-coder:14b` has a 32k context, and the required full-tree response exceeds any practical output budget even on a 131k-context model. Recording the base in the log keeps materialization independent of the live checkout, while a target-scoped prompt and partial response fit the model and keep the log small. Overlay semantics match "edit these files"; rejecting deletions is an explicit v0 limit rather than a silent data-loss path.
Rejected: Keeping the full-tree protocol and using a hosted model (not available in the runtime and still expensive for a 400 KB echo); scoping only the prompt while replacing the tree (would delete every unlisted file); ambient base reconstruction from the live repository (not replayable after the repository moves); deleting files through the manifest (needs a second response field and a deletion policy; deferred); silent partial replacement (a stale artifact without a recorded base).

## ADR-0024 — A self-edit PR commits the base tree before the change
Date: 2026-11-28
Status: accepted
Decision: When a self-edit opens its PR and `project/` has no Git history yet, the executor moves the edited tree aside, writes the recorded `SelfEditBase` files into `project/`, initializes Git, and commits that tree on `main` as `ev: initialize <project>`. It then clears the worktree (keeping `.git`), restores the edited tree, checks out `ev/<project>`, and commits the change. Generated projects keep the existing empty base commit. `git diff main..ev/<project>` therefore contains only the self-edit.
Why: An empty base made every self-edit PR a repository-sized addition, so the human could not review the change. The base tree is already in the event log (ADR-0023), so the base commit is reproducible from the log and needs no live checkout. Reusing the existing push path keeps one PR implementation.
Rejected: Keeping the empty base (unreviewable diff); creating the base commit from the live repository (drifts from the recorded base and breaks replay); pushing only a patch file (not a branch that can be reviewed or merged); a separate `git worktree` per task (more moving parts for one commit).

## ADR-0025 — A single-file self-edit returns plain text, not JSON
Date: 2026-11-28
Status: accepted
Decision: When a self-edit has exactly one `## Target` that names an existing file, the request switches to `RequestFormat::SingleFile`: the system prompt becomes a strict code-editor instruction, the prompt hash includes the format, the user prompt asks for that file's complete contents and nothing else, and the request omits `response_format`, because a JSON-mode constraint forced the model to answer `{}`. The response is treated as the file, with an optional Markdown fence unwrapped and a trailing newline ensured. A directory target or several targets keeps the JSON manifest and the default system prompt. `ev materialize` applies the same rule from the recorded base.
Why: The first real self-edit with `qwen2.5-coder:14b` returned a truncated JSON manifest. The value ended at the first unescaped quote in `#[serde(default, skip_serializing_if = "Vec::is_empty")]`; the parser accepted the resulting valid-but-short string and the artifact failed at `cargo check` with an unclosed delimiter. JSON escaping of Rust attributes is the fragile part, and Ollama ignored `response_format`. Plain text has no escaping layer and fits the single-file case. The deterministic gates still judge the result.
Rejected: Relying on JSON mode (the local server ignored it); a stronger escaping instruction (probabilistic, and the model failed at the first quote); a custom diff protocol (still needs quoting or a parser); always using raw text (ambiguous for multiple files); accepting the truncated artifact (the artifact's own gates rejected it).

## ADR-0026 — Self-edit bases exclude task event logs and state snapshots
Date: 2026-11-29
Status: accepted
Decision: `SelfEditBase` and the self-edit tree copy skip `tasks/<task>/events.jsonl` and `tasks/<task>/state.json`, alongside `.git`, `target`, `.tmp`, and generated `tasks/*/project` and `tasks/*/artifacts` trees. Task specs, README files, lessons, and rules remain in the base.
Why: The first target-validation self-edit failed before its executor call because the base included `tasks/self-edit-slug-test/events.jsonl` at 509 KB, and `read_project_files` refuses any file over `REVIEW_FILE_CAP` (256 KB) while building the repository path map. Committed task logs grow with every run, so keeping them in the base makes every later self-edit fail as soon as one log crosses the cap. The logs are derived runtime state, not source, and a self-edit target must live under `src/`, so the base does not need them.
Rejected: Raising `REVIEW_FILE_CAP` (the 509 KB log is already about 127k tokens, beyond the local model's 32k context); truncating or summarizing logs in the prompt (changes recorded evidence and hides the files); keeping logs in the base and filtering them only in `read_project_files` (the base still bloats every event log and the diff would report them as deleted); moving or deleting the committed log (destroys replay evidence).

## ADR-0027 — Single-file replies lose line-end whitespace before they are applied
Date: 2026-11-29
Status: accepted
Decision: `parse_executor_response` normalizes a `RequestFormat::SingleFile` reply by removing trailing whitespace from every line and keeping exactly one final newline. The raw reply still goes into `AgentResponded`; the normalization is the same deterministic transformation `ev materialize` uses.
Why: The isolated target-validation self-edit produced correct code and passing tests but `FormatClean` failed because one blank line contained four spaces. That is a transport artifact, not an artifact defect, and no revision instruction could remove it reliably. The normalization is deterministic, keeps the log raw, and leaves every other formatting decision to the gate.
Rejected: Asking the model again (it reproduced the same line on both revisions); running `cargo fmt` in the executor (would format the artifact and hide the gate); trimming only the final line (the problem was internal); relaxing `FormatClean` (the gate exists to reject exactly this).

## ADR-0028 — A fenced single-file reply must close and end the reply
Date: 2026-11-29
Status: accepted
Decision: `llm::single_file_body` extracts the file from a `RequestFormat::SingleFile` reply. Unfenced text is the file verbatim. A reply that starts with ` ``` ` is unwrapped only when a later line is exactly ` ``` ` and nothing but whitespace follows it; an unclosed fence or any content after the closing fence is a protocol error with a message naming the boundary. `parse_executor_response` uses this function instead of `strip_fence`; the raw reply still goes into `AgentResponded`, and the whitespace normalization of ADR-0027 is unchanged. A reply that does not start with a fence is never scanned for one, so a ` ``` ` line inside unfenced source stays part of the file.
Why: `strip_fence` accepts a fence only when the reply *ends* with ` ``` `. A fenced file followed by commentary therefore kept the closing fence and the commentary inside the file, and the first failure surfaced as a confusing compiler error at the `Compiles` gate. The boundary of a fenced reply is deterministic, so the protocol should decide it once. Rejecting is safer than truncating: text after the closing fence may contain a second file or a correction, and silently dropping it would apply a stale first block. Both committed self-edit responses end exactly at their closing fence, so their materialization is unchanged; the target-validation log still reproduces `src/target.rs` byte-for-byte.
Rejected: Silently keeping the text after the closing fence (the original defect: prose in the source); silently truncating at the first closing fence (drops a second file or a correction without a trace); unwrapping a fence that appears after leading prose (indistinguishable from a ` ``` ` line in unfenced source without heuristics); changing `strip_fence` for manifest and reviewer JSON (serde already rejects trailing prose, and the event has no single-file boundary); retrying the model on a parse error inside the executor (no `AgentResponded` is recorded on a parse error, so that is a machine-level retry policy, not a parse rule).

## ADR-0029 — A self-edit manifest may delete files; a generated project may not
Date: 2026-11-29
Status: accepted; supersedes the "deletions are unsupported" limit in ADR-0023
Decision: `FileManifest` gains an optional `deleted: Vec<String>` (`#[serde(default, skip_serializing_if = "Vec::is_empty")]`). Validation applies the same path rules as `files`, rejects a path that is both written and deleted, rejects a repeated deletion, counts every entry against `MAX_FILES`, and rejects a manifest with neither files nor deletions. `apply_manifest` accepts deletions only in overlay mode: it prechecks that every deleted path is an existing file before removing anything, removes deletions before writing so a removed file can make room for a directory, and returns the number of files written. `ev materialize` applies the same field, so replay reproduces a deletion from the log. The self-edit prompt names the field and asks for it only when the task makes a file obsolete; the reviewer's `# Deleted files` section already lists base paths missing from the artifact. A `RequestFormat::SingleFile` reply has no deletion form, so deleting a file requires a manifest target.
Why: The overlay had no way to express removal, so a self-edit could not delete dead code, and the reviewer's deleted-file section had no producer. A deletion is already the diff between the recorded base and the artifact, so the event log stays sufficient: base plus manifests reproduce it. Prechecking and rejecting a missing path keeps `apply_manifest` from failing halfway and stops a hallucinated deletion from being silently accepted. Refusing deletions in replace mode keeps the generated-project protocol "complete tree" and its empty-base PR. Deleting an empty directory is out of scope because the protocol lists files and empty directories are untracked and ignored by the reviewer's file reader.
Rejected: An empty file as a deletion sentinel (a legitimate empty file exists; ambiguous); an operations list such as `{"write":[],"delete":[]}` (breaks every recorded response and the reviewer prompt for no gain); treating a missing deletion as a no-op (hides a hallucinated path and makes replay depend on prior state silently); deleting directories (the protocol lists files; empty directories are untracked); counting deletions in `MaterializeReport.files` (the field means files written); a structured `AgentResponded` field instead of a manifest field (the manifest is the artifact protocol, and the raw reply is already the event).

## ADR-0030 — Local Ollama per role; the provider stays configuration
Date: 2026-11-29
Status: accepted; settles spec open question 13.1
Decision: v0 runs against a local Ollama endpoint. `LiveClient` is OpenAI-compatible (ADR-0006), and each role reads `EVENGATE_MODEL_PLANNER`, `EVENGATE_MODEL_EXECUTOR`, or `EVENGATE_MODEL_REVIEWER`, falling back to `EVENGATE_MODEL`; the reference executor is `qwen2.5-coder:14b`, the reviewer uses the same model unless a role-specific override is set, and the planner is never invoked. `EVENGATE_LLM_MAX_TOKENS` bounds output, and every `AgentResponded` records its token usage. No paid provider, key, or dollar budget is wired in; pointing the URL at a compatible hosted endpoint is configuration, not a code change.
Why: The sandbox gates are offline by design and self-edits touch the owner's own source, so a local model keeps the loop free, private, and repeatable. Recorded token usage makes cost visible without a budget reducer. `qwen2.5-coder:14b` has already produced a merged self-edit once the reply protocols fit it (ADR-0025–ADR-0029), so the transport is proven at the available capability. Per-role configuration keeps the option to judge with a stronger model without touching the kernel.
Rejected: A hosted provider as the default (network, credentials, and cost in the critical path); one hardcoded model name (the wire format, not the vendor, is the contract); an `EVENGATE_PROVIDER` switch (the endpoint URL already selects the provider); a dollar budget in `State` (no consumer in v0; the invocation cap and the token record bound the run).

## ADR-0031 — One repository per produced project
Date: 2026-11-29
Status: accepted; settles spec open question 13.4
Decision: Evengate remains its own repository. Every produced project gets its own repository, and a task's `ev/<project>` branch is pushed there. v0 keeps the per-task local bare remote under `tasks/<task>/artifacts/remote.git` (ADR-0004) as the offline stand-in; adding hosting replaces the remote URL, not the branch-and-commit protocol. Generated trees stay disposable under `tasks/*/project/` (gitignored) and are never committed into Evengate. `ev new <spec>` will create or attach the project repository as its own step when it lands.
Why: Each produced project needs its own history, CI, issues, and release surface, and private/public status should be per project. A monorepo would couple unrelated projects' PRs and gate runs to Evengate's history and make the factory's output harder to separate from the factory. The event log already rebuilds a project with `ev materialize`, so the repository layout is a projection and independent repos lose no evidence.
Rejected: A monorepo of produced projects (coupled histories and one review surface); storing projects under `projects/<slug>/` in this repository (the same coupling behind a path map); a permanent branch per project inside Evengate (no per-project review or CI surface).

## ADR-0032 — Human review is terminal plus `git diff` through v1
Date: 2026-11-29
Status: accepted; settles spec open question 13.5
Decision: The human reviews the change with `git diff main..ev/<project>` (or the hosted equivalent) and merges by hand. `ev` prints the branch and the proposal at `RequestHumanReview` and implements no diff viewer, TUI, or web UI in v0 or v1. When a hosted remote exists, the web diff belongs to the host, not to Evengate.
Why: The review surface should be the artifact the human actually merges, and git already prints it exactly. A custom viewer would duplicate that output and add a terminal or web dependency to a deliberately small CLI. The current loop is one branch and one diff, so a bespoke interface has no consumer yet; keeping review outside the kernel also preserves the offline, no-async constraints.
Rejected: An embedded TUI or pager (a second diff implementation); a web UI inside Evengate (server, auth, and async stack — all rejected by the spec); merging on green gates without the human (violates principle G6); requiring a hosted repository in v0 (breaks offline determinism).

## ADR-0033 — Private through v0; public presence is a Month 6 question
Date: 2026-11-29
Status: accepted; settles spec open question 13.7
Decision: The repository stays private, the crate is not published to crates.io, and no domain or org name is reserved now. The Month 6 review decides whether to publish; if it does, it reserves the crates.io name before the first public push and picks `evengate.dev` or the GitHub org at that point.
Why: The project's value is the owner's own factory, and publishing adds a semver and release contract before the self-edit loop is comfortable. Private also keeps prompts, task logs, and machine-specific paths out of public view by default. Nothing in the code or event log depends on the name, so deferring costs nothing.
Rejected: Publishing now (release chores and compatibility promises for a pre-v1 kernel); reserving a domain now (cost with no consumer); renaming to a safer crates.io name (the binary and spec already use `ev`/`evengate`, and no publish is planned).

## ADR-0034 — `ev new` creates `tasks/<title-slug>/` under the repository root
Date: 2026-11-29
Status: accepted
Decision: `ev new <spec.md>` parses the spec, computes `slug(title)`, writes the spec's bytes to `<repository-root>/tasks/<slug>/spec.md`, prints the path, and runs it through the same path as `ev run`. The repository root is the nearest ancestor of the working directory with `.git`, `Cargo.toml`, and `src/`. An existing event log at that directory is an error pointing at `ev run`; a `spec.md` whose bytes differ is an error asking for another title; identical bytes are idempotent. `ev run` is unchanged and still uses the spec file's parent as the task directory. The slug, not the source file name, names the task; creating the per-project repository from ADR-0031 remains the hosting step.
Why: The roadmap's one-command entry point was missing: an owner had to create the task directory by hand before `ev run` would accept the spec. Deriving the directory from the title matches the project slug that gates, lessons, and branches already use, and placing it under the repository root keeps self-edit base discovery working from any working directory inside the repo. Failing instead of overwriting is required because an existing event log is an immutable history: replacing the spec would leave the log describing a different task. Idempotence on identical bytes lets a failed first run, such as a self-edit whose target does not exist yet, be retried without cleanup.
Rejected: Writing next to the source path (breaks the `tasks/` layout and can place a task outside the repository, breaking self-edit base discovery); naming the directory after the source file (a rename changes the task id, while the title is the stable identifier); overwriting `spec.md` when the slug collides (the log would disagree with the file); reusing an existing log even when the spec differs (records a task whose spec was never the one that ran); creating the per-project repository here (hosting is not in the kernel; the local bare remote already serves the task); a `--no-run` flag (the roadmap asks for one command, and `ev run` already separates the steps).

## ADR-0035 — The pending queue is a JSONL of spec bytes, not task state
Date: 2026-11-29
Status: accepted
Decision: `tasks/queue.jsonl` holds one `{"spec": "<markdown>"}` object per line under the repository root. `ev queue <spec.md>` validates the spec, rejects a title whose task already has an event log or is already queued, and appends the spec bytes. `ev next` reads the first entry, creates `tasks/<slug>/spec.md` from those bytes with the `ev new` rules, rewrites the queue without that entry, and runs the task. The entry is removed only after the task directory holds its spec; a failed run leaves the directory and spec in place, and a crash between the two steps is retried idempotently. An empty queue removes the file. `ev next` starts exactly one task per call, never scans task logs, and the queue stores no status or timestamps.
Why: The roadmap asks for a queue, but v0 is strictly sequential (ADR-0005) and a task's event log already records everything after creation. Storing the spec bytes makes an entry self-contained, so a source file that moves or disappears cannot change what eventually runs. Removing the entry at creation rather than at merge keeps the queue small and avoids a second state machine that could disagree with the log. Refusing a duplicate title at enqueue time turns a guaranteed later conflict into an immediate, local error, and removing the entry only after the directory exists means a failed creation never drops queued work.
Rejected: Storing only the source path (the spec could change or vanish before it runs); a status field per entry (a second source of truth that must be reconciled with each task's log); one `ev next` loop that drains the queue (a blocked task would silently consume the rest; the owner paces it); deleting the entry before the task directory is written (a crash would lose the only copy of the spec); a factory-level log or scheduler (ADR-0005 defers it until parallelism exists).

## ADR-0036 — A spec selects a template directory; the event records it
Date: 2026-11-29
Status: accepted
Decision: `Spec` gains `template: Option<String>`, parsed from an optional `## Template` heading that must contain exactly one value, either as a bullet or a bare line. The value is normalized to `/` separators and must be a relative path under the repository's `templates/`: absolute paths, drive prefixes, `.`, `..`, and empty segments are rejected at parse time. The normalized name is stored in the spec embedded in `TaskCreated`; `serde` omits the key when absent and defaults it to `None` for older logs. `run_spec` checks that `<repository>/templates/<name>` is a directory before appending `TaskCreated`, so `ev new`, `ev next`, and `ev run` share the same creation rule. `ExecCtx::new` resolves that directory and uses it for the reference prompt and `TemplateClient`, overriding `EVENGATE_TEMPLATES`.
Why: The roadmap's template-selection step needs the choice to be part of the task, not ambient configuration, so replay and review see the same starting tree a past task saw. Failing before `TaskCreated` keeps an invalid name out of the immutable log and avoids a later executor error after the queue entry is gone. Resolving the directory from the repository root rather than the working directory makes the name stable from any subdirectory. Rejecting traversal and absolute paths keeps a spec from reading outside `templates/`.
Rejected: Resolving the name relative to the current directory (depends on where `ev` is run); treating the value as a full repository-relative path including `templates/` (ambiguous with a nested directory named `templates`); validating only in the executor (records tasks that cannot start); recording the resolved absolute path instead of the name (machine-specific and not replayable); allowing multiple template entries (the format names one starting tree).

## ADR-0037 — `ev list` folds task logs instead of reading snapshots
Date: 2026-11-29
Status: accepted
Decision: `ev list` is a read-only command that prints the pending queue titles in order, with the selected template when present, then every directory under `tasks/` that holds a `spec.md` or a non-empty event log, sorted by directory name, each with its phase. The phase comes from folding `events.jsonl` through `reduce`, not from `state.json`; a directory with a spec but no events is reported as `unstarted`. It requires the repository root like `ev new`, writes no snapshot, and calls no model, gate, or sandbox.
Why: The owner asked for a way to see pending work and task phases without inspecting files. The event log is the source of truth, so folding it shows the phase a replay would produce even when a snapshot is stale or absent, and it costs one small pass per task at v0 scale. Printing the queue title rather than the JSON row is the point of the command; the queue row is not human-readable. Keeping the command read-only means it cannot disagree with the log or alter a task.
Rejected: Reading `state.json` (a derived snapshot can be stale and a task may not have one); writing a refreshed snapshot (turns a listing into a mutation of task directories); a separate `ev queue` mode with no argument plus another task command (two surfaces for one question); showing raw JSONL rows (not readable and leaks the storage format); filtering to unfinished tasks only (the owner also needs to find merged or abandoned work).

## ADR-0038 — Reasoning effort is explicit client configuration, passed through
Date: 2026-12-01
Status: accepted
Decision: `LiveClient` reads `EVENGATE_LLM_REASONING_EFFORT` (trimmed; blank means unset) and sends it as the OpenAI-compatible `reasoning_effort` field on every chat-completions request. The value is passed through unchanged; `none` disables thinking mode on DeepSeek, while other providers define their own accepted values. When unset, the field is omitted and the provider default applies. The field changes sampling behavior, not the prompt, so it is not part of `prompt_hash`; the raw response and token usage remain recorded in `AgentResponded`.
Why: A hosted reasoning model defaults to thinking with high effort, which is slow and expensive for Evengate's large file manifests and review prompts. Exposing the standard field lets the owner disable or bound reasoning without adding a vendor-specific client. Omitting the field when unset preserves the Ollama default and every existing request; pass-through avoids hardcoding a vendor's value set into the kernel, and a rejected value surfaces as the provider's normal HTTP error.
Rejected: An Evengate-specific `EVENGATE_LLM_THINKING` boolean (covers no effort levels and duplicates the standard field); validating a fixed value list in Evengate (would reject provider-specific or future values, and the provider is the authority); sending `thinking: {"type": "disabled"}` (DeepSeek-specific, while `reasoning_effort` is the OpenAI-compatible field); including the effort in `prompt_hash` (it is not part of the prompt, and recorded replay must stay keyed to the question and answer).
