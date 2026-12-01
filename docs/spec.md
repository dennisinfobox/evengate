# Evengate — Technical Specification v0.32

> A deterministic, Rust-native software factory that builds and improves itself under human oversight, and later produces pet projects in a familiar way.

**Changes from v0.31:** `ev approve` verifies a hosted pull request is merged before recording the approval, and records the host's `merge_commit_sha`; `Finalize { Merged }` uses that commit instead of the local project HEAD. Offline tasks and self-edits keep the old behavior (§7.1, §7.3, §7.6, §7.10, ADR-0041).

**Changes from v0.30:** hosting is opt-in. `EVENGATE_GIT_REMOTE` (a `{project}` template) makes `OpenPullRequest` push to a real repository and open a GitHub pull request through `api.github.com`, recording its URL; unset keeps the offline bare remote. The token comes from `EVENGATE_GIT_TOKEN` and never enters the log; a push URL that embeds credentials is refused (§7.10, §13.3, ADR-0040).

**Changes from v0.29:** a dismissed lesson is recorded in the reserved `rules/.dismissed.md`, so later tasks do not propose it again; removing the bullet re-enables it. `ev approve`, `ev reject`, and `ev revise` name the pending promotions instead of only reporting the phase (§7.8, ADR-0039).

**Changes from v0.28:** `LiveClient` reads `EVENGATE_LLM_REASONING_EFFORT` and sends it as the OpenAI-compatible `reasoning_effort` field when set; blank or unset omits the field, so provider defaults are unchanged (§7.5, ADR-0038).

**Changes from v0.27:** `ev list` prints the pending queue titles in order and every task directory's phase, folded from its event log, plus `unstarted` for a spec with no events (§6.4, ADR-0037).

**Changes from v0.26:** a spec may name an optional `## Template` directory under `templates/`; it is recorded in `TaskCreated`, checked for existence at task creation, and preferred over `EVENGATE_TEMPLATES` when the executor renders the starting project (§7.4, §7.5, §8, ADR-0036).

**Changes from v0.25:** `ev queue <spec.md>` and `ev next` add a pending-task queue in `tasks/queue.jsonl`; entries hold the spec bytes, one task starts per `ev next`, and the queue never tracks task state (§6.4, §7.9, ADR-0035).

**Changes from v0.24:** `ev new <spec.md>` writes the spec to `tasks/<title-slug>/spec.md` under the repository root and runs it in one command; an existing event log or a different spec at that path is an error, never an overwrite (§6.4, ADR-0034).

**Changes from v0.23:** §13 is fully settled, with each answer recorded in place: Docker (13.2, ADR-0003), a local bare remote (13.3, ADR-0004), local Ollama with a model per role (13.1, ADR-0030), one repository per produced project (13.4, ADR-0031), terminal `git diff` review through v1 (13.5, ADR-0032), and a private repository until Month 6 (13.7, ADR-0033).

**Changes from v0.22:** a self-edit manifest may list files under `deleted`; the overlay removes exactly those paths, an unlisted file still survives, and a deletion must name an existing file. Generated projects cannot delete, and a path may not be both written and deleted (§7.4, §7.5, ADR-0029).

**Changes from v0.21:** a single-file reply that opens with a code fence must close it with a line that is exactly ` ``` ` and nothing may follow that line; extra content or an unclosed fence is rejected as a protocol error instead of becoming part of the file (§7.5, ADR-0028).

**Changes from v0.20:** a single-file self-edit reply has line-end whitespace removed and exactly one final newline before it is applied, so invisible trailing spaces cannot fail `FormatClean`; and a failing deterministic gate reports a generic compiler error before a build warning (§7.4, ADR-0027).

**Changes from v0.19:** `SelfEditBase` also excludes each task's generated `events.jsonl` and `state.json`, because a committed task log can exceed the review and path-map file cap and block every later self-edit (§7.4, ADR-0026).

**Changes from v0.18:** a self-edit with exactly one file target returns that file's complete contents as plain text, not a JSON manifest, so a Rust attribute quote cannot truncate the response. Multiple targets or a directory target keep the manifest (§7.4, §7.5, ADR-0025).

**Changes from v0.17:** self-edits are partial. `TaskCreated` is followed by `SelfEditBase`, a recorded repository tree; the executor sees only the target files plus a repository path map and returns only changed files; the review gate sees only files changed against the base; and the PR commits the base tree on `main` before the feature branch, so the human reviews a diff (§7.1, §7.4–§7.6, §10.2, ADR-0023, ADR-0024).

**Changes from v0.16:** a spec can name `## Target` files; when one targets `src/`, the executor bases `project/` on a copy of this repository, refuses the offline template agent, and requires the complete tree. The sandbox image pre-fetches the locked dependency set so Evengate's own gates build offline (§7.4, §7.7, §8, §10.2, ADR-0021, ADR-0022).

**Changes from v0.15:** the mandatory set gains `FormatClean` (`cargo fmt --check`); every task records the gate set in force at creation, so a later gate change never reinterprets an old log, and merging under a different set requires an explicit `HumanApproved { reason }`; agent invocations are budgeted per phase (§7.1–§7.3, §7.6, §10.2, §10.3, ADR-0019, ADR-0020).

**Changes from v0.14:** the review prompt now carries the five most recent lesson files and instructs verbatim reuse of a still-applicable lesson, so repetition is observable for promotion; `LiveClient` requests `response_format: {"type":"json_object"}` so a local model cannot return an unescaped-quote reply (§7.5, §7.8, ADR-0017, ADR-0018).

**Changes from v0.13:** promotion treats paraphrased lessons as repetitions — stemmed content-token sets with a Dice threshold of 3/5 and a negation guard — instead of requiring identical text (§7.8, ADR-0016).

**Changes from v0.12:** the replay guarantee is scoped to the reducer that produced the snapshot; `tasks/hello` is frozen as seed-run evidence and is expected to replay with the pre-`ReviewAgent` anomaly (§6.3, §14, ADR-0015).

**Changes from v0.11:** a lesson seen in three tasks now pauses the task before its PR; `ev promote` adds it to `rules/`, `ev dismiss` declines for that task (§7.8, ADR-0014).

**Changes from v0.10:** project-wide `rules/<project>.md` now joins every executor and reviewer prompt, read from the rules root (`rules/` by default, `EVENGATE_RULES_DIR` overrides) at prompt-assembly time (§7.8, ADR-0013).

**Changes from v0.9:** gate containers gain read-only filesystems, read-only project mounts, a bounded writable `/tmp`, and memory, swap, PID, and CPU caps; capabilities are dropped and privileges cannot escalate (§7.7, ADR-0012).

**Changes from v0.8:** `ev materialize <task-id>` is execution replay: it rebuilds the gitignored `project/` tree and `lessons/<task-id>.md` from `AgentResponded` events in log order, without a model or network (§6.3, §7.4, §7.8, ADR-0011).

**Changes from v0.7:** a revision prompt now carries the project tree the gates judged instead of the reference template, and a gate failure reports the first actionable diagnostic rather than cargo's `Compiling`/`Checking` status line (§7.3, §7.4).

**Changes from v0.6:** the review agent returns 3–5 lessons; the executor writes them to `lessons/<task-id>.md`, and the next executor prompt carries the five most recent lesson files (§7.5, §7.6, §7.8, ADR-0010).

**Changes from v0.5:** gate-blocked tasks have a bounded revision path — `ev revise` re-invokes the executor with the failing gate verdicts and optional human guidance, and `ev abandon` ends a blocked task without opening a PR (§7.2, §7.3, §7.6, ADR-0008).

**Changes from v0.4:** the `ReviewAgent` gate is mandatory and LLM-backed; it reviews the project tree after the deterministic gates and stops for a human when approval is withheld (§7.6, ADR-0007).

**Changes from v0.3:** the model boundary is concrete — a JSON file-manifest agent protocol, an OpenAI-compatible `LiveClient` over `ureq`, a prompt-hash-checked `RecordedClient`, and the offline `TemplateClient` as the default (§7.5, ADR-0006).

**Changes from v0.2:** concurrency settled as post-v1 task-level parallelism (§13.6, ADR-0005); no event-log rework required.

**Changes from v0.1:** the project is now named **Evengate** (event + gate). CLI is `ev` (short) / `evengate` (explicit). Crate and repository are `evengate`. A dedicated Naming section was added. The "event sourcing over reactive streams" principle was made explicit. All `factory`-prefixed identifiers were renamed.

---

## 1. Overview

**Evengate** is a personal software factory: a deterministic control plane written in Rust that orchestrates LLM agents through a strict, gate-checked pipeline. The human is the **owner and arbiter**; Evengate is the **executor and critic**. Over time Evengate grows its own capabilities, accumulates structured knowledge from every task, and reduces the human's role from coder to reviewer to occasional arbiter.

Evengate is **self-hosting in the goal, not in the starting point**: it cannot bootstrap itself from nothing. A minimal human-written **seed kernel** is required. After that, Evengate extends itself under human review.

---

## 2. Naming

| Aspect | Value |
|--------|-------|
| Project name | **Evengate** |
| Origin | **event** + **gate** — the two load-bearing pillars of the architecture |
| Secondary reading | "even gate" — honest, deterministic gates that either pass or fail, nothing in between |
| Crate name | `evengate` |
| Repository | `evengate` |
| Primary binary | `ev` (short, for daily use) |
| Secondary binary | `evengate` (explicit, for CI, scripts, and documentation) |
| One-line pitch | *"Evengate moves work through events and gates — and nothing moves without passing a gate."* |

The name is not decorative: it encodes exactly what the system is. Every time the name is spoken or typed, it reinforces the two invariants that must never break — the event log is the source of truth, and gates define completion.

`Cargo.toml`:

```toml
[package]
name = "evengate"

[[bin]]
name = "ev"
path = "src/main.rs"

[[bin]]
name = "evengate"
path = "src/main.rs"
```

Both binaries compile from the same `src/main.rs`. `ev` is the everyday command; `evengate` exists so scripts and CI can be explicit and grep-able.

---

## 3. Goals

| # | Goal | Measurable outcome |
|---|------|---------------------|
| G1 | Deterministic control plane | Same event log → byte-identical state, regardless of when replayed |
| G2 | Minimal third-party footprint | ≤ 7 direct crate dependencies in `Cargo.toml` |
| G3 | Self-improvement under review | From month 2, ≥ 50% of tasks are modifications to Evengate itself |
| G4 | Knowledge accumulation | Every task produces structured lessons that feed back into future tasks |
| G5 | Reliable completion | "Done" is defined by gates, never by the executing agent |
| G6 | Human oversight by design | Every task has explicit intervention points; nothing merges without human approval in v0 |

---

## 4. Non-Goals (v0)

- **Not** a general problem-solver for non-software domains.
- **Not** fully autonomous. Human review is required for every merge in v0.
- **Not** multi-stack. v0 produces **Rust projects only**.
- **Not** a web service. CLI + filesystem is the interface in v0.
- **Not** async. Blocking threads only.
- **Not** a database-backed system. Flat files + JSONL, versioned in git.
- **Not** a DSL for specs. Markdown with fixed headings.

---

## 5. Design Principles

1. **Determinism at the control layer.** State machine and event reduction are pure Rust functions. LLM calls, process execution, and filesystem I/O live behind explicit boundaries.
2. **Event sourcing as the foundation.** All state derives from an append-only event log. Replay is a first-class operation.
3. **Isolation of the non-deterministic.** The LLM lives behind an `LlmClient` trait. Recording and replaying LLM responses is how determinism survives across runs.
4. **Gates define completion.** Executors produce artifacts; gates decide whether artifacts are acceptable.
5. **Minimal dependencies.** Every crate must justify itself against a hand-rolled alternative.
6. **Blocking over async.** Threads and `std::sync` channels. No `tokio`, no `reqwest`, no `hyper`.
7. **Markdown specs, not DSLs.** Human-readable, diff-able, parseable with ~30 lines of Rust.
8. **Flat files over databases.** Git-versioned state is debuggable, replayable, and diffable. Databases come only when profiling proves they are needed.
9. **Cost visibility from day one.** Token usage and money are logged per event.
10. **No self-certification.** The executing agent cannot mark a task complete.
11. **Event sourcing over reactive streams.** The event log is the single source of truth; all derived state is a `fold` over it. Reactive libraries (`Rx`, `futures::Stream`) are deliberately excluded from the control plane because they introduce schedulers and async composition, both of which break byte-identical replay. Reactive ideas are borrowed as *patterns* (multiple projections, backpressure as budget gates), not as dependencies.
12. **The name is the contract.** *Event* and *gate* are not branding — they are the two invariants that must never be weakened. Any change that bypasses the event log or circumvents a gate is a regression by definition.

---

## 6. Architecture

### 6.1 High-level layers

```
┌─────────────────────────────────────────────────────┐
│  CLI (main.rs) — `ev` / `evengate`                  │
├─────────────────────────────────────────────────────┤
│  machine.rs   ← pure: fn next_command(state) -> Cmd │
│  state.rs     ← pure: fn reduce(state, event) -> St │
├─────────────────────────────────────────────────────┤
│  executor.rs  ← side effects: executes Command,     │
│                  appends Event                      │
├─────────────────────────────────────────────────────┤
│  llm/         ← trait LlmClient (recorded | live)   │
│  gate.rs      ← deterministic checks + review agent │
│  sandbox.rs   ← process isolation via external bin  │
│  knowledge.rs ← read/write structured artifacts     │
└─────────────────────────────────────────────────────┘
```

### 6.2 The determinism boundary

| Layer | Deterministic? | How |
|-------|----------------|-----|
| `machine.rs` | Yes | Pure function, no I/O, no time, no randomness |
| `state.rs` | Yes | Pure `reduce` over immutable events |
| `event.rs` | Yes | Serialization is stable (JSONL with sorted keys) |
| `executor.rs` | No (by design) | Wraps side effects; emits events |
| `llm/` | No (by design) | Live impl calls the API; `recorded` impl replays from the log |
| `forge.rs` | No (by design) | Pushes to the host and opens the pull request; the URL is recorded in `PrOpened` |
| `gate.rs` | Partially | Most gates deterministic; review gate is LLM-backed and recorded |
| `sandbox.rs` | No (by design) | Spawns processes |

**Rule:** if code in `machine.rs` or `state.rs` needs I/O, time, or randomness, it must be refactored into a `Command` emitted from `machine.rs` and executed by `executor.rs`.

### 6.3 Event sourcing model

Every task lives in its own directory:

```
tasks/<task-id>/
  spec.md         -- immutable input (markdown spec)
  events.jsonl    -- append-only event log
  state.json      -- denormalized snapshot (derived, regenerable)
  artifacts/      -- produced files, patches, logs
```

**Replay guarantee:** `ev replay <task-id>` reads `events.jsonl`, folds through `reduce`, and produces a `State` identical to the live run when the snapshot was written by the same reducer. Live LLM responses are recorded as events, so replay never calls the network. The guarantee is about determinism, not backward compatibility: when the reducer changes, replaying an older log records the resulting anomaly and reports the snapshot mismatch instead of rewriting history. A gate-set change no longer reinterprets old tasks, because each `TaskCreated` records the gates in force at the time; logs that predate that field fold to `LEGACY_V0`. `tasks/hello` remains the pre-snapshot exception (§14, ADR-0015).

**Execution replay:** `ev materialize <task-id>` reconstructs the gitignored `project/` tree and `lessons/<task-id>.md` from `AgentResponded` events in log order. A generated project keeps the last executor manifest; a self-edit first writes its recorded `SelfEditBase` and then overlays every executor manifest, so the same log recreates the same tree without the live checkout. The last usable reviewer verdict supplies the lesson. It calls no model, spawns nothing, and leaves `state.json` untouched, so the pure-fold guarantee of `ev replay` is unchanged. Only recorded files are recreated: a local `.git` or `target/` inside `project/` is dropped, and the bare remote under `artifacts/` is untouched.

**Formal contract:**

```rust
fn reduce(state: State, event: Event) -> State   // pure, total
fn next_command(state: &State) -> Option<Command> // pure, deterministic
```

`next_command` returns `None` only when the task is in a terminal state (merged, rejected, or abandoned).

### 6.4 Command / Event cycle

```rust
loop {
    match machine::next_command(&state) {
        None => break,
        Some(cmd) => {
            let events = executor::run(cmd, &ctx)?;  // side effects happen here
            for ev in events {
                log::append(&ev)?;
                state = state::reduce(state, ev);
            }
        }
    }
}
```

The loop is boring on purpose. All intelligence lives in `next_command` and in the gates.

**Task creation.** `ev new <spec.md>` parses the spec, writes its bytes to `tasks/<title-slug>/spec.md` under the repository root, and then runs it; `ev run <spec.md>` starts or resumes whatever task already owns the spec's directory. A slug that already has an event log, or a `spec.md` at that path with different bytes, is an error rather than an overwrite. The command that created the directory is not recorded: the task is its event log.

**Queue.** `ev queue <spec.md>` validates the spec and appends its bytes to `tasks/queue.jsonl`, refusing a title whose task already has a log or is already queued. `ev next` creates and runs the first entry, removing it only after `tasks/<slug>/spec.md` exists; an empty queue removes the file. One call starts one task, so v0 stays sequential (ADR-0005); the queue holds pending work, not task state.

**Listing.** `ev list` is read-only. It prints the queued spec titles in order (with the selected template, when present) and every directory under `tasks/` that holds a spec or a log, each with the phase folded from its event log. A directory with a `spec.md` but no events is `unstarted`; a directory with neither a spec nor a log, and non-directory entries such as `queue.jsonl`, are ignored. It writes no snapshot and calls no model or gate.

---

## 7. Module Breakdown

### 7.1 `event.rs` — the event vocabulary

```rust
pub enum Event {
    TaskCreated { spec: Spec, gates: Vec<GateId> },
    SelfEditBase { files: BTreeMap<String, String> },
    AgentInvoked { role: AgentRole, prompt_hash: String },
    AgentResponded { role: AgentRole, response: String, tokens: TokenUsage },
    CommandExecuted { cmd: String, exit_code: i32, stdout: String, stderr: String },
    GateEvaluated { gate: GateId, result: GateResult },
    HumanApproved { reviewer: String, reason: Option<String>, merge_commit: Option<String> },
    HumanRejected { reviewer: String, reason: String },
    RevisionRequested { reviewer: String, guidance: Option<String> },
    HumanAbandoned { reviewer: String, reason: String },
    LessonRepeated { lesson: String, text: String, count: u32 },
    LessonPromoted { reviewer: String, lesson: String },
    LessonDismissed { reviewer: String, lesson: String },
    PrOpened { url: String },
    Merged { commit: String },
    TaskAbandoned { reason: String },
    Tick { now_unix: u64 },
}
```

All events are serialized as JSON Lines with stable field ordering. The log is the single source of truth.

### 7.2 `state.rs` — the reducer

```rust
pub struct State {
    pub phase: Phase,           // Drafting, Generating, Verifying, Revising, Reviewing, Merged, ...
    pub spec: Spec,
    pub gates: Vec<GateId>,     // recorded at TaskCreated; never re-derived
    pub artifacts: Vec<ArtifactRef>,
    pub gate_results: HashMap<GateId, GateResult>,
    pub phase_invocations: u32, // loop-protection budget for the current phase
    pub token_spend: TokenUsage,
    pub human_decision: Option<HumanDecision>,
}
```

`reduce` must be total: every `(State, Event)` pair produces a valid `State`, even if the event is unexpected in the current phase (in which case it is recorded as an anomaly, not a panic). The gate set is part of the task, not of the reducer: logs written before it was recorded fold to `LEGACY_V0`.

### 7.3 `machine.rs` — the deterministic policy

```rust
pub fn next_command(state: &State) -> Option<Command> { ... }

pub enum Command {
    InvokeAgent { role: AgentRole, context: Context },
    RunGate { gate: GateId },
    RequestHumanReview { artifact: ArtifactRef },
    OpenPullRequest { branch: String },
    AwaitHuman,
    Finalize { outcome: Outcome, commit: Option<String> },
}
```

**Invariants enforced here:**

- `InvokeAgent` is never issued for a role that already produced a response in the current phase without an intervening gate.
- `Finalize { Merged }` is unreachable unless every gate in the task's recorded set passed **and** a `HumanApproved` event exists.
- A task whose recorded gate set differs from the running binary's `MANDATORY_V0` can merge only through `HumanApproved { reason }`; a bare approval leaves it at `RequestHumanReview`.
- No command is issued twice in a row with identical parameters (loop protection): each branch is keyed by a verdict or counter that only an intervening event changes, `MAX_AGENT_INVOCATIONS_PER_PHASE = 5` stops a phase that stops advancing, gate retries are capped at `MAX_GATE_ATTEMPTS = 2`, and revisions at `MAX_REVISIONS = 2`.

**Revision path.** A gate that still fails after `MAX_GATE_ATTEMPTS`, or a review rejection, leaves the task in `Verifying` with `RequestHumanReview`. The human may then issue `RevisionRequested`, which is accepted only in `Verifying` with at least one non-passing verdict. The reducer snapshots those verdicts and the optional guidance into `State`, increments the revision counter, clears every gate verdict and attempt counter, and enters `Revising`. `next_command` then issues one `InvokeAgent` whose `Context` carries the failures and whose prompt includes the current project tree; the response moves the task to `Generating` and back to `Verifying`, so every gate runs again on the new tree. Revisions are capped at `MAX_REVISIONS` (2); at the cap the machine requests a human again. `HumanAbandoned` ends the task from any non-terminal phase, while `TaskAbandoned` remains the consequence of rejecting a PR.

### 7.4 `executor.rs` — the impure boundary

Thin. For each `Command`, the executor:

1. Performs the side effect (LLM call, process spawn, git operation).
2. Emits one or more `Event`s.
3. Returns them for the outer loop to log and reduce.

The executor must never mutate `State` directly. It only returns events. A failing deterministic gate records one reason line: the first compiler error code, test panic, generic compiler error, or clippy warning, in that order; cargo's progress lines are skipped because they are useless to a revision prompt. A generic error outranks a build warning so a warning that precedes the real diagnostic cannot hide it.

The same module owns `materialize`: it applies recorded executor manifests and reviewer lessons to disk in log order. It is the impure counterpart to `ev replay`, not part of the `Command` loop, and it never changes the log or the snapshot.

**Hosted pull requests.** When `EVENGATE_GIT_REMOTE` is set, `OpenPullRequest` pushes `main` and `ev/<project>` to that repository instead of the task's bare remote, then asks the host to open a pull request against `main`; the returned web URL is the `PrOpened` payload (§7.10). The repository must already exist and be empty before the first push, because Evengate pushes a fresh history rather than creating or rewriting one. A self-edit keeps the offline bare remote: its base is a fresh commit of the recorded tree, so its history cannot be reviewed against a hosted repository.

**Self-edit tasks.** A spec whose `## Target` lists a path under `src/` is a self-improvement task (§10.2). When `ev run` creates the task, it reads this repository — excluding `.git`, `target`, `.tmp`, the generated `tasks/*/project` and `tasks/*/artifacts` trees, and each task's `events.jsonl` and `state.json` — and records it as `SelfEditBase` immediately after `TaskCreated`. The base is therefore in the log before any model call, and `project/` is rebuilt from it rather than from the live checkout. The executor prompt carries the target files and a repository path map; the agent returns only the files it changed. A single-file self-edit returns that file as plain text; a directory or multi-file self-edit returns the manifest. The response overlays `project/`, so an unlisted file survives; a path listed under `deleted` is removed, and the manifest is rejected if a deleted path is not an existing file. A generated project has no base, so its manifest may not delete. The copy is the separate checkout the deterministic gates judge in the sandbox, so the live working tree is never mutated. The offline `TemplateClient` refuses a self-edit, because rendering `templates/bin` would replace Evengate with an unrelated crate. When the PR opens, `main` is committed from `SelfEditBase` first, so the feature branch is a real diff.

### 7.5 `llm/` — the model boundary

```rust
pub trait LlmClient {
    fn complete(&self, req: &LlmRequest) -> Result<LlmResponse, String>;
}

pub struct LlmRequest { pub role: AgentRole, pub prompt: String }
pub struct LlmResponse { pub text: String, pub tokens: TokenUsage }

pub struct LiveClient { /* ureq; OpenAI-compatible chat completions */ }
pub struct RecordedClient { /* replays AgentResponded events by prompt hash */ }
pub struct TemplateClient { /* offline: renders templates/ into a manifest */ }
```

**Agent protocol.** A model response is one JSON object mapping relative paths to file contents. A generated project must return the complete tree; a self-edit returns only changed files because its manifest overlays the recorded base:

```json
{"files": {"src/main.rs": "fn main() {}\n"}, "deleted": ["src/old.rs"]}
```

`deleted` is optional and exists only for a self-edit; a generated project returns every file it needs and cannot delete.

A self-edit with exactly one file target skips JSON: the request switches to `RequestFormat::SingleFile`, whose system prompt demands the file and nothing else, and the model returns that file's complete contents as plain text. Unfenced text is the file verbatim. A reply that opens with a fenced block is unwrapped only when a line that is exactly ` ``` ` closes it and nothing but whitespace follows; an unclosed fence or trailing content is rejected, because it may be a second file or a correction that must not be dropped silently. Line-end whitespace is removed and exactly one final newline is kept. The format is part of the prompt hash, and a single-file request omits the JSON `response_format` constraint. A directory target or several targets uses the manifest. The executor validates every path (relative, `/` separators, no `.`/`..`, bounded count and size, no path both written and deleted), removes the `deleted` files, replaces `project/` for a generated project, overlays it for a self-edit, and only then runs the gates. Prompt assembly is deterministic: the full spec and the reference template are rendered in declaration/sorted order, so the recorded prompt hash is reproducible. A spec's `## Template` selects `<repository>/templates/<name>`; when present it replaces the `EVENGATE_TEMPLATES` directory for both the prompt and `TemplateClient`.

**Review protocol.** The reviewer answers one JSON object with an approval, concrete issues, and 3–5 short lessons:

```json
{"approve": true, "issues": [], "lessons": ["write tests first", "keep the crate small"]}
```

The executor writes the lessons to `lessons/<task-id>.md`; the raw response remains the event-log record from which that file can be reconstructed.

**LiveClient** speaks the OpenAI-compatible chat-completions wire format. URL, key, per-role model, timeout, optional token cap, and optional reasoning effort come from the environment — `EVENGATE_LLM_URL`, `EVENGATE_LLM_API_KEY`, `EVENGATE_MODEL_PLANNER|EXECUTOR|REVIEWER` (fallback `EVENGATE_MODEL`), `EVENGATE_LLM_TIMEOUT_SECS`, `EVENGATE_LLM_MAX_TOKENS`, `EVENGATE_LLM_REASONING_EFFORT`. Every request sets `response_format: {"type":"json_object"}` because both roles must answer with one JSON object; a provider that ignores the field behaves as before. `EVENGATE_LLM_REASONING_EFFORT` is sent verbatim as the `reasoning_effort` field on every request; `none` disables thinking on DeepSeek, while other providers define their own accepted values. A blank or unset value omits the field, so the provider default is unchanged. The wire format is fixed; the vendor is not.

**Client selection.** `EVENGATE_LLM=template|live|recorded`. Unset means `live` when `EVENGATE_LLM_URL` is set, otherwise `template`. `TemplateClient` is the deterministic offline agent: it renders `templates/bin` the same way the seed kernel did, so the hello scenario stays reproducible without credentials. When a spec names `## Template`, that directory is rendered instead of the `EVENGATE_TEMPLATES` default.

**RecordedClient** reconstructs `AgentInvoked` → `AgentResponded` pairs from the log in order and refuses a request whose role or prompt hash differs. A changed input therefore fails loudly instead of consuming an answer to a different question. Live responses are stored verbatim in `AgentResponded`, so the event log is sufficient to reconstruct what the model returned. `ev replay` itself remains a pure fold and never calls the network.

### 7.6 `gate.rs` — the quality barrier

A gate is a pure function from an artifact set to a verdict:

```rust
pub enum GateResult {
    Pass,
    Fail { reason: String },
    NeedsHuman { question: String },
}

pub trait Gate {
    fn id(&self) -> GateId;
    fn check(&self, ctx: &GateContext) -> GateResult;
}
```

**Mandatory gates for v0:**

| Gate | Kind | Check |
|------|------|-------|
| `Compiles` | Deterministic | `cargo check --locked` in sandbox, exit 0 |
| `TestsPass` | Deterministic | `cargo test --locked`, all green |
| `LintsClean` | Deterministic | `cargo clippy --locked -- -D warnings` |
| `FormatClean` | Deterministic | `cargo fmt --check`, exit 0 |
| `ReviewAgent` | LLM (recorded) | Project tree (path → contents) → structured verdict `{approve: bool, issues: []}` |
| `HumanApproval` | Human | Explicit `HumanApproved` event |

**Rule:** the executing agent has no mechanism to mark a gate as passed. Gates own their verdicts.

For a self-edit the review prompt carries the task spec, the repository path map, and only the files that differ from `SelfEditBase` (plus a deleted-file list); the reviewer judges the change, not a fresh copy of the repository.

`Compiles`, `TestsPass`, `LintsClean`, `FormatClean`, and `ReviewAgent` are the mandatory v0 gates, in that order. `TaskCreated` records that list, so a later gate addition or removal never reinterprets an older task. The review agent runs on the artifact the deterministic gates accepted, records its request and raw response as `Reviewer` events, and maps a withheld approval to `Fail` with the issues as the reason. A rejection stops the run for a human immediately rather than re-asking the same tree; an unusable verdict becomes `NeedsHuman`. Review requires a model: with the offline `TemplateClient` the run stops at this gate with an actionable error and resumes once a model is configured. The executor cannot pass this gate on the reviewer's behalf. From a blocked state the human can `ev revise` (executor re-runs with the verdicts) or `ev abandon`; see §7.3. The verdict's `lessons` are written to `lessons/<task-id>.md` before the gate result is recorded; a revision overwrites the same file.

**Hosted approval.** `ev approve` verifies a hosted pull request through the host API before recording `HumanApproved`: the request must be merged, and its `merge_commit_sha` is stored in the event. `Finalize { Merged }` then records that commit instead of the local `project/` HEAD. A hosted task whose request is still open fails approval without recording anything. Offline tasks keep the project HEAD behavior, and self-edits remain offline (§7.10, ADR-0041).

### 7.7 `sandbox.rs` — process isolation

- Linux: `bwrap` or `firejail` invoked via `std::process::Command`.
- Cross-platform: `docker run --rm --network=none -v <workdir>:/work:ro`.

**Mandatory constraints for every spawned process:**

- Network disabled, except an explicit allowlist to the LLM API endpoint (or no network at all when the LLM runs outside the sandbox).
- Working directory is a **copy** of the task's project directory, mounted **read-only**.
- Read-only container root. The only writable path is a 1 GiB executable `/tmp` tmpfs, which holds `CARGO_TARGET_DIR` and compiler scratch files.
- Memory and swap capped (default 2 GiB each, so the container cannot swap), PID count capped (default 256), CPU capped (default 2).
- All Linux capabilities dropped, `no-new-privileges` set, and an init process reaps orphans.
- Wall-clock timeout (default: 300s).
- Output size cap (default: 1 MiB per stream); excess is truncated with a marker.
- Limits are overridable with `EVENGATE_SANDBOX_MEMORY`, `EVENGATE_SANDBOX_CPUS`, and `EVENGATE_SANDBOX_PIDS`.

The image is built from `sandbox/Dockerfile` with the repository root as the build context. It installs clippy and rustfmt at build time and runs `cargo fetch --locked` on this repository's manifests, so a self-edit gate run can compile Evengate with `--network=none`.

### 7.8 `knowledge.rs` — the accumulator

Knowledge is **structured, versioned, and fed back into prompts**. Not a vector store. Not a RAG index in v0.

**Artifact types:**

| Type | Written by | Consumed by |
|------|------------|-------------|
| `adr/<n>-<slug>.md` | Human or ReviewAgent | All future tasks in the project |
| `lessons/<task-id>.md` | ReviewAgent verdict, written by executor | Prompt assembly for similar tasks |
| `rules/<project>.md` | Human, or promoted from lessons | Every task in the project |
| `rules/.dismissed.md` | Human dismissal via `ev dismiss` | Promotion counting (suppresses matching lessons) |
| `codebase-map.md` | Regenerated periodically | Planning agent |
| `patterns/<name>.md` | Promoted from repeated successes | Template selection |

**Feedback mechanism (v0):** the review verdict carries 3–5 `lessons` bullets ("what went wrong, what to do differently"). The executor writes them to `lessons/<task-id>.md`, overwriting on a revision, under the lessons root: `lessons/` in the working directory, overridable with `EVENGATE_LESSONS_DIR`. The next executor prompt includes:

- the current `spec.md` (always),
- `rules/<project>.md`, when present, under the rules root (`rules/` by default, `EVENGATE_RULES_DIR` overrides),
- the 5 most recent `lessons/*.md`, newest first by file modification time, ties broken by file name (recency, not similarity — a similarity index comes later).

The prompt states that the current spec and constraints win over inherited lessons. Rules and lessons are read during prompt assembly, never cached in `State`, so a human edit applies to the next invocation. The same `# Project rules` section is given to the review agent, so a project rule is checked as well as prompted. The review agent also receives the same five most recent lesson files, with an instruction to copy a still-applicable lesson's text exactly instead of rewording it; repetition is therefore observable to the critic, not only to the executor. The raw reviewer response recorded in `AgentResponded` is the event-log source for a lesson file, so `ev replay` remains a pure fold and `ev materialize` can rebuild the file. `codebase-map.md` joins the prompt once a planner consumes it; the lessons path is the v0 feedback loop.

- **Promotion path:** after a review writes a lesson file, the executor groups lessons across `lessons/*.md`. Two bullets are the same lesson when their content-token sets reach a Dice coefficient of 3/5 after lowercasing, dropping stopwords and advice framing, and folding simple plurals; a negation on one side and not the other blocks the match. A group counts once per task file, not once per bullet. Its representative is the exact spelling found in the most files, ties broken by canonical key. The executor records a `LessonRepeated { lesson, text, count }` event for every group seen in at least three files that is not already covered by a bullet in `rules/<project>.md` or in the reserved `rules/.dismissed.md`; a promoted paraphrase also suppresses re-proposal. Matching is lexical, so a near-miss is proposed for human review, never auto-promoted.

Once every mandatory gate passes, `machine.rs` pauses before `OpenPullRequest` and emits `Command::RequestHumanReview` with artifact kind `promotion` and the proposal in `detail`. The human decides:

- `ev promote <task-dir> --reviewer <name> [--lesson <text>]` appends the lesson to `rules/<project>.md` and records `LessonPromoted`;
- `ev dismiss <task-dir> --reviewer <name> [--lesson <text>]` records `LessonDismissed` and appends the lesson to the reserved `rules/.dismissed.md`.

One lesson is decided per invocation, in canonical key order; the task then asks for the next decision or continues to the PR. A dismissal is recorded in the task's log and in `rules/.dismissed.md`; the executor skips any counted lesson that matches a dismissed bullet, so later tasks do not propose it until the bullet is removed. The file is knowledge, not state, and `read_rules` never treats it as a project rules file. Promotion is always a human decision. When a task is paused for promotion, `ev approve`, `ev reject`, and `ev revise` name the pending lessons and the commands to resolve them.

This is Evengate's real moat. A vector index can be added later without changing the artifact schema.

### 7.9 `queue.rs` — pending task specs

`tasks/queue.jsonl` holds one `{"spec": "<markdown>"}` object per line. The module reads, appends, and atomically rewrites that file and knows nothing about task state. `ev queue` validates a spec and refuses a title that already has a task log or queue entry; `ev next` creates `tasks/<slug>/spec.md` from the first entry and removes the entry only after the directory exists. An empty queue removes the file. The queue stores no status, timestamps, or completion: once a task exists, its event log is the record.

### 7.10 `forge.rs` — the hosting boundary

```rust
pub struct GitHost { pub push_url: String, pub repo: String, pub token: String, pub api_url: String }
pub fn config(project: &str) -> Result<Option<GitHost>, String>;
pub fn open_pull_request(host: &GitHost, branch: &str, title: &str, body: &str) -> Result<String, String>;
```

Hosting is off unless `EVENGATE_GIT_REMOTE` is set. The value is a template: `{project}` becomes the spec-title slug, so `git@github.com:owner/{project}.git` gives every project its own repository per ADR-0031. `EVENGATE_GIT_REPO` optionally overrides the `owner/name` the API needs when the push URL cannot be parsed; otherwise it is read from the remote. `EVENGATE_GIT_API_URL` defaults to `https://api.github.com` and accepts an `http://` value for a local test server.

`EVENGATE_GIT_TOKEN` is the API credential. It is read from the environment and sent only in the `Authorization` header; neither the request nor the header becomes an event, so the token never reaches `events.jsonl`. A push URL that embeds credentials (`https://user:token@host/...`, or any user info on an HTTP(S) URL) is rejected before git runs, because `CommandExecuted` records the command line verbatim. SSH remotes (`git@host:owner/repo.git`) and credential helpers keep the token out of the log.

The client posts the pull-request request (`title`, `head`, `base: main`, `body`) and records the returned `html_url`. A `422` means an open pull request already exists for that head — a retry after an interrupted run — so the open pull request is looked up and its URL reused instead of failing. Any other non-2xx status fails the command with the host's message. `merged_commit` later looks up the recorded `/pull/<number>` URL and returns `merge_commit_sha` only when the host reports the request merged; `ev approve` refuses an unmerged request, so the log records the commit the host actually created. Replay never calls this module: the URL is in the log.

---

## 8. Specification Format

Task specs are markdown with a fixed heading schema. Parsed by a hand-rolled parser (~30 lines), never by a generic markdown library.

```markdown
# <Task title>

## Goal
One paragraph. What the user wants, in outcome terms.

## Acceptance
- [ ] Concrete, testable criterion
- [ ] ...

## Constraints
- Language, crates allowed, style rules, performance limits.

## Non-goals
- Explicitly out of scope.

## Target
- Repository-relative file or directory this task edits; omit for a generated project.
- A path under `src/` marks the task as a self-edit.

## Template
- Optional directory under `templates/`, named without that prefix; must stay relative and must exist when the task is created.

## Context
Links to relevant files, ADRs, prior tasks.

## Open questions
Anything the agent should ask about before starting.
```

If `Goal`, `Acceptance`, or `Constraints` is missing, the spec is rejected at `TaskCreated` and never reaches the LLM. This is cheaper than letting a confused agent burn tokens.

`## Template` is optional and names exactly one `/`-separated directory under the repository's `templates/` (`bin`, `lib`, or a nested path such as `rust/bin`); absolute paths, `.`, `..`, empty segments, and drive prefixes are rejected. The normalized name is stored with the rest of the spec in `TaskCreated`, so a later template edit or removal never reinterprets a past task, and a spec without it serializes without the field. When the task is created, the directory must exist under the repository root; otherwise the run stops before `TaskCreated` is appended. The executor prefers that directory over `EVENGATE_TEMPLATES`; `ev new`, `ev next`, and `ev run` all create through the same path.

---

## 9. Crate Policy

**Direct dependencies (target ≤ 7):**

| Crate | Justification |
|-------|---------------|
| `serde` | Derive macros for `Event`, `Command`, `State`. Hand-rolling is error-prone. |
| `serde_json` | JSONL encoding. Non-negotiable. |
| `ureq` | Blocking HTTP client for LLM API. Replaces `reqwest` + `tokio`. |
| `rustls` *(via `ureq`)* | TLS without OpenSSL; enabled by `ureq`'s default `rustls` feature, not a direct dependency. |
| `webpki-roots` *(via `ureq`)* | Embedded trust store; enabled with `ureq`'s `rustls` feature. No system CA dependency. |
| `anyhow` | Error propagation. Reduces boilerplate in `executor.rs` |
| `toml` *(optional)* | Only if config files become necessary. Env vars otherwise. |

**Explicitly rejected:**

| Rejected | Reason | Alternative |
|----------|--------|-------------|
| `tokio`, `async-std` | Async is not needed and harms determinism | `std::thread` |
| `reqwest`, `hyper` | Pull in `tokio` | `ureq` |
| `clap` | Command count < 10 in v0 | `std::env::args` + 20-line parser |
| `log` + `env_logger` | 40+ lines of custom JSONL writer is simpler | `evengate::log` module |
| `git2` | Large C library bindings | `std::process::Command` calling `git` |
| `sqlx`, `rusqlite` | Flat files are sufficient and more debuggable | JSONL + git |
| `langchain`-equivalents | Magic, hard to reason about, hard to make deterministic | `machine.rs` written by hand |
| `pulldown-cmark` | Spec parsing is 4 headings | 30-line splitter |
| `rxrust`, `futures` | Schedulers and async composition break replay | `Iterator::fold` over the event log |

**Version discipline:** `Cargo.lock` is committed, `cargo build --locked` is enforced in CI and in Evengate's own build gate. Toolchain is pinned via `rust-toolchain.toml`.

---

## 10. Self-Improvement Model

### 10.1 Phases

| Phase | Duration | Human role | Evengate role |
|-------|----------|------------|---------------|
| 0. Seed | Week 1–2 | Writes the kernel by hand | Nothing (does not exist yet) |
| 1. First tasks | Week 3–6 | Reviews every PR | Executes tasks end-to-end |
| 2. Self-edits | Month 2 | Reviews every PR | Also edits Evengate's own source |
| 3. Comfort | Month 3+ | Reviews PRs, arbitrates disputes | Adds UX, templates, queue |

### 10.2 What counts as self-improvement

A task is a **self-improvement task** if its spec's `## Target` names a file under `src/` of Evengate. `ev run` records the repository tree as `SelfEditBase`, the executor sees only the target files plus a path map, and the gates run on the resulting copy in the sandbox. Evengate is allowed to modify itself under these rules:

- The `HumanApproval` gate is mandatory and non-waivable for self-edits.
- Evengate's own `Compiles` and `TestsPass` gates run on the modified Evengate **before** the PR is opened, using a separate checkout.
- A task's gate set is recorded in `TaskCreated` and is immutable for that task. `machine.rs` never judges an artifact against a set other than the recorded one, and its gate-order test rejects a mandatory set that drops a historical gate. A task whose recorded set differs from the running binary's set cannot merge on a bare approval: `ev approve --reason <text>` records `HumanApproved { reviewer, reason }`, the only override path. This is principle 12 in action: the name is the contract.

### 10.3 Loop protection

- No command repeated with identical arguments back-to-back. Every `next_command` branch is keyed by a verdict or counter that only an intervening event changes.
- Maximum N agent invocations per phase (`MAX_AGENT_INVOCATIONS_PER_PHASE = 5`); the reducer resets the counter on every phase change, and `machine.rs` stops with `RequestHumanReview` at the cap.
- Maximum N retries per gate (`MAX_GATE_ATTEMPTS = 2`). After that, `NeedsHuman`.
- Maximum N human-requested revisions per task (`MAX_REVISIONS = 2`). Each revision resets the per-gate attempt counter, so total executor retries stay bounded.

---

## 11. Roadmap

### Week 1–2 — Seed Kernel
- `event.rs`, `state.rs`, `machine.rs` for **one** scenario: *create a new Rust project from template*.
- **No LLM.** The "agent" is a stub that copies a template and fills a placeholder.
- Event log writes correctly; `ev replay` reproduces state byte-for-byte.
- CI runs `cargo check`, `test`, `clippy -- -D warnings`.
- **Exit criterion:** one task runs end-to-end; PR is opened by `git` CLI; human merges.

### Week 3–4 — LLM and Gates
- `llm::LiveClient` over `ureq`. `llm::RecordedClient` for replay.
- `Gate` trait; `Compiles`, `TestsPass`, `LintsClean` implemented.
- Sandbox integration (`bwrap` or `docker`).
- **Exit criterion:** Evengate builds a real CLI utility from a markdown spec; all gates pass; human merges.

### Week 5–6 — Knowledge and Review
- `knowledge.rs`: write `lessons/<task>.md` after each task; feed last 5 into next prompt.
- `ReviewAgent` gate (LLM-backed, recorded).
- **Exit criterion:** two consecutive tasks in the same project; second task's prompt visibly includes lessons from the first.

### Month 2 — Self-Edits
- First self-improvement task: "add a gate that checks `cargo fmt`".
- Loop protection and gate-immutability rules enforced in `machine.rs`.
- **Exit criterion:** Evengate has modified its own source and the change is merged.

### Month 3+ — Comfort
- Queue of tasks (`tasks/queue.jsonl`).
- Template selection by project type.
- CLI ergonomics (still `std::env::args`-based).
- **Exit criterion:** creating a pet project is a one-command operation (`ev new <spec>`); human reviews the PR.

---

## 12. Risks and Mitigations

| Risk | Mitigation |
|------|------------|
| Agent claims completion when gates fail | Only gates define completion; `Finalize{Merged}` is unreachable without all gates + human approval |
| Non-determinism creeps into `machine.rs` | Code review rule: no I/O, no time, no randomness, no `unwrap` on `Result` from I/O in `machine.rs` and `state.rs`. Enforced by clippy lints (`disallowed_methods`) |
| Token cost explodes | Per-event token accounting; hard budget per task; `machine.rs` emits `NeedsHuman` if budget exceeded |
| Loss of context on long tasks | Tasks must be splittable; Evengate refuses specs with more than one "Goal" paragraph |
| Premature architecture | v0 has exactly one scenario. New scenarios require a new spec, not a refactor |
| Over-engineering crate selection | Crate policy is in this document and enforced by review; add a crate → update this spec first |
| Knowledge decay (lessons pile up unread) | Promotion rule: ≥ 3 repetitions → human review → `rules/`. Otherwise lessons age out after 30 days |
| Agent self-certification loophole | The executing role has no gate-passing API. Gates are invoked only by `executor.rs` in response to `Command::RunGate` |
| Hosting token leaks into the log | The token is read from the environment and sent only in the `Authorization` header; HTTP requests are not events, and a push URL with embedded credentials is refused (§7.10) |
| Name drifts from behavior | Principle 12: any change bypassing the event log or circumventing a gate is a regression by definition. The name is the contract |

---

## 13. Open Questions and Decisions

Open design questions keep stable numbers. A resolved question records its answer in place and points to the ADR that settled it. Every question below is settled for v0; new questions get new numbers rather than reopening these.

### 13.1 LLM provider and model per role
Planning, executing, and reviewing may use different models. Which, and at what budget?

**Wire format settled by ADR-0006:** `LiveClient` speaks OpenAI-compatible chat completions, with the URL, key, and model per role supplied by the environment.

*Resolved by ADR-0030.*

**v0 uses a local Ollama endpoint, configured per role.** `EVENGATE_MODEL_PLANNER`, `EVENGATE_MODEL_EXECUTOR`, and `EVENGATE_MODEL_REVIEWER` select each model, falling back to `EVENGATE_MODEL`; the reference executor is `qwen2.5-coder:14b`, the reviewer uses the same model unless a role-specific override is set, and the planner is never invoked. `EVENGATE_LLM_MAX_TOKENS` bounds output, and every response records its token usage in `AgentResponded`. No paid provider or dollar budget is wired in; a compatible hosted endpoint is configuration.

### 13.2 Sandbox choice on the target platform

*Resolved by ADR-0003.*

**Docker with a locally built Rust image.** Gates run in `evengate-sandbox:1.100` with networking off; `bwrap` was rejected as Linux-only.

### 13.3 Git hosting

*Resolved by ADR-0040; supersedes the v0-only answer in ADR-0004.*

**Hosted repositories, opt-in.** With `EVENGATE_GIT_REMOTE` set, `OpenPullRequest` pushes `main` and `ev/<project>` to a real repository and opens a GitHub pull request against `main`, recording its web URL in `PrOpened` (§7.10). Without it, the per-task local bare remote from ADR-0004 remains the offline default, so replay and the existing seed runs are unchanged. The owner creates each repository empty; Evengate pushes a fresh history rather than creating or rewriting one. Self-edits stay on the local bare remote because their base commit is rebuilt from the logged tree.

### 13.4 Multi-repo strategy

*Resolved by ADR-0031.*

**One repository per produced project; Evengate stays separate.** A task pushes `ev/<project>` to the project's repository. v0 keeps the per-task local bare remote from ADR-0004 as the offline stand-in; hosting uses the same push with a configured remote and then opens the pull request through the host API (ADR-0040). Generated trees under `tasks/*/project/` are disposable and never committed to Evengate.

### 13.5 Human review interface

*Resolved by ADR-0032.*

**Terminal plus `git diff` through v1.** The owner reviews `git diff main..ev/<project>` and merges by hand; `ev` prints the branch at `RequestHumanReview` and implements no diff viewer, TUI, or web UI. A hosted remote supplies a web diff when one is wanted.

### 13.6 Concurrency
*Resolved by ADR-0005.*

**v0 is strictly sequential by design.** Parallelism is not needed until
the human reviewer becomes the bottleneck (typically 3+ tasks in flight
per day, month 4–6 of the project).

**The per-task event log does not need a rework.** Each task is an
independent event-sourced aggregate with its own `events.jsonl`, `State`,
and replay. Parallelism is *embarrassingly parallel at the task level*:
N tasks run as N independent state machines in N threads, each folding
its own log. The schemas of `Event`, `State`, `Command`, and the
signatures of `reduce` and `next_command` are unchanged.

**What parallelism adds is a coordination layer, not a log rework:**

1. A **factory-level event log** (`factory.jsonl` at the repo root)
   recording cross-task events: `TaskScheduled`, `TaskClaimed`,
   `TaskStarted`, `TaskFinished`, `BudgetReserved`, `BudgetReleased`.
   This is a second projection, not a replacement.
2. **Task claiming** via a file lock (`tasks/<id>/.lock`) or a
   `TaskClaimed` factory event, so no two workers run the same task.
3. **A shared budget and rate limiter** behind `Mutex`, reserved per
   task before `InvokeAgent`.
4. **Per-task git worktrees** (`git worktree add`) so concurrent tasks
   never share a working directory.

**No global sequence number is introduced.** Per-task local ordering plus
wall-clock timestamps plus explicit `TaskDependsOn` events (if and when
dependencies appear) are sufficient. A global counter would be a
coordination point without a consumer.

**Cheap intermediate step before building the scheduler:** run two `ev`
processes in two terminals on two tasks with separate worktrees. If this
works, the scheduler is pure automation of a proven design. If it breaks,
the breakage identifies the real coordination points to automate.

**Out of scope for v0 and v1:** two workers on the same task (crash
recovery), cross-task dependencies, distributed workers. Each of these
is a separate spec, not a refactor of this one.

### 13.7 Domain and public presence

*Resolved by ADR-0033.*

**Private through v0; revisit at Month 6.** The repository stays private, the crate is not published, and no domain or org name is reserved now. If the project goes public later, reserve the crates.io name before the first public push.

---

## 14. First Concrete Step

Write `src/event.rs`, `src/state.rs`, `src/machine.rs`, and `src/executor.rs` for the single scenario:

> *"Create a new Rust binary crate `hello` from the template at `templates/bin/`, run `cargo check` and `cargo test` in a sandbox, and open a PR."*

No LLM. No knowledge. No review agent. Just the state machine, the event log, the reducer, and `ev replay` proving the loop is deterministic. Everything else in this spec is built on top of that foundation, and none of it can be safely built before it exists.

**Definition of done for this step:**

1. `ev run tasks/hello/spec.md` executes the scenario end-to-end without human input until the PR is opened.
2. `events.jsonl` contains a complete, ordered record of every step.
3. `ev replay tasks/hello` reconstructed a `state.json` byte-identical to the live run under the seed-kernel reducer, with no network calls. The snapshot is now frozen historical evidence: under the current mandatory gate set it replays with the `merged without passed gates and human approval` anomaly (§6.3, ADR-0015).
4. `cargo check --locked`, `cargo test --locked`, and `cargo clippy --locked -- -D warnings` all pass on Evengate itself.
5. The produced `hello` crate passes the same three checks inside the sandbox.
6. You merge the PR by hand. That merge is the first `HumanApproved` event in Evengate's history — and the moment the name becomes true: work moved through events and gates, and nothing moved without passing a gate.