# Divergences found by writing the suite

Each program below runs on the current engine and produces **different answers on the two
planes**. They are not in `cases/` because the suite's rule is that a case must pass on
both planes; a program that only passes on one belongs here until the planes agree.

Reproduce any of them with:

```sh
tallow run --interpret        findings/<file>.tl
tallow run --require-native   findings/<file>.tl
```

## F-01 — truthiness of `""` and `[]` — **FIXED** (now `cases/17-truthiness.tl`)

```
before:  interpreter  F F F F T T
         native       F T F T T T      ("" and [] were truthy)
after:   both planes  F F F F T T
```

Native tested pointer non-nullness. Conditions now dispatch on the expression
(`truthy_of`): arrays by count, strings by first byte, other pointers by non-nullness
(`tallowsphere` c1c1e1c-class change, register #122).

## F-02 — closures are interpreter-only — **FIXED** (now `cases/63-closure-direct-call.tl`, `cases/64-closures.tl`)

Re-measured 2026-12-14 against tallowsphere `b734017`: `08-closures` prints `108`, `42` and
`06-closure-direct-call` prints `42` on both planes, exit 0, so both are promoted to cases.
The original record:

```
native: error[E…] native build unavailable (call to unknown function …)
```

Function values and closures do not lower in the native backend; the build fails loudly
rather than silently calling 0, which is the right failure mode, but it means a language
feature has no native implementation. Status at the time: open (engine register #124).

## F-03 — non-exhaustive `match` (findings → now `cases/14`, `cases/15`) — **FIXED**

```
before:  interpreter  runtime error: non-exhaustive match   exit 1
         native       (null)                                 exit 0

         string subject, single arm:
         native       "x" match { "a" -> "A" }  printed "A"  exit 0
```

The native plane invented a value. Both emitters now call a `noreturn` helper that
reports `runtime error: non-exhaustive match` and exits 1, matching the interpreter
(`tallowsphere` e79c4da, register #123). The two programs are now conformance cases and
run on both planes.

The string variant was the more dangerous of the two: the failing `strcmp` branched into
the merge block while the PHI listed only the body block, so LLVM folded the guard away
and the arm body ran unconditionally — a guard that silently stops guarding.

## F-04 — printing a data-carrying enum (findings/04-print-data-enum.tl) — **REFUSED LOUDLY**

```
before:  interpreter  Pending("awaiting review")
         native       <0x01>                              (a control byte)
now:     tallow run               Pending("awaiting review")   (interpreter fallback)
         --require-native        exit 1, "cannot print a data-carrying enum natively:
                                 it is a tagged struct, not a string …"
```

Unit variants agree on both planes — they print their discriminant. A variant with a
payload is a tagged struct natively, and the string printer used to walk its tag. The
native backend now refuses that print, so no garbage reaches stdout; rendering the
variant and its payload natively (a name table plus a formatter) is future work.

Status: refused (engine register #125, `tallowsphere` 35307b3).

## F-05 — calling a function value — **FIXED** (now `cases/18-fn-value-call.tl`)

```
before:  interpreter  42
         native        2   exit 0     (called a symbol that does not exist)
after:   both planes   42

fn apply(f: fn(i64, i64) -> i64, a: i64, b: i64) -> i64 { f(a, b) }
print(apply(add, 2, 40))
```

A function value is a pointer called through the closure ABI `i64 (ptr env, args…)`;
named functions get a thunk, non-capturing closures already had that signature, and a
`let` binding inherits the signature from its initialiser. Engine `f036b73` (#124).

## F-07 — a capturing closure across a call boundary — **FIXED** (#127, case 19)

```
fn apply(f: fn(i64) -> i64, x: i64) -> i64 { f(x) }
let triple = 3
print(apply({ y -> y * triple }, 14))

  --require-native  exit 1, "passes a capturing closure (captures 'triple') …"
  tallow run        42            (interpreter)
```

```
after #127: both planes print 42
```

A function value is now a `{code, env}` pair and the environment is heap-allocated, so a
capturing closure crosses a call boundary. Pinned as `cases/19-closures-capture.tl`.

## F-08 — a dropped `Result` is discarded silently — **FIXED** (#133)

```
fn bad() -> Result<i64> { bail "boom" }
fn main() { bad(); print("after") }

  both planes   "after", exit 0
  let r = bad() "after", exit 0 — and `tallow check` reports 0 warnings
```

Both planes now exit 1 with the message on stderr and stdout empty, and an `Ok` still
continues. Pinned by `tests/optional_match_unwrap.rs` in the engine.

## F-09 — an optional cannot be unwrapped natively — **FIXED** (#134)

```
let v = div(8, 2) ?? 0                      type error, both planes
div(9, 3) match { Some(x) -> x None -> 0 }   codegen: "unsupported subject shape"
```

`match` on a `T?` now compiles: `Some(x)` binds the payload with its declared type,
`None` takes the absent branch, and both planes agree. There is no `??` operator in the
language at all — the earlier text in this file named one that never existed. Binding a
`T?` to a `T` is rejected with `E0116` (#136).

## F-10 — index into a literal array-of-arrays (earlier labelled F-05) — **FIXED** (now `cases/65-nested-literal-index.tl`)

```
before (1.7.0):  interpreter  30      native  0      (exit 0, both)
after (b734017): both planes  30
```

The compiled plane silently printed the wrong element. Fixed in tallowsphere (commits e8d49cb,
14ce0f6); re-measured on both planes 2026-12-14 and promoted.
