# Status

Last updated: 2026-11-29

**Phase:** Month 2 — the first behavior-changing self-edit is merged. `target::validate_target` rejects absolute `## Target` paths and paths with a `..` component; `spec::parse` calls it. All five gates passed on the copy, the reviewer approved, the human approved, and the patch is applied to the live tree.

**Done since last handoff:**
- `SelfEditBase` and self-edit copies skip each task's `events.jsonl` and `state.json`. A committed 509 KB task log had exceeded the 256 KB path-map/review cap and blocked every later self-edit (ADR-0026).
- A single-file reply now has line-end whitespace removed and exactly one final newline before it is applied, so an invisible trailing space cannot fail `FormatClean` (ADR-0027). The raw reply stays in `AgentResponded`.
- Gate failure detail prefers a generic compiler error over a trailing build warning, so a warning line cannot hide the real diagnostic.
- Self-edit prompts require the model to preserve every unrelated line, function, and test; the single-file path and the manifest path both carry the instruction.
- Target validation lives in `src/target.rs`, called once from `spec::parse`. The factory task `self-edit-target-validation-4` implemented it after a human-created module seam; `git diff main..ev/validate-target-paths-in-a-module` contains only `src/target.rs`.
- Three earlier target-validation attempts were abandoned: `qwen2.5-coder:14b` replaced `spec::parse` wholesale and appended prose after the file. The isolated module and the reply normalization made the fourth attempt pass.
- Checks: 112 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass. `self-edit-target-validation-4` and the four older CLI tasks replay byte-identically.

**In flight:** nothing.

**Next:**
1. Decide whether a single-file reply needs a deterministic trailing-prose check; `strip_fence` unwraps a fenced reply but not a file followed by commentary.
2. Decide whether a self-edit may delete a file; the overlay protocol still has no deletion field.
3. Continue `docs/spec.md` §13. Item 1's provider choice remains configuration; items 2, 3, and 6 are settled by ADR-0003, ADR-0004, and ADR-0005.

**Blockers:** none.

**Open questions:** `docs/spec.md` §13 items 1, 4, 5, and 7 remain open.
