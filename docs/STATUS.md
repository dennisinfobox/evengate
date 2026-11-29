# Status

Last updated: 2026-11-29

**Phase:** Month 3+ comfort — `ev list` is in. It prints pending queue titles in order and every task directory's phase folded from `events.jsonl`, with `unstarted` for a spec that has no events. Spec is v0.28.

**Done since last handoff:**
- `ev list` requires the repository root, reads `tasks/queue.jsonl`, and prints each queued spec title (plus `[template: <name>]` when selected).
- Task phases come from folding each `tasks/<id>/events.jsonl` through `reduce`, not from `state.json`, so a stale or missing snapshot cannot misreport a task. Directories are sorted; a spec with no log is `unstarted`; non-directories and directories with neither a spec nor a log are ignored.
- The command is read-only: it writes no snapshot and calls no model, gate, or sandbox. `ev list extra` is a usage error.
- Tests cover queue order, template display data, folded terminal phase, unstarted directories, and sorted task output.
- Checks: 133 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

**In flight:** nothing.

**Next:**
1. Owner decision: the Month 3+ comfort list (queue, template selection, CLI ergonomics) and its exit criterion are complete. Choose the next milestone or slice.

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
