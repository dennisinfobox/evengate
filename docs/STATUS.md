# Status

Last updated: 2026-11-29

**Phase:** Month 3+ comfort has started. `ev new <spec.md>` creates `tasks/<title-slug>/spec.md` under the repository root and runs it in one command, so a task no longer needs a hand-made directory. Spec is v0.25.

**Done since last handoff:**
- `ev new` parses the spec, derives the slug from the title, writes the spec's bytes under `tasks/`, prints the path, and delegates to the same `run_spec` path as `ev run`.
- Task creation is immutable: an existing event log at the slug is an error pointing at `ev run`; a `spec.md` with different bytes is an error asking for another title; identical bytes are idempotent and retryable.
- `executor::repository_root` is now shared by self-edit base discovery and `ev new`, so the directory lands in the factory repo regardless of the working directory inside it.
- Tests cover creation, idempotent retry, a different spec, and an existing log. A smoke run created a task from `.tmp/`, refused to advance past a missing self-edit target, and was cleaned up.
- Checks: 120 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

**In flight:** nothing.

**Next:**
1. Month 3+ comfort: add the task queue. `ev queue <spec.md>` appends a pending spec to `tasks/queue.jsonl`; `ev next` takes the first pending entry, creates the task with `ev new` rules, and runs it. Keep it sequential (ADR-0005); decide the record shape and how completion is marked before coding.
2. Then template selection by project type (§11).

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
