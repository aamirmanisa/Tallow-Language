---
name: tallow-engine-pin-sync
description: Safely bump the pinned tallowsphere engine commit SHA or version across Tallow-Language, Tallow-Copy, and tallow-ledger without silently skipping native capabilities. Use when upgrading the Tallow compiler/runtime pin, regenerating spec/generated.json, or updating CI workflows and .agents/setup.sh.
---

# Tallow Engine Pin Sync

Keep engine SHA pins, generated specs, native capability checks, and progress docs synchronized across all consumer repositories.

## When to Trigger

- Updating the `tallowsphere` commit SHA or release tag (e.g., `d00faf3` / `1.8.0`).
- Editing `.agents/setup.sh`, `.github/workflows/ci.yml`, or `spec/generated.json`.
- Seeing silent skips on native-required tests or `fs.cdc_offsets` compilation.

## Pre-Flight Checks

1. Record the target `tallowsphere` full commit SHA and semantic version.
2. Check host link dependencies required for native compilation:
   - `clang`
   - `liblzma-dev`
   - `libbz2-dev`
3. Verify the engine reports compiled capabilities (`tallow doctor --capabilities json` once available, or inspect build features for `fs.cdc_offsets`, `decimal`, `zk`/`fhe`, and native codegen).

## Sync Checklist

1. [ ] Update the pinned SHA/version consistently in:
   - `Tallow-Language`: `.agents/setup.sh`, `docs/PROGRESS.md`, `spec/generated.json` (regenerate via `tools/native` Rust tooling, not stale Python scripts).
   - `Tallow-Copy`: `.github/workflows/ci.yml` (`TALLOW_REQUIRE_NATIVE: "1"`).
   - `tallow-ledger`: `tallow-core` CI pin and parity test docs.
2. [ ] Confirm `spec/generated.json` regeneration is reproducible (identical diff across two consecutive runs) and verify module/function counts (baseline at 1.8.0: 93 modules, 1,249 functions).
3. [ ] Run conformance with `TALLOW_REQUIRE_NATIVE=1` and verify **zero** required jobs or cases are skipped.
4. [ ] Explicitly distinguish default binary results from feature-gated builds (e.g., ZK+FHE cases 25/26 skipped on default binary must be reported separately, never hidden).
5. [ ] Verify benchmarks against the prior pin before updating `docs/PROGRESS.md` (note any regression vs. baseline, e.g., 32 MiB verified copy on Linux x86_64).
6. [ ] If a consumer hits a known upstream bug (e.g., OpenSSL/BoringSSL symbol mismatch or `EINVAL` in daemon subprocess tests), record the exact command, host OS, and failure mode in `docs/ISSUE_REGISTER.md` rather than relaxing CI gates.

## Anti-Patterns

- Never float on `main` or an unpinned branch in CI or `setup.sh`.
- Never claim native parity from a run that silently fell back to the interpreter or skipped `fs.cdc_offsets`.
- Never bump the pin in one repo without noting whether downstream repos remain on the prior SHA.
