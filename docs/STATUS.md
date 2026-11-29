# Status

Last updated: 2026-11-29

**Phase:** Month 3+ comfort — the pending-task queue is in. `ev queue <spec.md>` appends the spec bytes to `tasks/queue.jsonl`; `ev next` creates and runs the first entry, one task per call. Spec is v0.26.

**Done since last handoff:**
- `src/queue.rs` reads, appends, and atomically rewrites `tasks/queue.jsonl` (`{"spec": "<markdown>"}` per line). A missing file is an empty queue; a malformed line reports its number; an empty queue removes the file.
- `ev queue` parses the spec and refuses a title that already has a task log or a pending entry, so a queue collision is a local error instead of a later `ev next` failure.
- `ev next` creates the first entry with the `ev new` rules and removes it only after `tasks/<slug>/spec.md` exists. A failed run leaves the directory and spec in place; a crash between creation and removal is retried idempotently. It never scans task logs or loops.
- Tests cover ordering, rewrite, empty removal, malformed lines, duplicate titles, existing logs, one-at-a-time draining, and a conflict that leaves the queue intact. A smoke run queued two specs, started them in order, and left the queue file gone.
- Checks: 126 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

**In flight:** nothing.

**Next:**
1. Template selection by project type. Add an optional `## Template` heading to the spec format (§8) naming a directory under `templates/`; record it in `TaskCreated`, validate it when the task is created, and make the executor prefer it over `EVENGATE_TEMPLATES` when present. Old specs serialize without the field. `ev new` and `ev next` inherit the rule.
2. Then CLI ergonomics: a way to list pending queue entries and task phases without inspecting files.

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
