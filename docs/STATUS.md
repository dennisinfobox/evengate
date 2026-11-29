# Status

Last updated: 2026-11-29

**Phase:** Month 3+ comfort — spec-selected templates are in. An optional `## Template` names a directory under `templates/`; creation checks it exists, `TaskCreated` records the normalized name, and the executor prefers it over `EVENGATE_TEMPLATES`. Spec is v0.27.

**Done since last handoff:**
- `Spec` gains `template: Option<String>` (`serde(default, skip_serializing_if = "Option::is_none")`), parsed from `## Template` as one bullet or bare line. The value is normalized to `/` and rejected if absolute, drive-prefixed, empty, or containing `.`/`..`/empty segments.
- `executor::validate_template` checks `<repository>/templates/<name>` is a directory before `TaskCreated` is appended, so `ev new`, `ev next`, and `ev run` share one creation rule. `ExecCtx::new` now returns `Result` and resolves the spec's template directory once for both prompt assembly and `TemplateClient`.
- Specs without the heading serialize without the field and old logs deserialize to `None`.
- Tests cover parsing, bare-line normalization, every rejected path shape, legacy serialization, named-directory selection over the default, missing-directory validation, and a `run_spec` failure that leaves the log empty.
- Checks: 132 tests pass; `cargo check --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

**In flight:** nothing.

**Next:**
1. CLI ergonomics: a way to list pending queue entries and task phases without inspecting files.
2. Then continue the Month 3+ comfort list.

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
