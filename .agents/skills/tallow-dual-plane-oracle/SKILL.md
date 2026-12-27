---
name: tallow-dual-plane-oracle
description: Verify that Tallow (.tl) cores and reference oracles run identically across interpreted, native-required, compiled, and host Rust execution planes. Use when writing or editing *.tl cores, stdlib wrappers, decimal math, string normalization, or cross-plane parity tests in tallow-ledger, Tallow-Language, tallowsphere, or Tallow-Copy.
---

# Tallow Dual-Plane Oracle

Guarantee identical outputs across `--interpret`, `--require-native`, compiled native binaries, and the host Rust implementation.

## When to Trigger

- Creating or editing `*.tl` core logic, oracles, or conformance fixtures.
- Touching `decimal`, `recordlink`, string/char iteration, or stdin/file I/O in Tallow.
- Adding a parity vector suite between Tallow and a Rust host binary.

## Hard Bans in Dual-Plane Cores

Do not call non-dual-plane or platform-fragile stdlib functions inside shared `*.tl` cores:

- `db.*` (external database state diverges between runs)
- `json.parse` (schema/ordering differences across runtimes)
- `regex.compile` (engine differences and ReDoS surface)
- `fs.read_bytes` (prefer explicit text/line contracts or host-fed buffers)
- `fs.read_lines("/dev/stdin")` (Unix-only; fails cross-platform portability)

## Known Engine Quirks (Tallow 1.8.0)

Account for these verified `tallowsphere` 1.8.0 behaviors until fixed upstream:

1. **`decimal.decimal_round`**: Uses `(d.value + half) / divisor` (half-up) instead of IEEE banker's half-even. Diverges on `0.005`, `-0.015`. Wrap with an explicit half-even helper and document the rounding mode.
2. **`decimal.decimal_div`**: Truncates at `scale + 6` instead of rounding half-even to `target_scale`. Always pass results through your half-even wrapper.
3. **`decimal_mul` scale**: Expect 2x scale intermediate values; rescale explicitly with half-even rounding.
4. **Native `.chars()` loop typing**: Native codegen can treat `ch` from `.chars()` as untyped `i64`. Avoid iterating `.chars()` directly in hot native paths; use explicit byte/substring slices or a bounded lookup helper.
5. **`recordlink.normalize_name` / `name_similarity`**: Uses `f64`, strips spaces, keeps Unicode alnum without an ASCII-only toggle, and lacks a strict token-subset guard. For deterministic accounting/matching, use integer basis points or explicit ASCII normalization.
6. **`parse_money` extraction**: Watch for extraction pipelines stripping decimal points in `tallow 1.8.0`; test fractional amounts (e.g., `12.34`, `0.05`, `-0.015`) explicitly.

## Parity Checklist

Before marking a `*.tl` change done:

1. [ ] No banned stdlib calls remain in the shared core.
2. [ ] All rounding goes through explicit half-even logic with boundary tests (`0.005`, `0.015`, `-0.005`, `-0.015`).
3. [ ] No untyped `.chars()` loops break `--require-native` or compiled mode.
4. [ ] Every test vector asserts exact equality across all 4 planes:
   `--interpret` == `--require-native` == compiled binary == host Rust.
5. [ ] Vector count is nonzero and logged (e.g., `57/57 vectors matched across 4 planes`).
6. [ ] Any newly discovered engine divergence is filed against `tallowsphere` with a minimal repro and recorded in `docs/ISSUE_REGISTER.md`.
