---
name: tallow-verified-transfer-safety
description: Enforce atomic staging, post-write cryptographic verification, path-traversal prevention, and explicit plaintext-transport refusal for file copy, move, unpack, and vault ingestion flows. Use when modifying Tallow-Copy (tallowx), vault receipt/document ingest, archive unpacking, or backup/restore code.
---

# Tallow Verified Transfer Safety

Guarantee no data loss, silent corruption, arbitrary file write, or accidental cleartext transmission across copy, move, unpack, and ingest operations.

## When to Trigger

- Writing or reviewing file copy, move, sync, unpack, or attachment-ingest code (`Tallow-Copy`, `tallow-ledger`, `tallowsphere`).
- Handling MIME attachments, user-supplied filenames, archive entries, or receipt paths.
- Adding or modifying network transport modes (QUIC, TCP, HTTP, relay).

## Atomic Stage-and-Verify Protocol (TX-01 / TX-02)

For every file write, unpack, or replacement:

1. **Stage in the destination directory**: Create a temp file with `0600` (or target-appropriate) permissions inside the destination directory so the final rename stays on the same filesystem.
2. **Stream with bounded buffers**: Avoid unbounded in-memory reads; use chunked streaming.
3. **Flush to stable storage**: Call `sync_all()` on the staged file handle before verification.
4. **Verify on disk**: Compute SHA-256 (or BLAKE3/Bao verified range digest) by reading back or finalizing the staged bytes on disk against the expected digest.
5. **Atomic publish**: Rename the verified temp file into place. On any error, unlink the temp file and leave the existing target untouched.
6. **Delete move sources last**: For `move` operations, **reject `--no-verify`**. Never unlink or overwrite the source until step 5 succeeds with verified output.

## Path & Ingestion Containment (CVE-2026-86037 / CVE-2026-86021 Class)

Treat every incoming filename, MIME header, group name, and archive entry as hostile:

- Reject absolute paths, `..` traversal segments, NUL bytes, and platform-reserved names.
- Refuse symlinks, FIFOs, and device nodes during ingest/unpack (do not follow symlinks).
- Derive internal storage paths from opaque IDs/UUIDs (never raw user filenames).
- Canonicalize the destination parent and verify strict containment under the vault/target root before every read, write, or delete.

## Transport & Protocol Safety (TX-03 / TX-05)

- Default to encrypted, authenticated transports (e.g., Iroh 1.x QUIC + `age`/`rage` `mlkem768x25519` outer envelope).
- Require an explicit opt-in flag (e.g., `--allow-cleartext-v1`) for unencrypted TCP/v1 fallback; never downgrade silently.
- Validate two-device QUIC transfers separately from localhost/TCP smoke tests when changing network code.

## Checklist

1. [ ] Target replacement uses temp-in-target-dir → `sync_all` → hash-verify → atomic rename.
2. [ ] Destructive `move --no-verify` is rejected with nonzero exit code.
3. [ ] Path traversal (`../`, `/etc/passwd`, symlinks, raw MIME names) has negative unit tests.
4. [ ] Cleartext transport fails closed unless explicitly opted in.
5. [ ] Partial/interrupted transfer leaves neither corrupt output nor deleted source.
