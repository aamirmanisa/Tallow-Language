# 3. Types

Tallow is statically typed: every binding, field, parameter and return value has a type
fixed at compile time. There is no implicit `nil` for non-optional types and no implicit
conversion between numeric types, with one exception: an integer *literal* fills a float slot
exactly (§3.1).

## 3.1 Built-in types

| Type | Meaning |
|---|---|
| `bool` | `true` / `false` |
| `i8` `i16` `i32` `i64` `i128` `isize` | signed integers |
| `u8` `u16` `u32` `u64` `u128` `usize` | unsigned integers |
| `f32` `f64` | IEEE-754 floats |
| `String` | UTF-8 text |
| `Bytes` | byte buffer |
| `char` | one character |
| `nil` | the absent value; the only inhabitant of `T?` when no value is present |

An integer literal has type `i64` unless the context demands otherwise; a float literal has
type `f64`. A name that is not a built-in and not declared in scope is **E0127** (`type … is not
defined in this scope`) — an error: a typo in a type position must not change a value's type.
(Until 2026-12 this was warning W0100 with a fallback to the default integer.)

**Integers in float positions.** An integer *literal*, optionally negated, may appear wherever a
float is required — argument, return value, default value, struct field, `let`/`var`
annotation, assignment — and denotes the exactly equal float: `2` is `2.0`. Any other integer
value (a variable, a call result, an expression such as `n + 1`) in such a position is **E0117**;
convert it explicitly with `n as f64` or `n.to_float()`. Arithmetic that mixes an integer and a
float operand (`n + 0.5`) is not covered by this rule and is unchanged.

`Int` and `Float` are language type names, not only manifest spellings: `Int` is a
128-bit integer and `Float` is `f64`, matching the literal types in §1. User code may
write `fn f(x: Int)` and it resolves (it is not an unknown name, E0127), and the stdlib
declaration files use the same names. Use `i64` / `f64` when you mean those widths
specifically.

## 3.2 Composite types

```
[]T        slice of T                    []String, [][]Float
T?         optional T                    i64?, WaitResult?
(A, B)     tuple                        (String, i64)
fn(T) -> R function value               fn(i64) -> i64
Result<T>  success or error              Result<i64>
Box<T>     heap indirection              Box<Node>
impl T     opaque trait implementor      impl Iterator
dyn T      dynamic trait object          dyn Iterator
Name<T>    user generic                  Map<String, i64>
```

Slices are the only sequence type; there is no fixed-size array type. `[]T` may be nested
(`[][]Float`), and a slice of structs (`[]Item`) is the normal way to return extracted rows.

## 3.3 Optionals

`T?` is a value that is either a `T` or `nil`.

- `nil` is assignable only to an optional.
- `x == nil` and `x != nil` are always legal on an optional and are the only comparisons
  that do not require unwrapping.
- Printing an optional prints the payload (`5`) or `nil`.
- A `T` flows into a `T?` slot implicitly: `let x: i64? = 3`, `return n` from a
  `-> i64?` function, and an `i64` argument to an `i64?` parameter all wrap.
- The reverse is not implicit. A `T?` bound or assigned to a `T` is
  `E0116` ("cannot bind `T?` to a `T` without a check"). **Arithmetic on an optional is
  rejected** as well: `r.elapsed_ms + 1` with `elapsed_ms: i64?` is
  `E0110 left operand of + must be numeric, got i64?`.
- Unwrap with `match`:

  ```tallow
  let half = div(10, 2) match {
      Some(x) -> x
      None -> 0 - 1
  }
  ```

  `Some(x)` binds the payload with the element type, `None` takes the absent branch; both
  arms must produce the same type. A `match` that has a `Some` arm and no `None` or
  wildcard arm emits **W0120** at check time and fails at runtime when the value is absent.
  `if let` covers the single-arm form.
- The `?` operator is for `Result<T>`, not for optionals (`expr?` on `T?` is **E0111**),
  and the language has no nil-coalescing operator: `match` (or `if let`) is the read side.

## 3.4 Results

`Result<T>` is `Ok(value)` or `Err(message)`. It is an ordinary generic type from the
standard library, with three language-level affordances:

- `bail expr` constructs an `Err` and returns it from the enclosing function, whose return
  type MUST be a `Result` — **E0126** otherwise. The parser desugars `bail expr` to
  `return Err(expr)`, so an explicit `return Err(..)` from a non-`Result` function is the
  same error: measured on 1.6.0, both spellings report
  `error[E0126]: bail requires the enclosing function to return Result<T>, found i64`.
- The `?` postfix operator propagates on `Result<T>` (**E0111** on `T?` or any other
  concrete non-`Result` type): on `Err` it returns from the enclosing function with
  that error; on `Ok` it yields the payload.
- `match` on a `Result` uses variant patterns `Ok(x)` / `Err(e)`.

A function returning `Result<T>` MUST return a value of that type on every path; the
type checker does not insert an implicit `Ok`.

## 3.5 Functions and closures

A function value has type `fn(T, U) -> R`. Closures are function values with captured
environment; their type is the same `fn(...) -> R`.

Portability note: the reference native backend represents a function value as a `{code, env}` pair
with a heap-allocated environment called through the closure ABI `i64 (ptr env, args…)`, so both
non-capturing `fn(..)` bindings (F-05, fixed) and capturing closures crossing a call boundary
(F-07, fixed in #127, `cases/19-closures-capture.tl`) run on both planes, as do direct calls of a
capturing closure (`cases/63-closure-direct-call.tl`).

A method declared in an `impl` block receives `self` as its first parameter and is called
with dot syntax (`page.title`, `page.goto(url)`). A trait declares method signatures;
`impl Trait for Type` must provide every non-default method or the program is rejected
(**E0401**), and naming a trait that does not exist is **E0400**.

## 3.6 Mutability and visibility

- `let` binds immutably; assigning to a `let` binding is an error.
- `var` binds mutably.
- `const` is an item-level immutable binding and MUST have a type and an initialiser.
- Struct fields may carry the qualifiers `private` and `secret` (`private: SecretBytes`).
  A `secret` field is a type qualifier with policy consequences: passes such as the
  constant-time and secret-handling checks treat it as sensitive material, and the
  diagnostics for misusing it are in §5 (W12xx).

## 3.7 Diagnostics that are warnings

Not every type irregularity is fatal. A condition that is not `bool` produces **W0103** and is
evaluated by the truthiness rules of §4.2: a warning, because the program still has a defined
meaning. A conforming implementation MUST emit the diagnostic and MUST apply the same rule, or
reject the program outright — silently doing something else is not conforming. (An undefined
type name is no longer in this section: it is error E0127, §3.1.)

Codes are not reused. W0100 is retired: it named an undefined type until that became E0127, and
the legal pass's advisory for `fetch()` in a function declared `personal_data: true` with no browser
operations, which shared the code, is now **W0105** (still a warning).

**Strict mode.** `--deny-warnings` on `tallow check`, `tallow run` and `tallow build` — or
`TALLOW_DENY_WARNINGS=1`, or `[check] deny_warnings = true` in the `tallow.toml` beside the
program (or in its parent directory) — turns every warning, W0103 included, into an error. It
is applied before either execution plane is chosen, so the interpreter and the compiler refuse
the same programs.
