mod generate;
use regex::Regex;
use serde_json::Value;
use std::{env, fs};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn pin(data: &Value) -> Result<String> {
    let sha = data["engine_sha"].as_str().ok_or("missing pin")?;
    let date = data["generated"].as_str().ok_or("missing date")?;
    if !Regex::new(r"^[a-fA-F0-9]{40}$")?.is_match(sha)
        || !Regex::new(r"^20[0-9]{2}-[0-9]{2}-[0-9]{2}$")?.is_match(date)
    {
        return Err("invalid pin or date".into());
    }
    Ok(format!("sha={sha}\ndate={date}"))
}

fn check(text: &str, file: &str, pat: &str, want: &[u64]) -> Result<(usize, usize)> {
    let mut seen = 0;
    let mut bad = 0;
    for m in Regex::new(pat)?.captures_iter(text) {
        seen += 1;
        let line = 1 + text[..m.get(0).unwrap().start()].matches('\n').count();
        for (i, n) in want.iter().enumerate() {
            let got = m[i + 1].parse::<u64>()?;
            if got != *n {
                eprintln!("STALE {file}:{line} found {got}, expected {n}");
                bad += 1;
            }
        }
    }
    Ok((seen, bad))
}
fn counts(data: &Value) -> Result<()> {
    let codes = data["error_codes"].as_u64().ok_or("missing error_codes")?;
    let (mut cases, mut skipped) = (0, 0);
    for entry in fs::read_dir("conformance/cases")? {
        let p = entry?.path();
        if p.extension().is_some_and(|s| s == "tl") {
            let meta: Value = serde_json::from_slice(&fs::read(p.with_extension("json"))?)?;
            cases += 1;
            if meta
                .as_object()
                .ok_or("expected case object")?
                .contains_key("requires")
            {
                skipped += 1
            }
        }
    }
    if cases == 0 {
        return Err("empty corpus".into());
    }
    let run = cases - skipped;
    let summary = r"([0-9]+) case\(s\) run, ([0-9]+) skipped";
    let checks: &[(&str, &str, &[u64])] = &[
        ("README.md", r"error%20catalogue-([0-9]+)%20codes", &[codes]),
        ("README.md", r"error catalogue ([0-9]+) codes", &[codes]),
        (
            "README.md",
            r"\*\*([0-9]+) distinct `E…` codes\*\*",
            &[codes],
        ),
        ("README.md", r"conformance-([0-9]+)%20cases", &[cases]),
        ("README.md", r"!\[conformance ([0-9]+) cases\]", &[cases]),
        ("README.md", r"cases/ \(([0-9]+) programs", &[cases]),
        ("README.md", summary, &[run, skipped]),
        ("spec/README.md", r"the ([0-9]+)-code catalogue", &[codes]),
        ("spec/05-errors.md", r"\(([0-9]+) codes\)", &[codes]),
        ("conformance/README.md", summary, &[run, skipped]),
    ];
    let (mut seen, mut bad) = (0, 0);
    for (file, pat, want) in checks {
        let (n, b) = check(&fs::read_to_string(file)?, file, pat, want)?;
        seen += n;
        bad += b;
    }
    println!("{codes} error codes, {cases} cases ({run} run, {skipped} skipped), {seen} matches, {bad} stale");
    if bad > 0 || seen == 0 {
        return Err("invalid written counts".into());
    }
    Ok(())
}
fn main() -> Result<()> {
    match env::args().nth(1).as_deref() {
        Some("generate") => return generate::run(false),
        Some("drift") => return generate::run(true),
        _ => {}
    }
    let data: Value = serde_json::from_slice(&fs::read("spec/generated.json")?)?;
    match env::args().nth(1).as_deref() {
        Some("pin") => println!("{}", pin(&data)?),
        Some("counts") => counts(&data)?,
        _ => return Err("expected pin or counts".into()),
    }
    Ok(())
}
#[test]
fn stale() {
    assert_eq!(
        check("44/2 43/3", "doc", r"([0-9]+)/([0-9]+)", &[44, 2]).unwrap(),
        (2, 2)
    );
}
#[test]
fn invalid_pin() {
    let mut d = serde_json::json!({"engine_sha":"a".repeat(40),"generated":"2026-12-26"});
    assert!(pin(&d).is_ok());
    d["generated"] = "2026-12-26\nsha=unexpected".into();
    assert!(pin(&d).is_err());
}
