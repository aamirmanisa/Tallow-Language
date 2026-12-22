# 4. Semantics

This chapter defines what a well-typed program does. Statements about the reference
implementation are marked *(reference)*; everything else follows from the language rules
and is enforced by the conformance suite.

## 4.1 Evaluation order

Expressions evaluate left to right: operands of a binary operator, arguments of a call, and
elements of a slice literal. An assignment evaluates its right-hand side before storing.
This matters only for expressions with effects (calls, `await`, `spawn`), but it is fixed
so that two implementations cannot differ on output ordering.

## 4.2 Truthiness

`if`, `while` and `&&`/`||` accept any value, and coerce it to a boolean:

| Value | Truthy |
|---|---|
| `false`, `nil` | no |
| `0`, `0.0` | no |
| `""` | no |
| empty slice `[]` | no |
| `Err(…)` | no |
| everything else | yes |

A condition whose static type is not `bool` produces **W0103** and is still evaluated by the
table above; under strict mode (`--deny-warnings`, §3.7) it is an error instead. *(reference: verified — `if 0`, `if ""`, `if nil`, `if []` all take the false
branch; `if 1` takes the true branch.)*

## 4.3 Arithmetic

- Integer division truncates toward zero: `7 / 2` is `3`, `-7 / 2` is `-3`.
- Remainder takes the sign of the dividend: `-7 % 3` is `-1`.
- `**` is right-associative: `2 ** 3 ** 2` is `512`.
- `*`, `/`, `%` bind tighter than `+`, `-`; `1 + 2 * 3` is `7`.
- `+` is numeric, with one exception: two `String` operands concatenate
  (`"a" + "b"` is `ab` on both planes). A string with a non-string operand is
  **E0110** (`"a" + 1`). Interpolation (`"value {x}"`) is the idiomatic form.
- Overflow behaviour at the integer widths is the reference implementation's: it does not
  trap in release builds. Programs that depend on wrapping are not portable and SHOULD use
  explicit conversions.

## 4.4 Strings and interpolation

`"text {expr} more"` evaluates each interpolation, converts it with the same rules as
`print`, and concatenates. Conversion renders a `Result` as `Ok(value)` / `Err(message)` and
an absent optional as `nil` — the constructor is visible, not stripped.
*(reference: verified — `print("v={r}")` with `r = Ok(7)` prints `v=Ok(7)`; `print("o={o}")`
with `o: i64? = nil` prints `o=nil`.)*

`+` concatenates when both operands are `String`, and is numeric otherwise; a string mixed
with a non-string operand is E0110. String assembly is usually written as interpolation.

## 4.5 Optionals and Result propagation

- `expr?` — requires `Result<T>` (applying `?` to `T?` or any other concrete non-`Result`
  type is **E0111**; use `match` or `if let` for optionals). If `expr` evaluates to
  `Err(e)`, the enclosing function returns immediately with that error; if `Ok(v)`, the
  operator yields `v`. *(reference: verified in `src/typeck.rs`, `src/interp.rs`, and
  `src/codegen.rs` — engine `c89daff`.)*
- `bail expr` — evaluates `expr`, wraps it in `Err`, and returns from the enclosing
  function. The function MUST return a `Result`.
- Comparison with `nil` is by presence, not by value: `f() == nil` is `false` for a present
  optional even when the payload is `0` or `""`.

## 4.6 Blocks, scoping and `defer`

A block `{ … }` is an expression: its value is the trailing expression if present, otherwise
`nil`. Bindings introduced in a block are not visible outside it. `var` bindings are mutable
throughout their scope.

**Closures capture at creation time, by snapshot.** A closure value copies the bindings it
references when it is created; assigning to one of those bindings inside the closure changes
the closure's own copy and does not propagate back to the enclosing binding. The closure's
captured state persists across calls, so a counter held inside a closure does work — it just
is not the enclosing variable. This is normative: both engines behave this way, and
`closure_snapshot_semantics` in the implementation pins it.

Consequence worth stating, because it is the common surprise: an accumulator written as
`nums.each { n -> total = total + n }` leaves `total` unchanged. Accumulate through the value
the expression returns (`reduce`) rather than by assigning to a captured `var`.

`defer { … }` schedules the block to run when the enclosing scope exits, in last-in,
first-out order, including on `return`, `bail` and error propagation. A `defer` inside a loop
runs at the end of each iteration's scope.

## 4.7 Control flow

- `if` / `else` are expressions.
- `if let Pattern = expr { … }` matches and binds; the binding is visible only in the
  consequent block.
- `while let Pattern = expr { … }` re-evaluates `expr` before each iteration and stops when
  the pattern fails.
- `loop { … }` is an unconditional loop; `break` exits the innermost loop, `continue` starts
  the next iteration. A `break` with a value makes the loop an expression of that type.
- `for x in slice { … }` iterates elements in order.
- `return expr` returns from the enclosing function; a bare `return` returns `nil`.

## 4.8 Match

`scrutinee match { Pattern -> Expr … }` (or prefix `match scrutinee { Pattern -> Expr … }`)
evaluates the scrutinee once and tests arms in source order. A pattern may be:

- a literal — including a bare integer, which matches an enum variant's discriminant
  (enums are integer-backed: `Color.Red match { 0 -> … }` is the supported form);
- an identifier — binds the value;
- `_` — matches anything, binds nothing;
- a variant pattern `Ok(x)` / `Err(e)`;
- a tuple pattern.

A variant that carries a payload is the exception: it displays as `Variant(payload)` on the
interpreter, and the reference native backend does not yet render it (see
`conformance/FINDINGS.md`, F-04). Programs that print payload variants are therefore not
portable to the native plane today.

An enum value **is** its discriminant, everywhere: it prints as the integer, compares
`==`/`!=` against integers, and matches integer literal patterns. The variant name is
available only through variant patterns (`Color.Red`, or `Red` capitalised as a pattern),
never through arithmetic or display. *(reference: measured on both planes — print → `0`,
`Color.Green == 1` → `true`, `match { 1 -> … }` → the second arm.)*

The first matching arm's expression is the value of the `match`. There is no fall-through
and no implicit `_` arm. At compile time, the type checker checks exhaustiveness for
user-defined enums, `Result`, and `T?` and emits warning **W0120** naming the missing
variant(s) (or **W0121** when the scrutinee's type is unknown and arms look like variants),
rather than a hard error unless strict mode (`--deny-warnings`, §3.7) is enabled. At
runtime, a scrutinee that matches nothing is a **runtime error** (`non-exhaustive match`
in the interpreter; `@tallow_no_match` trap in native codegen) *(reference: verified on
engine `c89daff`)*. A `match` over an open set therefore MUST end with `_` if it is
reachable with an unmatched value.

## 4.9 Decorators and policy passes

Decorators are compile-time contracts, checked by dedicated passes before code generation:

- `@legal(basis: .research, purpose: "…")` — declares the legal basis for processing.
  Required on functions that touch personal data or run as agents.
- `@agent_task(id: …, timeout: …, max_requests: …, can_write: …, can_spawn: …)` — declares
  an agent's autonomy level and resource budget. `can_spawn: true` at level L3 is a compile
  error, and `@legal` is required on every agent function (E0805).
- `@export` / `@export(name: "symbol")` — makes a function part of the C ABI surface. A bare
  `@export` exports the function under its own `.tl` name; the `name:` form exports it under
  the given C identifier verbatim (there is no `tallow_<module>_<fn>` mangling). See §4.9.1.

Violations are diagnostics, not runtime checks: a program that fails these passes does not
compile, which is the point — the policy is enforced before the code can run.

### 4.9.1 Exporting a function to C

`@export` has no effect on a normal build. It becomes a symbol only when the program is
built as a shared library:

```console
$ tallow build shop.tl --emit=cdylib --out-dir .   # libtallow_shop.so
$ tallow build shop.tl --emit=header --out-dir .   # shop.h + shop.rs
```

`--emit=header` writes the declarations; `--emit=cdylib` writes the library. Both are
generated from the same source, and a build refuses rather than promising a layout it does
not produce.

**What may cross.** `i64`, `i32`, `f64`, `bool` (as C99 `bool`), `String` (a borrowed
`const char *`), `Bytes`, and a struct — **returned** by value. A struct taken as a
**parameter** is refused, as is `T?`: both need a conversion the compiler does not perform
yet, and the refusal names the declaration.

**Refused outright.** A function carrying `@legal`, or one whose signature reaches a
`private` / `secret`-qualified type (directly or through an alias), cannot be exported. The
qualifier lives on a type alias or a field — `type SecretSSN = secret String` — not on a
parameter spelling. A C boundary exports the value and drops the compiler's proof that it
was never logged or serialized, so the compiler refuses the export instead of widening the
guarantee.

**Refused names.** A symbol that collides with what the compiler or libc already provides
(`tallow_abi_version`, `__tallow_entry`, `main`, `printf`, `malloc`, …), a name that is not
a C identifier, and `@export(name: …)` with a non-string argument are all build errors.

**Diagnostics.** `W0400` warns that `@export` produces no symbol without `--emit=cdylib`;
`W0401` warns that the name is not a C identifier. Both are warnings — the same source is
legitimately built either way — while an unrepresentable type is an error at the artefact.

Every cdylib exports `tallow_abi_version()`, returning the ABI as `major << 16 | minor`. A
host must resolve it and refuse a library whose major differs before calling anything else.

## 4.10 Concurrency

- `spawn expr` starts `expr` concurrently and yields a handle.
- `expr.await` waits for the handle and yields its result.
- `select { … }` waits for the first of several operations to become ready.

Concurrency is cooperative inside the runtime; the language does not promise parallelism.
Ordering between spawned tasks is unspecified except where `await`/`select` imposes it, so
programs MUST NOT depend on interleaving.

## 4.11 Process, browser and network surfaces

`process`, `browser`, `net` and the extraction modules are host surfaces (§6). Their
signatures and their failure contract are specified — a call that cannot start a process
returns an `Output` with `exit_code = -1` and the reason on stderr rather than aborting —
but their internal behaviour is the host's, and a conforming implementation MAY provide a
different backend for them.

## 4.12 Mesh execution contract

`Mesh.plan` and `Mesh.replay` (§6) are the published part of the execution plane.
Their results are **deterministic functions of their arguments**, and that is a
requirement, not an implementation detail:

- Seeds derive from `BLAKE3(mesh_seed ‖ wave ‖ task_id ‖ attempt)`. An
  implementation MUST NOT use a clock, an address, or a thread identity to derive
  a seed, so the same plan produces the same values on any worker.
- A wave checkpoint is a hash over the wave's committed results **sorted by task
  id**. Two runs that finish in a different order MUST produce the same
  checkpoint, otherwise `Mesh.replay` could not verify either of them.
- `Mesh.replay` MUST fail on the first wave whose recorded checkpoint does not
  recompute, and MUST refuse a journal that ends inside a wave. A replay that
  matches most waves is a failed replay.

Task classes carry requirements the planner enforces:

- `pure` — re-executing MUST produce an identical result. At most 3 attempts.
- `io` — MUST carry `idempotency_key`; a plan containing an `io` task without one
  is refused. At most 2 attempts.
- `llm` — never retried automatically and never re-executed during replay; the
  recorded response is substituted. 1 attempt.

Ordering inside a wave is the plan's input order, and `Mesh.plan` refuses a
dependency cycle by naming its path (`a -> b -> a`), because "cycle" alone does
not tell a reader which edge to cut.

`Mesh.plan`, `Mesh.run` and `Mesh.replay` are declared in the standard library
(`stdlib/mesh.tl`) and **implemented** in the reference engine: `Mesh.plan` and
`Mesh.replay` are dispatched in `src/stdlib/mesh_exec.rs`, and `Mesh.run` is
implemented in `src/interp.rs` (it needs the interpreter that owns the program's
functions, executing each task on a worker thread via `crate::mesh::coordinator::Coordinator`).
The earlier 2026-11-01 measurement recorded that the executor did not yet exist; that is
no longer true as of engine `b9a0009`. (The older `MeshNode.*` dispatcher in
`src/stdlib/mesh.rs` still carries an unused refusal branch for `plan`/`run`/`replay`.)

## 4.13 Name resolution: variables shadow modules

Standard-library modules are reachable by name (`math`, `http`, `llm`, `Mesh`), but
a module name is **not** a reserved word. If a variable is in scope with that name,
the variable wins:

```
let llm = h.llm_calls     // the field, not the module
```

An implementation MUST resolve a bound variable before resolving a module name.
The reverse order silently rewrites ordinary programs — a local named `llm` reads
back as the module sentinel rather than the value it was bound to — and no
diagnostic is produced, because the identifier does resolve.
