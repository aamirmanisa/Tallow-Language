use serde_json::{json, Value};
use std::{
    env, fs,
    io::Write,
    path::{Path, PathBuf},
    process::Command,
};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
use serde::de::{Error, MapAccess, Visitor};
use serde::Deserializer;
use std::collections::BTreeMap;

struct Unique;
impl<'de> Visitor<'de> for Unique {
    type Value = BTreeMap<String, Value>;
    fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str("case object")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> Result<Self::Value, M::Error> {
        let mut fields = BTreeMap::new();
        while let Some((k, v)) = map.next_entry()? {
            if fields.insert(k, v).is_some() {
                return Err(M::Error::custom("duplicate field"));
            }
        }
        Ok(fields)
    }
}
fn parse(bytes: &[u8]) -> Result<Value, serde_json::Error> {
    let mut d = serde_json::Deserializer::from_slice(bytes);
    let v = d.deserialize_map(Unique)?;
    d.end()?;
    Ok(Value::Object(v.into_iter().collect()))
}
fn agrees(m: &Value, exit: i32, out: &str, err: &str) -> bool {
    match m["kind"].as_str() {
        Some("accept") => exit == 0 && m["stdout"] == out,
        Some("reject") => {
            exit != 0
                && m["code"].as_str().is_some_and(|c| {
                    c.len() == 5
                        && c.starts_with('E')
                        && c[1..].bytes().all(|b| b.is_ascii_digit())
                        && err
                            .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                            .any(|s| s == c)
                })
        }
        Some("runtime") => {
            exit != 0
                && m["message"]
                    .as_str()
                    .is_some_and(|s| !s.trim().is_empty() && err.contains(s))
        }
        _ => false,
    }
}
fn expectation(m: &Value, exit: i32, out: &str, err: &str) -> Res<Value> {
    if exit == 0 {
        return Ok(json!({"kind":"accept","stdout":out}));
    }
    if m["kind"] == "runtime" {
        if !agrees(m, exit, out, err) {
            return Err("runtime diagnostic missing or changed".into());
        }
        return Ok(json!({"kind":"runtime","message":m["message"]}));
    }
    if err.contains("non-exhaustive match") {
        return Ok(json!({"kind":"runtime","message":"non-exhaustive match"}));
    }
    let pattern = regex::Regex::new(r"\bE[0-9]{4}\b")?;
    let code = pattern.find(err).ok_or("unrecognized failure")?.as_str();
    Ok(json!({"kind":"reject","code":code}))
}
struct Options {
    bin: PathBuf,
    features: String,
    only: String,
    refresh: bool,
}
fn case(path: &Path, opts: &Options, pending: &mut Vec<(PathBuf, Value)>) -> Res<usize> {
    let meta = path.with_extension("json");
    let mut m = match fs::read(&meta) {
        Ok(bytes) => parse(&bytes)?,
        Err(e) if opts.refresh && e.kind() == std::io::ErrorKind::NotFound => json!({}),
        Err(e) => return Err(e.into()),
    };
    let features = &opts.features;
    let bin = &opts.bin;
    let mut results = Vec::new();
    let planes = m
        .get("planes")
        .cloned()
        .unwrap_or_else(|| serde_json::json!(["interpret", "native"]));
    let names = planes.as_array().ok_or("expected planes array")?;
    if names.is_empty()
        || names.len()
            != usize::from(names.contains(&"native".into()))
                + usize::from(names.contains(&"interpret".into()))
    {
        return Err("invalid planes".into());
    }
    for k in ["requires", "requires_absent", "requires_env"] {
        if m.get(k).is_some_and(|v| !v.is_string()) {
            return Err(format!("invalid {k}").into());
        }
    }
    let has = |s: &str| !s.is_empty() && features.split(',').any(|f| f.trim() == s);
    if m["requires"]
        .as_str()
        .is_some_and(|s| !s.is_empty() && !has(s))
        || m["requires_absent"].as_str().is_some_and(has)
        || m["requires_env"]
            .as_str()
            .is_some_and(|s| !s.is_empty() && env::var_os(s).is_none_or(|v| v.is_empty()))
    {
        return Ok(0);
    }
    for (name, arg) in [("interpret", "--interpret"), ("native", "--require-native")] {
        if !names.contains(&name.into()) {
            continue;
        }
        let mut cmd = Command::new("timeout");
        cmd.env_clear()
            .env("PATH", env::var_os("PATH").ok_or("PATH missing")?)
            .env("TALLOW_ALLOW_DIRECT", "1");
        if let Some(v) = env::var_os("TALLOW_SCOPE_REGISTER") {
            cmd.env("TALLOW_SCOPE_REGISTER", v);
        }
        let res = cmd
            .args(["-k", "5", if cfg!(test) { "2" } else { "120" }])
            .arg(bin)
            .args(["run", arg])
            .arg(path)
            .output()?;
        let exit = res.status.code().ok_or("signal")?;
        let err = std::str::from_utf8(&res.stderr)?;
        if exit >= 124 {
            return Err(format!("{name} infrastructure failure or signal {exit}").into());
        }
        let out = std::str::from_utf8(&res.stdout)?;
        results.push((name, exit, out.to_owned(), err.to_owned()));
    }
    let mut first = None;
    for (name, exit, out, err) in &results {
        if opts.refresh {
            let current = (*exit, out, expectation(&m, *exit, out, err)?);
            if first.as_ref().is_some_and(|f| f != &current) {
                return Err("planes disagree, refresh refused".into());
            }
            first = Some(current);
        } else if !agrees(&m, *exit, out, err) {
            return Err(format!(
                "{name} exit {exit}, stdout {out:?}, stderr {}",
                err.chars().take(240).collect::<String>()
            )
            .into());
        }
    }
    if let Some((_, _, updated)) = first {
        let fields = m.as_object_mut().unwrap();
        for k in ["kind", "stdout", "message", "code"] {
            fields.remove(k);
        }
        fields.extend(updated.as_object().unwrap().clone());
        pending.push((meta, m));
    }
    Ok(results.len())
}
fn save(path: &Path, value: &Value) -> Res<()> {
    let tmp = path.with_extension(format!("json.{}.tmp", std::process::id()));
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&tmp)?;
    let result = (|| -> Res<()> {
        writeln!(file, "{}", serde_json::to_string_pretty(value)?)?;
        if path.try_exists()? {
            file.set_permissions(fs::metadata(path)?.permissions())?
        }
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(tmp);
    }
    result
}
fn suite(dir: &Path, opts: &Options) -> Res<()> {
    let mut cases = fs::read_dir(dir)?
        .map(|e| e.map(|v| v.path()))
        .collect::<Result<Vec<_>, _>>()?;
    cases.sort();
    let mut pending = vec![];
    let (mut ran, mut skipped, mut failed, mut executions) = (0, 0, 0, 0);
    for p in cases {
        if p.extension().is_none_or(|s| s != "tl")
            || !p
                .file_name()
                .unwrap()
                .to_string_lossy()
                .contains(&opts.only)
        {
            continue;
        }
        match case(&p, opts, &mut pending) {
            Ok(0) => {
                skipped += 1;
                println!("SKIP {}", p.display())
            }
            Ok(n) => {
                ran += 1;
                executions += n
            }
            Err(e) => {
                failed += 1;
                eprintln!("FAIL {} {e}", p.display())
            }
        }
    }
    println!(
        "Execution count: {executions}\n{failed} failure(s), {ran} case(s) run, {skipped} skipped"
    );
    if failed != 0 || executions == 0 {
        return Err("conformance failed or no executions".into());
    }
    for (path, value) in pending {
        save(&path, &value)?;
    }
    Ok(())
}
fn main() -> Res<()> {
    let mut args = env::args().skip(1);
    let mut opts = Options {
        bin: PathBuf::new(),
        features: String::new(),
        only: String::new(),
        refresh: false,
    };
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--tallow" => opts.bin = args.next().ok_or("missing binary")?.into(),
            "--only" => opts.only = args.next().ok_or("missing filter")?,
            "--features" => opts.features = args.next().ok_or("missing features")?,
            "--refresh" => opts.refresh = true,
            _ => return Err(format!("unexpected option {arg}").into()),
        }
    }
    if opts.bin.as_os_str().is_empty() {
        return Err("--tallow required".into());
    }
    suite(
        &Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../conformance/cases")
            .canonicalize()?,
        &opts,
    )
}

#[cfg(all(test, unix))]
#[path = "test_runner.rs"]
mod tests;
