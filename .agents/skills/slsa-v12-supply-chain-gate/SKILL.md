---
name: slsa-v12-supply-chain-gate
description: Enforce SLSA v1.2 Source+Build provenance, CISA 2026 SBOM minimum elements, pinned CI actions, and Rust supply-chain gates (cargo-audit, cargo-deny, cargo-vet, cargo-auditable) before cutting releases or changing dependencies. Use when editing Cargo.toml, Cargo.lock, supply-chain/, release.yml, or SECURITY.md.
---

# SLSA v1.2 Supply-Chain Gate

Meet SLSA v1.2 (including the Source Track), CISA 2026 Minimum Elements for a SBOM (23 elements / 17 fields), and zero-trust binary verification expectations for Rust releases.

## When to Trigger

- Modifying `Cargo.toml`, `Cargo.lock`, `deny.toml`, or `supply-chain/audits.toml`.
- Editing `.github/workflows/release.yml`, `ci.yml`, or `install/install.sh`.
- Preparing a tagged release or updating `SECURITY.md`.

## Rust Dependency & Build Gates

1. **Reproducible locked build**: Build with `--locked` and a pinned Rust toolchain version.
2. **`cargo-audit`**: Scan `Cargo.lock` against RustSec advisories; fail on unreviewed vulnerabilities.
3. **`cargo-deny`**: Enforce allowed licenses, allowed crate sources (registry/git pins), banned crates, and duplicate checks.
4. **`cargo-vet`**: Record explicit review provenance in `supply-chain/audits.toml` for new or upgraded crates. Do not leave `audits.toml` as an empty `[audits]` stub when claiming vetted supply chain.
5. **`cargo-auditable`**: Embed the dependency graph directly inside release binaries so post-build SBOM extraction matches the exact shipped artifact.

## Release Artifact & Provenance Checklist (SLSA v1.2)

1. [ ] Every third-party GitHub Action in workflows is pinned by full 40-char commit SHA (not floating tags like `@v4`).
2. [ ] Deprecated `slsa-github-generator` / `slsa-verifier` flows are replaced with SLSA v1.2-aligned Build + Source Track controls (branch protection, required review, signed commits).
3. [ ] Generate a CycloneDX SBOM from the built artifact with post-build hashes, generation context, and OSS/AI dependency coverage (CISA 2026 baseline).
4. [ ] Attach `.sha256` checksums and Sigstore verification bundle alongside every release binary.
5. [ ] Avoid `curl | sh` as the primary install path; lead with package managers (Homebrew/AUR/Cargo) and checksum-verified signed binaries. Keep shell installers secondary and tested (`test-install-checksum.sh`, `test-install-provenance.sh`).
6. [ ] Pin and monitor verification tooling (note: audit `sigstore-rust` upgrades carefully—Trail of Bits' Oct 2026 review flagged 14 issues).
7. [ ] Verify stripped binary size budget (e.g., `tallow-ledger` `opt-level="z"`, fat LTO, `panic="abort"`, ~1.32 MiB baseline).
8. [ ] State honest security boundaries in `SECURITY.md`: explicitly disclaim FIPS 140/CMVP validation if absent, document non-default/legacy crypto flags (e.g., BoringSSL vs `rustls` fallback), and note what is **not** encrypted or covered.
