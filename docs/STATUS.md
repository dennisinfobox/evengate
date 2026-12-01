# Status

Last updated: 2026-12-01

**Phase:** Month 3+ comfort — `LiveClient` can set reasoning effort. `EVENGATE_LLM_REASONING_EFFORT` is passed through as the OpenAI-compatible `reasoning_effort` field on every request; `none` disables thinking on DeepSeek, and blank or unset omits the field. Spec is v0.29.

**Done since last handoff:**
- `LiveClient` reads `EVENGATE_LLM_REASONING_EFFORT`, trims it, treats blank as unset, and sends `reasoning_effort` only when configured. Existing providers and recorded replay see no change.
- The field changes sampling behavior, not the prompt: `prompt_hash` is unchanged, and the raw response plus token usage remain in `AgentResponded`.
- Tests cover the wire body with `reasoning_effort: none` and its absence when unset. `cargo check --locked`, `cargo test --locked` (268 passed), `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.
- Docs: spec v0.29 (§7.5), README live-mode env list, ADR-0038.

**In flight:** nothing.

**Next:**
1. Owner decision: choose the next milestone or slice.

**Blockers:** none.

**Open questions:** none in §13. New design questions get new numbers per the §13 preamble.
