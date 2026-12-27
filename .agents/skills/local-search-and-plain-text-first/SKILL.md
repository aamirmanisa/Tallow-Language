---
name: local-search-and-plain-text-first
description: Keep human-readable, git-diffable plain-text .journal files and encrypted attachment CAS as immutable source of truth, backed solely by local, rebuildable search indexes (SQLite FTS5 or local SQLCipher). Use when designing storage layers, full-text search, indexing, OCR pipelines, or e-invoice export.
---

# Local Search and Plain-Text First

Prevent vendor lock-in, unencrypted document sprawl, and remote searchable-encryption leakage by treating plain-text journals as canonical and search indexes as disposable local caches.

## When to Trigger

- Designing storage, database schemas, caching, or full-text search for `tallow-ledger` or sibling tools.
- Evaluating SQLite FTS5, SQLCipher, DuckDB, `redb`, LMDB, or Tantivy.
- Planning OCR, document bundles, or structured invoice export (ZUGFeRD/Factur-X).

## Source-of-Truth Contract

1. **Canonical truth**: Human-readable, git-diffable `.journal` files (`hledger 2.0`-compatible) + encrypted content-addressed attachment store (CAS).
2. **Disposable cache**: Any SQLite FTS5 / SQLCipher / DuckDB / Tantivy index must be **100% rebuildable** from canonical files by deleting the cache and re-indexing.
3. **Never store docs unencrypted by default**: Avoid the Paperless-ngx default-unencrypted-store gap. Protect attachments inside encrypted chunks/envelopes (`0700` dirs / `0600` files locally).

## Local-Only Search Boundary

- **Prohibit remote SSE or hosted embedding indexes**: eBPF file-access monitoring on untrusted hosts can achieve full query recovery against searchable symmetric encryption (arXiv:2603.07030).
- Decrypt and index exclusively in local memory or a local **SQLCipher 5** encrypted cache (page-level AEAD + encrypted WAL; 28–48B reserved per 4 KiB page).
- Choose index engines deliberately:
  - **SQLite FTS5**: Fast general full-text cache (0.29s / 13.8 MB on 50k JSONL).
  - **DuckDB**: Analytical SQL & compact FTS (0.61s / 3.7 MB on 50k JSONL).
  - **`redb`**: Pure-Rust, no-C-dep embedded KV store for metadata/state.
  - **LMDB**: Slightly faster zero-copy mmap CoW B+tree if C dependency is acceptable.
  - **Tantivy**: BM25/stemming when rebuild-on-compact tolerates tombstone bloat.

## Pluggable Extraction & E-Invoicing

- Keep the core binary pure-Rust, offline-first, and fast (`lopdf` for text-layer PDFs: ~329 ms / 1,000 pages).
- Make heavy OCR optional/pluggable (empty text layer → route to optional Tesseract 5.5 / PaddleOCR sidecar; note Surya is GPL-3.0).
- For PDF e-invoicing, target **Typst PDF/A-3b** XML embedding for EU **ZUGFeRD 2.2 / Factur-X / EN 16931** interoperability.

## Checklist

1. [ ] Deleting the search/index DB and re-running rebuild reproduces identical query results without losing data.
2. [ ] Zero plaintext network calls, remote SSE indexes, or hosted embeddings exist in the search path.
3. [ ] Local cache files inherit `0700`/`0600` permissions (or SQLCipher encryption for sensitive indexes).
4. [ ] Canonical `.journal` files stay clean, deterministic, and diffable in Git.
5. [ ] Optional OCR/ML dependencies never bloat the default single-binary install.
