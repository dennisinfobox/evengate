# Status

Last updated: 2026-12-02

**Phase:** v1 hosting — approval is tied to the host. `ev approve` verifies a hosted pull request is merged and records the host's merge commit; offline tasks keep the project HEAD. Spec is v0.32.

**Done since last handoff:**
- `ev approve` on a task whose `PrOpened` URL is not `file://` queries the host: an open or unmerged request is refused without recording anything, and a merged one stores `merge_commit_sha` in `HumanApproved`.
- `HumanApproved { merge_commit }` flows through `HumanDecision::Approved` to `Finalize { commit }`, so `Merged` records the host commit instead of the local `project/` HEAD. Offline bare-remote tasks are unchanged.
- `src/forge.rs` gains `merged_commit` and pull-number parsing; `src/main.rs` gains `verified_merge`.
- Tests: new coverage for merge lookup, state reduction, policy, finalize, and the offline guard. `cargo check --locked`, `cargo test --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.
- Docs: spec v0.32 (§7.1, §7.3, §7.6, §7.10), README, ADR-0041.

**In flight:** nothing.

**Next:**
1. Owner decision: create an empty private repository and a token, export `EVENGATE_GIT_REMOTE`/`EVENGATE_GIT_TOKEN`, and run one generated task end-to-end to prove the hosted flow.
2. Owner decision: choose the next milestone (v1 scope is still undefined beyond hosting).

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
