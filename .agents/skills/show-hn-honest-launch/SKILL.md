---
name: show-hn-honest-launch
description: Prepare credible, developer-first open-source launches (Show HN, README polish, ethical AI.md disclosure, reproducible benchmarks, and WASM/GIF demos) without marketing fluff or Product Hunt vanity spikes. Use when preparing a v0.1/v1.0 release, writing a README or launch post, or publishing AI.md.
---

# Show HN Honest Launch

Earn durable developer trust on Hacker News, `r/plaintextaccounting`, and `r/commandline` with runnable artifacts, honest trade-offs, reproducible benchmarks, and transparent AI disclosure.

## When to Trigger

- Preparing a public announcement, Show HN post, or major release (`tallow-ledger`, `Tallow-Language`, `Tallow-Copy`, `tallowsphere`).
- Rewriting a README, benchmark section, or `CONTRIBUTING.md`.
- Publishing or updating an ethical AI policy (`AI.md`).

## Channel Strategy

- Prioritize **Show HN** (typically **Tuesday–Thursday, 8–9 AM ET**) for technical products: drives ~5–12% developer conversion when paired with substantive maker replies.
- Follow up later with targeted directories (DevHunt, AlternativeTo) and relevant subreddits after fixing early feedback.
- Do not optimize for Product Hunt spikes (typically drops 90–95% after 48h with 1–2% developer conversion).

## README & Tone Discipline

1. **Zero fluff / zero emoji-per-bullet spam**: Communities (`r/commandline`, `r/plaintextaccounting`) immediately flag emoji-heavy marketing prose as AI slop. Use crisp, plain technical English.
2. **Lead with concrete proof in the first screen**:
   - What it does in one sentence.
   - Install via package manager / checksum-verified binary (not `curl | sh` as the hero command).
   - A 15-second terminal GIF or no-signup browser WASM demo (Rust→WASM `rustfava` pattern).
3. **Publish reproducible benchmarks**:
   - Include exact commit SHA, hardware/OS, dataset size, command lines, and warmup method.
   - Compare fairly against peers (e.g., `hledger 2.0`, `Ledger 3.4.1`, `rustledger`) and report cases where peers win.
4. **Honest limitations section**:
   - State what is **not** implemented yet, unvalidated claims (e.g., no FIPS 140/CMVP), and known platform constraints.

## Ethical `AI.md` Disclosure

Model a concise `AI.md` after `hledger.org/AI.html`:

- Disclose how AI coding tools are used (drafting, tests, refactoring, research).
- State human review, testing, and provenance gates required before merge (no unreviewed "vibe-coded" PRs).
- Document contributor expectations (e.g., issue reports and PRs must include real repros; discourage low-signal automated reports).

## Launch-Day Checklist

1. [ ] Binary installs cleanly without `curl | sh`; checksums + Sigstore/SLSA v1.2 provenance are live.
2. [ ] Zero-signup demo (WASM page or short terminal GIF) works on mobile and desktop.
3. [ ] Benchmarks are reproducible from a checked-in script with exact hardware/version metadata.
4. [ ] README has zero emoji-per-bullet AI boilerplate and includes an honest limitations section.
5. [ ] `AI.md` is committed and linked from `CONTRIBUTING.md`.
6. [ ] Draft Show HN title is factual (no superlatives); maker is ready to answer deep architecture and trade-off questions directly.
