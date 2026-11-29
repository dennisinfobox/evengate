# Status

Last updated: 2026-11-29

**Phase:** Month 2 — the single-file reply protocol now has a deterministic boundary. A reply that opens with a code fence is accepted only when the fence closes and nothing follows it; trailing commentary and unclosed fences are protocol errors instead of code appended to the file (ADR-0028).

**Done since last handoff:**
- `llm::single_file_body` replaces `strip_fence` on the single-file path. Unfenced text is the file verbatim; a leading fence is unwrapped only at a line that is exactly ` ``` ` with whitespace only after it. An unclosed fence or trailing content returns an error naming the boundary. Only a reply that starts with a fence is scanned, so a fence-shaped line inside unfenced source is untouched.
- Rejection was chosen over truncation: text after the closing fence may be a second file or a correction, and silently dropping it would apply a stale first block (ADR-0028).
- Tests cover raw text, a complete fence, a fence with trailing whitespace, an internal fence line, trailing prose, and an unclosed fence.
- Both committed self-edit logs end at their closing fence; `ev materialize tasks/self-edit-target-validation-4` still reproduces `src/target.rs` byte-for-byte, and the slug log materializes.
- Checks: 115 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

**In flight:** nothing.

**Next:**
1. Decide whether a self-edit may delete a file; the overlay protocol still has no deletion field.
2. Continue `docs/spec.md` §13. Item 1's provider choice remains configuration; items 2, 3, and 6 are settled by ADR-0003, ADR-0004, and ADR-0005.

**Blockers:** none.

**Open questions:** `docs/spec.md` §13 items 1, 4, 5, and 7 remain open.
