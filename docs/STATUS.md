# Status

Last updated: 2026-11-29

**Phase:** Month 2 — a self-edit manifest may now delete files. `FileManifest` gains an optional `deleted` list; the overlay removes exactly those paths while unlisted files still survive. A generated project still returns its complete tree and cannot delete (ADR-0029).

**Done since last handoff:**
- `FileManifest.deleted` is serialized only when non-empty, is validated with the same path rules as `files`, and rejects duplicates, write/delete overlap, and a manifest with neither.
- `apply_manifest` accepts deletions only in overlay mode. It prechecks that every deleted path is an existing file before touching the tree, removes deletions before writing, and returns the written-file count.
- `ev materialize` replays the same field, so base plus manifests still reproduce the artifact; `tasks/self-edit-target-validation-4` still reproduces `src/target.rs` byte-for-byte.
- The self-edit prompt names the `deleted` field; the reviewer's `# Deleted files` section, which already existed, now has a producer.
- A `RequestFormat::SingleFile` reply has no deletion form; deleting a file requires a manifest target (target a directory or a second file).
- Tests cover parsing/validation, overlay deletion, the missing-path precheck, replace-mode refusal, materialize replay, and the review prompt's deleted section.
- Checks: 118 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

**In flight:** nothing.

**Next:**
1. Continue `docs/spec.md` §13. Item 1's provider choice remains configuration; items 2, 3, and 6 are settled by ADR-0003, ADR-0004, and ADR-0005; items 4, 5, and 7 remain open.

**Blockers:** none.

**Open questions:** `docs/spec.md` §13 items 1, 4, 5, and 7 remain open.
