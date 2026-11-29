# Validate Target Paths in a Module

## Goal
Implement `target::validate_target` so it rejects a `## Target` path that is absolute or contains a `..` component, without changing its public signature or any other file.

## Acceptance
- [ ] `target::validate_target("/etc/passwd")` returns an error.
- [ ] `target::validate_target("../escape")` returns an error.
- [ ] `target::validate_target("src/../Cargo.toml")` returns an error.
- [ ] `target::validate_target("src\..\Cargo.toml")` returns an error.
- [ ] `target::validate_target("a..b")` returns `Ok`.
- [ ] `target::validate_target("./src/spec.rs")`, `target::validate_target("src/gate.rs")`, and `target::validate_target("docs/spec.md")` return `Ok`.
- [ ] Unit tests in `src/target.rs` cover the rejected and accepted cases.
- [ ] `cargo test --locked`, `cargo clippy --locked -- -D warnings`, and `cargo fmt --check` pass.

## Constraints
- Change only `src/target.rs`.
- Keep `pub fn validate_target(target: &str) -> Result<(), String>` unchanged.
- Normalize with `target.trim().replace('\\', "/")`; `..` means a whole `/`-separated segment.
- Preserve the existing module comment and every unrelated line.

## Non-goals
- Do not check target existence.
- Do not reject `.` segments, empty segments, Windows drive prefixes, or other backslashes.
- Do not edit `src/spec.rs`, `src/main.rs`, or any test outside `src/target.rs`.

## Target
- src/target.rs

## Context
- `spec::parse` already calls `crate::target::validate_target` for each collected target.
- The current function is a no-op stub that returns `Ok(())`.
