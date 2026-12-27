---
name: pq-vault-and-blind-sync
description: Design and review post-quantum vault envelopes, KDF/memory hygiene, Merkle epoch sealing, Padmé length padding, and blind sync object identifiers. Use when implementing encryption, key rotation, remote backup/sync, or PQC readiness across tallow-ledger, tallowsphere, or Tallow-Copy.
---

# PQ Vault and Blind Sync

Protect long-lived financial and document vaults against Harvest-Now-Decrypt-Later (HNDL), cross-user correlation, length leakage, and memory disclosure.

## When to Trigger

- Designing or modifying vault encryption, key derivation, sync IDs, or remote backup formats.
- Reviewing `PQ-MIGRATION.md` or crypto-agility inventories against CNSA 2.0, NIST IR 8547, BSI `TR-02102-1` v2026-01, or NCSC 2028/2031/2035 timelines.
- Evaluating file-transfer or cloud-sync protocols (Iroh, `age`/`rage`, S3/NAS packed blobs, Syncthing untrusted).

## Envelope & Algorithm Rules

1. **Hybrid PQ/T key wrapping**:
   - Use `age` v1.4+ / Rust `rage` v0.13+ with hybrid `mlkem768x25519` (FIPS 203 + X25519) for DEK wrapping and `AGE_PQC_REQUIRED` enforcement.
   - Maintain algorithm-tagged envelopes so historical vaults stay decryptable during future migrations (e.g., `ML-DSA-65`, HQC).
   - **Never mix classical and PQ-protected records within the same epoch** (predicate leakage across horizons, arXiv:2612.09285). Encrypt whole vaults/epochs uniformly.
2. **AEAD selection**:
   - Payloads & streams: **XChaCha20-Poly1305** (192-bit random nonces, 64 KiB–1 MiB chunks, epoch rekey every 256 chunks).
   - Metadata & KV headers: **AES-256-GCM-SIV** (RFC 8452 misuse-resistant).
   - Transport: TLS 1.3 PQ/T hybrid (`X25519MLKEM768`, RFC 10024).
   - Never implement custom cryptography.
3. **KDF & memory hygiene**:
   - Use **Argon2id** (RFC 9106): `m=2 GiB, t=1, p=4` for high-security desktop unlock; `m=64 MiB, t=3, p=4` baseline (16B salt, 32B tag). Never drop below OWASP floor (`19 MiB, t=2, p=1`).
   - Wrap secret keys in `zeroize` + `secrecy` and request `mlock` best-effort; set `RLIMIT_CORE=0`.
   - Document **crypto-shredding** (destroying the wrapped DEK) as the only sound erasure primitive on SSD/NVMe wear-leveling and CoW filesystems (APFS/Btrfs/ZFS)—never claim in-place file shredding works.

## Blind Sync & Metadata Privacy

- Derive remote object/sync IDs with **keyed BLAKE3**: `BLAKE3_keyed(k_blind, id_or_digest)` per vault/epoch.
- Never publish raw SHA-256 content hashes (confirmation/dictionary attacks) or plaintext filenames to untrusted remotes. Never perform cross-user deduplication / convergent encryption (PM-Dedup, arXiv:2501.02350).
- Pad encrypted envelopes/chunks with **Padmé** (`O(log log M)` leakage, ≤12% worst-case / ~3% average overhead).
- For `Tallow-Copy` / `tallow-ledger` sync: prefer **Iroh 1.x** (QUIC + BLAKE3/Bao verified streaming) wrapped in `rage` `mlkem768x25519`, or 20–40 MB packed encrypted blobs for S3/NAS backups.

## Merkle Epoch Seal & Checklist

1. [ ] Closed accounting periods seal into an RFC 9162 domain-separated (`0x00` leaf / `0x01` node) BLAKE3 Merkle tree head with a signed consistency proof linking the prior epoch.
2. [ ] Live cryptographic inventory tracks negotiated KEX, auth signatures, at-rest AEAD, and update signatures separately.
3. [ ] Feature-gate new PQ vault modules (e.g., Cargo feature `pq-vault`) without silently downgrading existing builds.
4. [ ] All remote IDs are keyed BLAKE3; payloads are Padmé-padded; no plaintext filenames or unpadded sizes escape.
5. [ ] `SECURITY.md` documents zeroize/core-dump handling, crypto-shredding semantics, and PQ transition limits honestly.
