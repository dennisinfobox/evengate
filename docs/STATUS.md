# Status

Last updated: 2026-12-02

**Phase:** Month 3+ comfort — dismissals are global. `ev dismiss` appends to the reserved `rules/.dismissed.md`; repetition counting skips matching lessons; `ev approve`, `ev reject`, and `ev revise` list pending promotions. Spec is v0.30.

**Done since last handoff:**
- `rules/.dismissed.md` records lessons the owner dismissed. `ev dismiss` writes the representative text there before recording `LessonDismissed`, and `repetition_events` filters any counted lesson matching a dismissed bullet. Removing a bullet re-enables the proposal.
- The DeepSeek smoke task's five generic lessons were seeded into the ledger, so later tasks do not pause on them.
- `ev approve`, `ev reject`, and `ev revise` now name the pending lessons and the commands to resolve them when a task is paused for promotion, instead of only reporting the phase.
- Tests: 274 passed; `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.
- Docs: spec v0.30 (§7.8), README, ADR-0039.
- `tasks/deepseek-smoke` is in `reviewing`; its PR is open and its evidence is untracked until the owner approves.

**In flight:** nothing.

**Next:**
1. Approve `tasks/deepseek-smoke` and commit its evidence (`tasks/deepseek-smoke/`, `lessons/deepseek-smoke.md`).
2. Owner decision: choose the next milestone or slice.

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
