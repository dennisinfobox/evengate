# Fixture Validator R2

## Goal
Build a Rust CLI `fixture-check` that validates one gridder 1-minute market-data fixture in NDJSON: kline and funding events. It prints a deterministic one-line report on success and the first error with its line number on failure.

## Acceptance
- [ ] `fixture-check <path>` exits 0 on a valid fixture and prints `OK klines=<n> funding=<n> first=<ts> last=<ts>`, where first and last are kline timestamps.
- [ ] Exits 1 on the first invalid line and prints `line <n>: <reason>`; it never panics.
- [ ] Exits 2 on a wrong argument count or an unreadable file.
- [ ] Rejects: malformed JSON; a non-object line; missing `type`; unknown `type`; missing required field; wrong field type; non-finite number; kline `ts` not a non-negative integer; kline timestamps not strictly increasing by exactly 60000 ms; duplicate kline `ts`; `low <= 0`; `low > min(open, close)`; `high < max(open, close)`; `volume < 0`; funding `ts` not strictly increasing; duplicate funding `ts`; funding `rate` non-finite.
- [ ] At least one kline is required; funding may be absent.
- [ ] Unknown fields are ignored; nested objects and arrays are outside the input shape and may be rejected.
- [ ] Validation is a pure function over `&str`; tests call it with inline strings and touch no files.
- [ ] `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo test` pass.
- [ ] Manual acceptance after the PR: the built binary prints `OK` with 1440 klines and 3 funding events on `gridder/fixtures/btcusdt-2026-10-15.ndjson`.

## Constraints
- Rust only, no external crates.
- Start from `templates/bin`; rename the crate `fixture-check`.
- Read-only: never rewrite the fixture.
- Deterministic output: no timestamps, paths, or hash-map iteration in the report.
- The input is flat JSON: the downloader emits no nested values and no escaped strings. Numbers may be plain decimals or exponent notation.

## Non-goals
- Downloading, repairing, or generating fixtures.
- Schema inference, other symbols, or other timeframes.
- Validating OHLC against trades, volume, or funding economics.
- A general-purpose JSON parser.

## Template
bin

## Context
Gridder replay consumes NDJSON: 1-minute klines and funding settlements. The committed example `fixtures/btcusdt-2026-10-15.ndjson` has 1440 klines 60 seconds apart and 3 funding events; klines come first, then funding.

Sample lines:

```json
{"ts":1792022400000,"type":"kline","o":81642.6,"h":81691.1,"l":81642.5,"c":81653.1,"v":39.478}
{"ts":1792051200000,"type":"funding","rate":0.00005738}
```

The tool runs before a replay. A failure must name the exact line so a corrupt fixture is fixed or re-recorded, not silently replayed.

## Open questions
None.
