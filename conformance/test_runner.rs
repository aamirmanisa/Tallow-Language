use super::*;
use std::{
    os::unix::fs::PermissionsExt,
    sync::atomic::{AtomicUsize, Ordering},
};
const OK: &str = r#"{"kind":"accept","stdout":"ok"}"#;
struct Fixture {
    dir: PathBuf,
    opts: Options,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.dir);
    }
}
impl Fixture {
    fn new() -> Self {
        static ID: AtomicUsize = AtomicUsize::new(0);
        let dir = env::temp_dir().join(format!(
            "language-{}-{}",
            std::process::id(),
            ID.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&dir).unwrap();
        let bin = dir.join("engine");
        fs::write(
            &bin,
            r#"#!/bin/sh
echo "$2" >> "$3.calls"
exec /bin/sh "$3" "$2"
"#,
        )
        .unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o700)).unwrap();
        let f = Self {
            dir,
            opts: Options {
                bin,
                only: String::new(),
                features: String::new(),
                refresh: false,
            },
        };
        f.write("a.tl", "printf ok");
        f.write("a.json", OK);
        f
    }
    fn write(&self, name: &str, data: &str) {
        fs::write(self.dir.join(name), data).unwrap()
    }
    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.dir.join(name)).unwrap()
    }
    fn run(&self, pass: bool, calls: usize) {
        assert_eq!(suite(&self.dir, &self.opts).is_ok(), pass);
        let mut count = 0;
        for name in ["a.tl.calls", "b.tl.calls"] {
            let p = self.dir.join(name);
            if p.exists() {
                count += self.read(name).lines().count();
                fs::remove_file(p).unwrap()
            }
        }
        assert_eq!(count, calls);
    }
}
#[test]
fn default_and_missing() {
    let mut f = Fixture::new();
    f.run(true, 2);
    f.opts.only = "absent".into();
    f.run(false, 0);
    f.opts.only.clear();
    fs::remove_file(f.dir.join("a.json")).unwrap();
    f.run(false, 0);
    f.opts.refresh = true;
    f.run(true, 2);
    assert_eq!(parse(f.read("a.json").as_bytes()).unwrap()["stdout"], "ok");
}
#[test]
fn reject_duplicate_and_invalid_metadata_before_launch() {
    let mut f = Fixture::new();
    for refresh in [false, true] {
        f.opts.refresh = refresh;
        for raw in [
            r#"{"kind":"reject","kind":"accept","stdout":"ok"}"#,
            r#"{"planes":["native"],"planes":["interpret"]}"#,
            "null",
            "{",
            "[]",
        ] {
            f.write("a.json", raw);
            f.run(false, 0);
            assert_eq!(f.read("a.json"), raw);
        }
        for val in [
            json!([]),
            json!(["unknown"]),
            json!(["native", "bad"]),
            json!(["native", "native"]),
            json!("native"),
            Value::Null,
        ] {
            f.write("a.json", &json!({"planes":val}).to_string());
            f.run(false, 0);
        }
    }
}
#[test]
fn selection_and_metadata() {
    let mut f = Fixture::new();
    f.opts.refresh = true;
    for plane in ["native", "interpret"] {
        let m = json!({"planes":[plane],"requires":"extra","requires_absent":"other","note":"keep","kind":"accept","stdout":"ok"});
        f.write("a.json", &m.to_string());
        f.opts.features.clear();
        f.run(false, 0);
        f.opts.features = "extra,other".into();
        f.run(false, 0);
        f.opts.features = "extra".into();
        f.run(true, 1);
        assert_eq!(parse(f.read("a.json").as_bytes()).unwrap(), m);
    }
}
#[test]
fn late_error_preserves_batch_and_invalid_json_continues() {
    let mut f = Fixture::new();
    f.opts.refresh = true;
    f.write("a.tl", "printf one");
    f.write("b.tl", "printf two");
    f.write("b.json", "{");
    f.run(false, 2);
    assert_eq!(f.read("a.json"), OK);
    f.write("a.json", "{");
    f.write("b.json", OK);
    f.run(false, 2);
    f.write("a.json", OK);
    f.run(true, 4);
    for (name, expected) in [("a.json", "one"), ("b.json", "two")] {
        assert_eq!(parse(f.read(name).as_bytes()).unwrap()["stdout"], expected)
    }
}
#[test]
fn divergence_and_unknown_errors_preserve_metadata() {
    let mut f = Fixture::new();
    f.opts.refresh = true;
    for script in [
        r#"printf %s "$1""#,
        r#"if [ "$1" = --interpret ]; then echo E0001 >&2; else echo E0002 >&2; fi; exit 1"#,
        "echo unavailable >&2; exit 1",
    ] {
        f.write("a.tl", script);
        f.run(false, 2);
        assert_eq!(f.read("a.json"), OK);
    }
}
#[test]
fn runtime_requires_evidence() {
    let mut f = Fixture::new();
    f.opts.refresh = true;
    f.write("a.tl", "echo 'expected failure E0117' >&2; exit 1");
    for msg in [
        json!(""),
        json!(" "),
        json!(false),
        Value::Null,
        json!("wrong"),
    ] {
        let m = json!({"kind":"runtime","message":msg}).to_string();
        f.write("a.json", &m);
        f.run(false, 2);
        assert_eq!(f.read("a.json"), m);
    }
    let meta = json!({"kind":"runtime","message":"expected failure","note":"preserve"});
    f.write("a.json", &meta.to_string());
    f.run(true, 2);
    assert_eq!(parse(f.read("a.json").as_bytes()).unwrap(), meta);
}
#[test]
fn diagnostic_boundaries() {
    let m = json!({"kind":"reject","code":"E0117"});
    assert!(agrees(&m, 1, "", "error[E0117]"));
    for wrong in ["E01170", "OTHER_E0117", "E0117a"] {
        assert!(!agrees(&m, 1, "", wrong))
    }
    for v in [Value::Null, json!(""), json!("  ")] {
        assert!(!agrees(
            &json!({"kind":"reject","code":v}),
            1,
            "",
            "unavailable"
        ));
        assert!(!agrees(
            &json!({"kind":"runtime","message":v}),
            1,
            "",
            "unavailable"
        ));
    }
}
#[test]
fn timeout_and_signal_cannot_refresh() {
    let mut f = Fixture::new();
    f.opts.refresh = true;
    for script in ["kill -KILL $$", "exec sleep 20"] {
        f.write("a.tl", script);
        f.run(false, 1);
        assert_eq!(f.read("a.json"), OK)
    }
}
#[test]
fn failed_rename_removes_temporary_file() {
    let f = Fixture::new();
    let target = f.dir.join("directory");
    fs::create_dir(&target).unwrap();
    let count = || fs::read_dir(&f.dir).unwrap().count();
    let before = count();
    assert!(save(&target, &json!({})).is_err());
    assert_eq!(before, count());
    assert!(target.is_dir());
}
