---
name: tallow-conformance-parity
description: Enforce strict, non-silent conformance testing and atomic fixture refresh across Tallow-Language (conformance/run.rs) and tallowsphere (tests/conformance_runner.rs). Use when modifying conformance runners, adding test cases, updating expected diagnostics, or refreshing baseline fixtures.
---

# Tallow Conformance Parity

Prevent false-green conformance suites caused by zero executed cases, substring diagnostic matching, silent metadata drops, or partial fixture refreshes.

## When to Trigger

- Editing `conformance/run.rs`, `conformance/test_runner.rs`, or `conformance/cases/` in `Tallow-Language`.
- Editing `tests/conformance_runner.rs` in `tallowsphere`.
- Adding, skipping, or refreshing conformance fixtures or expected diagnostics.

## Core Invariants (TL-01..TL-03 / TS-01..TS-02)

1. **Nonzero execution gate (TL-01 / TS-01)**:
   - A runner must fail with nonzero exit code if 0 cases execute or if a required case is missing.
   - Report separate counts for `passed`, `failed`, and `skipped` (with explicit skip reason).
2. **Metadata round-trip (TL-02 / TS-02)**:
   - Parse, preserve, and re-serialize all fixture metadata fields without silent drops.
   - Reject unknown or malformed fields with a clear error instead of ignoring them.
3. **Whole-token diagnostic matching**:
   - Do not use loose substring checks (e.g., matching `"E"` or `"err"` anywhere in stderr).
   - Match structured error codes, exact tokens, or normalized line patterns.
4. **Atomic refresh**:
   - During fixture refresh mode, buffer all updated outputs in memory or a temp directory.
   - Write to disk **only** after the entire corpus validates cleanly. Never persist a refresh write before validating the remaining cases (prevents corrupted half-refreshed baselines).

## Checklist Before Merging Runner Changes

1. [ ] Unit tests cover: empty corpus failure, missing metadata rejection, partial diagnostic mismatch failure, and aborted refresh leaving disk untouched.
2. [ ] Runner exits nonzero if `--require-native` is requested and native compilation is unavailable.
3. [ ] Default vs. feature-gated cases (e.g., ZK+FHE cases 25/26) are reported as separate totals.
4. [ ] Cross-check `Tallow-Language/conformance/run.rs` behavior against `tallowsphere/tests/conformance_runner.rs` so both runners enforce identical pass/fail/refresh semantics.
5. [ ] Run the runner's own self-tests (`test_runner.rs`) before running the full case corpus.
6. [ ] Record exact pass/skip counts and engine SHA in `docs/PROGRESS.md`.
