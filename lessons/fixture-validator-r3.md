# Lessons — Fixture Validator R3

- Pair every CLI-level acceptance claim (exact report line, exit codes) with at least one test that runs the same code path, and keep spec reason strings aligned with the emitted messages.
- Use checked arithmetic (`checked_sub`) when validating monotonic timestamps or deltas so extreme values cannot panic in debug builds.
- Enforce JSON number grammar in the parser (digits required after `.` and exponent) so malformed numerics fail as malformed JSON rather than as field-type errors.
- Parse integer fields like `ts` from the source text (or via a dedicated integer path) instead of through f64, so large 64-bit values are not silently rounded.
- Add one explicit test per acceptance bullet, including duplicate vs out-of-order as distinct cases, so gaps in coverage are visible.
