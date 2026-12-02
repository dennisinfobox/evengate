# Lessons — Fixture Check CLI

- Ensure the `.gitignore` key is emitted as the literal path `.gitignore`; a bare `gitignore` key creates the wrong file and leaves `/target` tracked.
- Use checked arithmetic (`checked_sub`) when validating monotonic timestamps or deltas so extreme values cannot panic in debug builds.
- Enforce JSON number grammar in the parser (digits required after `.` and exponent) so malformed numerics fail as malformed JSON rather than as field-type errors.
- Decide and document how `ts` handles exponent-notation integers and values beyond `i64::MAX`; the spec allows exponent notation and non-negative integers without an i64 bound.
- Pair every CLI-level acceptance claim (exact report line, exit codes) with at least one test that runs the same code path, and keep spec reason strings aligned with the emitted messages.
