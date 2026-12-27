---
name: doc-sanitize-and-anti-injection
description: Defend document ingestion, PDF/receipt parsing, export pipelines, and agentic tools against zero-click exploits, parser RCEs, metadata correlation, and prompt injection (PleaseFix class). Use when writing PDF/OCR/receipt parsers, attachment viewers, export redaction, or AI/MCP tool wrappers.
---

# Document Sanitization and Anti-Injection

Treat every external PDF, receipt, image, email attachment, URL, and scraped string as hostile input. Separate untrusted parsing from credentials, rendering, and autonomous actions.

## When to Trigger

- Building or modifying PDF text extraction, OCR sidecars, image handling, or attachment viewers.
- Implementing document export, redaction, or sharing.
- Connecting LLM/agent/MCP tools to private vault data or external content.

## Parser & Viewer Sandboxing

1. **No risky shell-outs**: Never invoke Ghostscript (`CVE-2026-39919`) or ImageMagick (`CVE-2026-25797`, `CVE-2026-106575`, `CVE-2026-108693`, `CVE-2026-109275`) on untrusted documents.
2. **Memory-safe native core**: Prefer pure-Rust text extraction (e.g., `lopdf` for text-layer PDFs); treat OCR (Tesseract 5.5 CPU-only or PaddleOCR/PP-OCRv6 Apache-2.0; note Surya is GPL-3.0) as an **optional, unprivileged, sandboxed sidecar**.
3. **Zero WebView credential sharing**: Never render untrusted PDFs/receipts/links inside an ad-capable or JS-enabled WebView sharing vault credentials (prevents AdFection/zero-click spyware classes).
4. **Privilege separation**: Run parsing and sanitizing workers without network access, sync tokens, or vault master keys.

## Export Sanitization & Anti-Correlation OPSEC

- Strip EXIF, XMP, producer/author metadata, embedded JavaScript, launch/URI actions, and remote tracking pixels/images on ingest and export.
- **Never rely on visual overlay redaction**: Proofpoint PDF Object Hashing shows structural fingerprints survive superficial edits. Rewrite/normalize object graphs or rasterize sanitized exports when true redaction is required.
- Do not echo raw original filenames or unsalted hashes across contexts or logs.

## Agentic Prompt-Injection Boundary (*PleaseFix* Lesson)

Never satisfy all three conditions in a single autonomous session:

1. Private vault data or authenticated sessions
2. Untrusted external content (received receipts, web pages, emails, PDFs)
3. Autonomous external actions (writes, transfers, network egress, deletes)

When building AI/MCP integrations:

- Pass untrusted text through strict, typed, structured parsers—never concatenate raw document text into executable commands or tool arguments.
- Require explicit human confirmation before any state mutation, transfer, or egress.
- Keep tool capabilities narrow and read-only by default.

## Checklist

1. [ ] Zero Ghostscript/ImageMagick shell-outs; optional OCR runs sandboxed and unprivileged.
2. [ ] Embedded JS, actions, remote URLs, EXIF/XMP, and producer tags are stripped.
3. [ ] Exports normalize PDF object graphs rather than layering black rectangles.
4. [ ] Agent/MCP tools break the *PleaseFix* triad (no unconfirmed write/egress after reading untrusted docs).
5. [ ] Malformed, encrypted, polyglot, and oversized inputs have explicit bounds and negative tests.
