<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/lang-hero-dark.png">
  <source media="(prefers-color-scheme: light)" srcset="assets/lang-hero-light.png">
  <img src="assets/lang-hero-light.png" alt="Tallow — the language, written down" width="100%">
</picture>

# A small, typed language built for scraping and automation.

**Learn Tallow in an evening, read the normative spec, or run the conformance suite — every program must behave identically whether interpreted or compiled to native code.**

<p>
  <a href="#try-it-in-60-seconds">60s Tour</a> &nbsp;·&nbsp;
  <a href="#three-ways-in">Three Ways In</a> &nbsp;·&nbsp;
  <a href="#install">Install</a> &nbsp;·&nbsp;
  <a href="#learn-it">Tutorial</a> &nbsp;·&nbsp;
  <a href="#read-the-spec">Spec</a> &nbsp;·&nbsp;
  <a href="#verify-an-implementation">Conformance</a> &nbsp;·&nbsp;
  <a href="#the-two-repositories">Two Repos</a>
</p>

![specification 00–06 · normative](https://img.shields.io/badge/specification-00%E2%80%9306%20normative-E39B3E?style=flat-square&labelColor=171513)
![conformance 63 cases](https://img.shields.io/badge/conformance-63%20cases-E39B3E?style=flat-square&labelColor=171513)
![error catalogue 208 codes](https://img.shields.io/badge/error%20catalogue-208%20codes-E39B3E?style=flat-square&labelColor=171513)
![licence CC BY 4.0 + MIT](https://img.shields.io/badge/licence-CC%20BY%204.0%20%2B%20MIT-6E675D?style=flat-square&labelColor=171513)
[![spec freshness and conformance](https://github.com/aamirmanisa/Tallow-Language/actions/workflows/spec-freshness.yml/badge.svg)](https://github.com/aamirmanisa/Tallow-Language/actions/workflows/spec-freshness.yml)

</div>

> **Two repos, one ecosystem:** You're in **`Tallow-Language`** (the language spec, tutorial, examples, and conformance suite — no compiler or GUI lives here).
> Looking for the compiler, extractor CLI, prebuilt binaries, or Rust crates? Head to **[tallowsphere →](https://github.com/aamirmanisa/tallowsphere)**

---

## Try it in 60 seconds

```tallow
@legal(basis: .research, purpose: "price monitoring")
fn fetch_title(url: String) -> Result<String> {
    let page = browser.open(url)
    if page.title == "" {
        bail "empty page title"
    }
    Ok(page.title)
}

fn main() {
    let result = fetch_title("https://example.com") match {
        Ok(title) -> "Got: {title}"
        Err(reason) -> "Skipped: {reason}"
    }
    print(result)
}
```

Three ideas carry the entire language:

- **Two planes, one meaning.** Every program runs in the interpreter (`tallow run --interpret`) *and* compiles to a native binary (`tallow build`). The conformance suite requires both planes to agree on stdout, stderr, and exit status.
- **Errors are values.** `Result<T>` is a first-class type, `match` uses thin arrows (`->`) and must be exhaustive, and silently discarding a `Result` is a compiler diagnostic.
- **The standard library is the framework.** `browser`, `http`, `db`, `fs`, `json`, `csv`, and `crypto` are built right into the language (**94 modules, 1,254 functions**) instead of scattered across third-party packages.

```mermaid
flowchart LR
    Code["Your .tl program"] --> Spec["Tallow-Language\n(spec · conformance)"]
    Code --> Interp["Interpreter\n(reference plane)"]
    Code --> Native["Native LLVM\n(compiled plane)"]
    Interp --> Check{"Identical stdout,\nstderr & exit code?"}
    Native --> Check
    Check -->|Yes| Pass["Conformance PASS"]
```

---

## Three ways in

| Door | What you get | Start here |
|---|---|---|
| **Learn it** | Six short, runnable chapters — finish in an evening, not a weekend. | [`tutorial/`](tutorial/) |
| **Read it** | The normative specification from lexical form to the generated stdlib contract. | [`spec/00-preface.md`](spec/00-preface.md) |
| **Verify it** | **63 cases** of `.tl` programs paired with recorded expectations across both planes. | [`conformance/`](conformance/) |

Every chapter's program runs in CI, every generated spec section tracks a pinned `tallowsphere` commit in [`spec/generated.json`](spec/generated.json), and `cargo run --locked --manifest-path tools/native/Cargo.toml -- drift --engine <tallowsphere>` fails automatically if prose and engine drift apart.

---

## Install

```console
$ curl -fsSL https://raw.githubusercontent.com/aamirmanisa/Tallow-Language/main/install/install.sh | sh
$ tallow --version
```

The installer pulls the latest [tallowsphere release](https://github.com/aamirmanisa/tallowsphere/releases), **fails closed** on a missing or mismatched `.sha256` (exit `3`), verifies the keyless **Sigstore bundle** (`cosign`) or GitHub build attestation (`gh`, exit `4`), smoke-tests for `SIGILL` (exit `132`), installs both `tallow` and `libtallow.a`, and runs a native compile-and-run probe before reporting success.

> **Platform note:** Release **`v1.8.0`** publishes 5 targets (`linux-x86_64`, `linux-aarch64`, `macos-x86_64`, `macos-aarch64`, and `windows-x86_64` `.zip`), each with `.sha256` and Sigstore provenance. Runtime compilation requires **`clang`** (14–18). For security/FIPS boundaries (non-FIPS KAT-only crypto, `aws-lc-rs` default TLS, fail-closed Tor `socks5h://` egress gate), see [tallowsphere `SECURITY.md`](https://github.com/aamirmanisa/tallowsphere/blob/main/SECURITY.md).

---

## Learn it

Six short chapters — every program is standalone and runnable under [`tutorial/programs/`](tutorial/programs/):

| Chapter | What it teaches |
|---|---|
| [01 · Hello](tutorial/01-hello.md) | A program, a build, an exit code |
| [02 · Values](tutorial/02-values.md) | Types, literals, operators, strings |
| [03 · Control](tutorial/03-control.md) | `if`, `while`, `for`, `match` |
| [04 · Functions](tutorial/04-functions.md) | Signatures, returns, recursion, closures |
| [05 · Results](tutorial/05-results.md) | `Result`, `Option`, exhaustive matching |
| [06 · Scripts](tutorial/06-scripts.md) | Shebangs, arguments, exit codes |

```console
$ ./tutorial/run-all.sh /path/to/tallow
ok   tutorial/programs/01-hello.tl
…
10 program(s), 0 failure(s)
```

---

## Read the spec

| Section | Covers |
|---|---|
| [00 · Preface](spec/00-preface.md) | Scope and normative keywords (`MUST`, `SHOULD`, `MAY`) |
| [01 · Lexical](spec/01-lexical.md) | Source form, tokens, comments, literals |
| [02 · Grammar](spec/02-grammar.md) | Grammar, production by production |
| [03 · Types](spec/03-types.md) | Type system, inference, optionals, results |
| [04 · Semantics](spec/04-semantics.md) | Evaluation order, scoping, mutation, `match` |
| [05 · Errors](spec/05-errors.md) | Error model, **208 `E…` error codes**, and **62 `W…` warnings** |
| [06 · Standard library](spec/06-stdlib.md) | Declared surface (**94 modules, 1,254 functions**) |

`cargo run --locked --manifest-path tools/native/Cargo.toml -- counts` and `cargo run --locked --manifest-path tools/native/Cargo.toml -- drift --engine <tallowsphere>` run in CI so counts and generated stdlib docs stay locked to the pinned engine commit in `spec/generated.json`.

---

## Verify an implementation

```console
$ cargo run --locked --manifest-path tools/native/Cargo.toml --bin conformance -- --tallow /path/to/tallow
0 failure(s), 61 case(s) run, 2 skipped
```

*(The 2 skipped cases exercise opt-in `zk` and `fhe` features; build with `--features zk,fhe` to run them. A third, `54-connection-refused`, is skipped unless `TALLOW_SCOPE_REGISTER` points at a scope register.)*

Each case pairs a `.tl` program with recorded JSON expectations (`stdout`, `stderr`, exit code). To regenerate expectations:

```console
$ cargo run --locked --manifest-path tools/native/Cargo.toml --bin conformance -- --tallow /path/to/tallow --refresh
```

`--refresh` **refuses** to record any case where the interpreter and compiler disagree — guaranteeing the suite defines the *language*, never one backend's quirk.

<details>
<summary><strong>Repository map & recorded findings</strong></summary>

```text
assets/         hero and diagram sources (SVG + rendered PNGs)
spec/           normative specification (00–06) + generated.json pin
tutorial/       six chapters + standalone runnable programs
examples/       complete programs (fizzbuzz, optionals, enums, scripts/wc.tl, todo.tl)
conformance/    63 cases (60 default / 2 opt-in / 1 env-gated), findings/, run.rs
install/        install.sh (checksum + Sigstore + CPU-1 smoke check)
tools/          native/ (Rust generator, drift and count checks)
```

[`conformance/FINDINGS.md`](conformance/FINDINGS.md) tracks programs that uncovered real spec-vs-engine disagreements (closures, direct calls, enum printing) as runnable code rather than prose.
</details>

---

## The two repositories

| | **Tallow-Language** *(this repo)* | **[tallowsphere](https://github.com/aamirmanisa/tallowsphere)** |
|---|---|---|
| **Role** | Language spec, tutorial, examples, conformance, installer | Compiler, interpreter, extractor CLI, stdlib, runtime crates |
| **Language** | Markdown spec + `.tl` programs + Rust tooling | Rust (`1.98.1`, edition 2024) + LLVM IR / Cranelift |
| **crates.io** | — | `tallow-abi 0.1.2` · `tallow-bindgen 0.1.1` · `tallow-rt-core 0.1.1` |
| **License** | CC BY 4.0 (spec) · MIT (examples & tooling) | MIT (root workspace) |

> **What this spec does not define:** I/O modules (`browser.*`, `net.*`, extraction) are specified by their signatures and contracts — an independent implementation provides its own I/O runtime rather than reproducing raw wire bytes.

---

## Contributing & License

The three highest-value contributions here:
- **A failing case** under `conformance/findings/` where engine behavior disagrees with the spec.
- **A clearer tutorial step** whenever a chapter runs but doesn't explain *why*.
- **Tighter spec wording** wherever a normative sentence can be read two ways.

See [`CONTRIBUTING.md`](CONTRIBUTING.md) before opening a PR.

- **Specification prose:** **CC BY 4.0** ([`LICENSE-SPEC`](LICENSE-SPEC))
- **Examples, conformance cases & tooling:** **MIT** ([`LICENSE`](LICENSE))
