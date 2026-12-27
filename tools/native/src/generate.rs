use super::{Regex, Result};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
const LEX: &str = r###"# 1. Lexical structure

## 1.1 Keywords

These are the reserved words of the language. They are recognised by the lexer and
cannot be used as identifiers. `_` is reserved as a pattern wildcard.

| Keyword | Token |
|---|---|
"###;
const OPS: &str = r###"
## 1.2 Operators and punctuation

| Spelling | Token |
|---|---|
"###;
const LITERALS: &str = r###"
## 1.3 Literals

- **Int**: decimal digits, with `_` separators; an `i128` internally.
- **Float**: digits with a `.` and/or exponent; `f64`.
- **String**: double-quoted, with `\n`, `\t`, `\r`, `\\`, `\"`, `\0`, `\xHH` escapes.
- **Interpolated string**: `"text {expr} more"` compiles to StringStart/StringMid/StringEnd
  tokens; the lexer, not the parser, splits it.
- **Bool**: `true`, `false`. **Nil**: `nil`.
- Comments: `//` to end of line, `/* … */` block. Doc comments are `///`.

"###;
const ERRORS: &str = r###"# 5. Error catalogue

Every diagnostic code the reference implementation emits (@errors codes), with the
pass that raises it. The **code** is part of the specification — tooling may match on it.
The **message** is not: it is assembled at runtime and may be reworded in any release.

| Code | Emitted by |
|---|---|
"###;
const WARN: &str = r###"
## Warnings

Non-fatal warning diagnostics emitted by the reference implementation (@warnings warnings),
with the pass that emits each code.

| Code | Emitted by |
|---|---|
"###;
const LIB: &str = r###"# 6. Standard library index

@modules modules, @total declarations: @free free functions, @methods methods on @types types. Signatures are the contract; behaviour notes are
the declaration's own documentation. I/O modules are engine surfaces — see the note in the README.

Every declaration in `stdlib/*.tl` appears here. The index is generated from those files, so
a function the spec does not list is a function the language does not have.

## Modules

"###;
fn lexer(src: &str) -> Result<(String, usize, usize)> {
    let block = src
        .split_once("let kind = match text {")
        .ok_or("keyword match missing")?
        .1
        .split_once('}')
        .ok_or("unterminated keyword match")?
        .0;
    let mut text = LEX.to_owned();
    let mut words = BTreeSet::new();
    for c in Regex::new(r#""([a-z_][a-z0-9_]*)"\s*=>\s*TokenKind::(\w+)"#)?.captures_iter(block) {
        if words.insert((c[1].to_owned(), c[2].to_owned())) {
            writeln!(text, "| `{}` | `{}` |", &c[1], &c[2])?;
        }
    }
    text += OPS;
    let body = src
        .split_once("pub enum TokenKind {")
        .ok_or("missing TokenKind")?
        .1
        .split_once("\n}")
        .ok_or("unterminated TokenKind")?
        .0;
    let heading = Regex::new(r"^\s*//\s*──\s*(.+?)\s*──")?;
    let token = Regex::new(r"^\s*([A-Z]\w*)(?:\([^)]*\))?,\s*//\s*(.+)$")?;
    let mut section = String::new();
    let mut count = 0;
    for line in body.lines() {
        if let Some(c) = heading.captures(line) {
            section = c[1].to_owned();
            continue;
        }
        if !matches!(section.as_str(), "Operators" | "Delimiters" | "Punctuation") {
            continue;
        }
        if let Some(c) = token.captures(line) {
            let mut spelling = c[2].trim();
            if !spelling.trim_matches('.').is_empty() {
                spelling = spelling.strip_suffix('.').unwrap_or(spelling)
            }
            let s = spelling.split(" (").next().unwrap().trim();
            writeln!(text, "| `{s}` | {} (`{section}`) |", &c[1])?;
            count += 1;
        }
    }
    text += LITERALS;
    if count == 0 || words.is_empty() {
        return Err("empty lexical table".into());
    }
    Ok((text, words.len(), count))
}
type Codes = BTreeMap<String, BTreeSet<String>>;
fn codes(dir: &Path, re: &Regex, table: &mut Codes) -> Result<()> {
    for e in fs::read_dir(dir)? {
        let e = e?;
        let p = e.path();
        let name = e
            .file_name()
            .into_string()
            .map_err(|_| "invalid filename")?;
        if name.starts_with('.') || e.file_type()?.is_symlink() {
            continue;
        }
        if p.is_dir() {
            codes(&p, re, table)?;
            continue;
        }
        if !name.ends_with(".rs")
            || name.ends_with("_tests.rs")
            || matches!(
                name.as_str(),
                "tests.rs" | "docs_examples.rs" | "doctest_cmd.rs" | "error_explain.rs"
            )
        {
            continue;
        }
        for c in re.captures_iter(&fs::read_to_string(p)?) {
            table
                .entry(c[1].to_owned())
                .or_default()
                .insert(name.clone());
        }
    }
    Ok(())
}
fn diagnostics(src: &Path) -> Result<(String, usize, usize)> {
    let mut table = Codes::new();
    codes(src, &Regex::new(r#""([EW][0-9]{4})""#)?, &mut table)?;
    let n = table.keys().filter(|k| k.starts_with('E')).count();
    let w = table.len() - n;
    let mut out = ERRORS.replace("@errors", &n.to_string());
    for (i, (code, files)) in table.into_iter().enumerate() {
        if i == n {
            out += &WARN.replace("@warnings", &w.to_string());
        }
        writeln!(
            out,
            "| `{code}` | `{}` |",
            files.into_iter().collect::<Vec<_>>().join(", ")
        )?;
    }
    Ok((out, n, w))
}
#[derive(Default)]
struct Module {
    name: String,
    doc: String,
    types: Vec<(String, String)>,
    functions: Vec<Function>,
}
struct Function {
    name: String,
    owner: String,
    sig: String,
    doc: String,
}
fn balance(s: &str, left: char, right: char) -> isize {
    s.matches(left).count() as isize - s.matches(right).count() as isize
}
fn module(name: String, source: &str) -> Result<Module> {
    let mut m = Module {
        name,
        ..Default::default()
    };
    let raw = Regex::new(r"^\s*(?:native\s+)?fn\s+[A-Za-z_]\w*(?:\.[a-z_]\w*)?(?:<[^>]*>)?\s*\(")?;
    let module = Regex::new(r"^module\s+([\w.]+)")?;
    let ty = Regex::new(r"^struct\s+(\w+)")?;
    let imp = Regex::new(r"^impl\s+(?:<[^>]*>\s*)?(\w+)")?;
    let fun = Regex::new(
        r"^(?:native\s+)?fn\s+([A-Za-z_]\w*)(?:\.([a-z_]\w*))?(?:<[^>]*>)?\s*\((.*?)\)\s*(?:->\s*([^{]+?))?\s*(?:\{.*)?$",
    )?;
    let mut header = true;
    let mut intro = vec![];
    let mut prose = vec![];
    let mut pending = vec![];
    let mut owner = String::new();
    let mut depth = 0;
    let mut lines = source.lines().map(str::trim);
    while let Some(line) = lines.next() {
        let mut joined = line.to_string();
        if raw.is_match(line) {
            while balance(&joined, '(', ')') > 0 {
                joined.push(' ');
                joined += lines.next().ok_or("unclosed signature")?;
            }
        }
        let s = joined.as_str();
        if let Some(comment) = s.strip_prefix("///") {
            pending.push(comment.trim().to_owned());
            continue;
        }
        if let Some(comment) = s.strip_prefix("//") {
            let clean = comment
                .replace('─', " ")
                .split_whitespace()
                .collect::<Vec<_>>()
                .join(" ");
            if !clean.is_empty() && (header || !clean.trim_matches(['-', '—', ' ']).is_empty()) {
                prose.push(clean.clone());
                if header {
                    intro.push(clean)
                } else {
                    pending.push(clean)
                }
            }
            continue;
        }
        header = false;
        if let Some(c) = module.captures(s) {
            m.name = c[1].to_owned()
        } else if let Some(c) = ty.captures(s) {
            m.types.push((c[1].to_owned(), pending.join(" ")));
            depth += balance(s, '{', '}')
        } else if let Some(c) = imp.captures(s) {
            owner = c[1].to_owned();
            depth = balance(s, '{', '}')
        } else if let Some(c) = fun.captures(s) {
            let (name, who) = match c.get(2) {
                Some(method) => (method.as_str(), &c[1]),
                None => (&c[1], owner.as_str()),
            };
            let mut sig = format!("{name}({})", &c[3]);
            if let Some(ret) = c.get(4).filter(|v| !v.as_str().trim().is_empty()) {
                write!(sig, " -> {}", ret.as_str().trim())?
            }
            m.functions.push(Function {
                name: name.to_owned(),
                owner: who.to_owned(),
                sig,
                doc: pending.join(" "),
            });
            if !owner.is_empty() {
                depth += balance(s, '{', '}')
            }
        } else if s == "}" {
            depth -= 1;
            if depth <= 0 {
                owner.clear();
                depth = 0
            }
            continue;
        }
        if !s.starts_with('#') {
            pending.clear()
        }
    }
    if m.functions.len() != source.lines().filter(|l| raw.is_match(l)).count() {
        return Err(format!("incomplete index for {}", m.name).into());
    }
    m.doc = if m.functions.is_empty() && m.types.is_empty() {
        prose
    } else {
        intro
    }
    .join(" ");
    Ok(m)
}
fn library(dir: &Path) -> Result<(String, usize, usize)> {
    let mut paths = fs::read_dir(dir)?
        .map(|p| p.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()?;
    paths.sort();
    let mut modules = vec![];
    for p in paths {
        if p.extension().is_some_and(|s| s == "tl") {
            modules.push(module(
                p.file_stem().unwrap().to_string_lossy().into_owned(),
                &fs::read_to_string(&p)?,
            )?);
        }
    }
    let total = modules.iter().map(|m| m.functions.len()).sum::<usize>();
    let free = modules
        .iter()
        .flat_map(|m| &m.functions)
        .filter(|f| f.owner.is_empty())
        .count();
    let types = modules.iter().map(|m| m.types.len()).sum::<usize>();
    if total == 0 {
        return Err("empty library".into());
    }
    let mut out = LIB
        .replace("@modules", &modules.len().to_string())
        .replace("@total", &total.to_string())
        .replace("@free", &free.to_string())
        .replace("@methods", &(total - free).to_string())
        .replace("@types", &types.to_string());
    for m in &modules {
        writeln!(
            out,
            "- [`{}`](#{}) — {}",
            m.name,
            m.name.replace('.', "").replace('_', "-"),
            m.doc.chars().take(90).collect::<String>()
        )?;
    }
    for m in &modules {
        writeln!(
            out,
            "\n<a id=\"{}\"></a>\n## `{}`\n",
            m.name.replace(['.', '_'], "-"),
            m.name
        )?;
        if !m.doc.is_empty() {
            writeln!(out, "{}\n", m.doc)?
        }
        if !m.types.is_empty() {
            out += "### Types\n\n";
            for (name, doc) in &m.types {
                write!(out, "- `{name}`")?;
                if !doc.is_empty() {
                    write!(out, " — {doc}")?
                }
                out.push('\n');
            }
            out.push('\n');
        }
        let mut owners = vec![""];
        for f in &m.functions {
            if !owners.contains(&f.owner.as_str()) {
                owners.push(&f.owner)
            }
        }
        for owner in owners {
            let group = m
                .functions
                .iter()
                .filter(|f| f.owner == owner)
                .collect::<Vec<_>>();
            if group.is_empty() {
                continue;
            }
            if owner.is_empty() {
                out += "### Functions\n\n"
            } else {
                writeln!(out, "### `{owner}` methods\n")?
            }
            out += "```tallow\n";
            for f in &group {
                writeln!(out, "fn {}", f.sig)?
            }
            out += "```\n\n";
            for f in group {
                if !f.doc.is_empty() {
                    writeln!(out, "- `{}` — {}", f.name, f.doc)?
                }
            }
            out.push('\n');
        }
        if m.functions.is_empty() && m.types.is_empty() {
            out += if m.doc.is_empty() {
                "_No declarations._\n\n"
            } else {
                "_No declarations in the `.tl` surface — this module's native surface is documented in the prose above._\n\n"
            }
        }
    }
    Ok((out, modules.len(), total))
}
fn output(cmd: &mut Command) -> Result<String> {
    let result = cmd.output()?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).into_owned().into());
    }
    Ok(String::from_utf8(result.stdout)?.trim().to_owned())
}
pub fn run(drift: bool) -> Result<()> {
    let mut args = std::env::args().skip(2);
    let mut engine = None;
    let mut repo = PathBuf::from(".");
    let mut date = None;
    while let Some(flag) = args.next() {
        let value = args.next().ok_or("missing option value")?;
        match flag.as_str() {
            "--engine" => engine = Some(PathBuf::from(value)),
            "--repo" => repo = value.into(),
            "--date" => date = Some(value),
            _ => return Err("unexpected argument".into()),
        }
    }
    let engine = engine.ok_or("--engine required")?.canonicalize()?;
    let sha = output(
        Command::new("git")
            .current_dir(&engine)
            .args(["rev-parse", "HEAD"]),
    )?;
    let date = match date {
        Some(s) => s,
        None => output(Command::new("date").args(["-u", "+%Y-%m-%d"]))?,
    };
    super::pin(&serde_json::json!({"engine_sha":sha,"generated":date}))?;
    let (lex, k, t) = lexer(&fs::read_to_string(engine.join("src/lexer.rs"))?)?;
    let (diag, e, w) = diagnostics(&engine.join("src"))?;
    let (lib, m, f) = library(&engine.join("stdlib"))?;
    let header=format!("<!-- generated by tools/native from {} ({date}); do not edit by hand -->\n<!-- regenerate: cargo run --locked --manifest-path tools/native/Cargo.toml -- generate --engine <tallowsphere> -->\n\n\n",&sha[..7]);
    let metadata = format!(
        r#"{{
  "engine_sha": "{sha}",
  "generated": "{date}",
  "keywords": {k},
  "tokens": {t},
  "error_codes": {e},
  "warning_codes": {w},
  "stdlib_modules": {m},
  "stdlib_fns": {f}
}}"#
    );
    let dir = repo.join("spec");
    let files = [
        ("01-lexical.md", lex),
        ("05-errors.md", diag),
        ("06-stdlib.md", lib),
    ];
    if drift {
        let old: serde_json::Value =
            serde_json::from_slice(&fs::read(dir.join("generated.json"))?)?;
        super::pin(&old)?;
        let fresh: serde_json::Value = serde_json::from_str(&metadata)?;
        for key in [
            "keywords",
            "tokens",
            "error_codes",
            "warning_codes",
            "stdlib_modules",
            "stdlib_fns",
        ] {
            if old[key] != fresh[key] {
                return Err(format!("drift in {key}").into());
            }
        }
        let old_sha = old["engine_sha"].as_str().unwrap();
        let old_header = header.replacen(&sha[..7], &old_sha[..7], 1).replacen(
            &date,
            old["generated"].as_str().unwrap(),
            1,
        );
        for (name, body) in files {
            if fs::read_to_string(dir.join(name))? != format!("{old_header}{body}") {
                return Err(format!("content drift in {name}").into());
            }
        }
        if old_sha != sha {
            println!("Pin differs but generated content matches")
        }
    } else {
        fs::create_dir_all(&dir)?;
        for (name, body) in files {
            fs::write(dir.join(name), format!("{header}{body}"))?
        }
        fs::write(dir.join("generated.json"), metadata)?;
    }
    println!("{k} keywords, {t} tokens, {e} error codes, {w} warnings, {m} modules, {f} functions");
    Ok(())
}
#[test]
fn multiline_and_methods() {
    let m = module(
        "example".into(),
        "impl A {\nfn f(\n x: int\n) -> int {\n}\nfn g()\n}\nfn h()",
    )
    .unwrap();
    assert_eq!(m.functions.len(), 3);
    assert_eq!(m.functions[1].owner, "A");
    assert_eq!(m.functions[2].owner, "");
}
