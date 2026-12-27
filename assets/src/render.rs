// Run from the repository root. The dark SVGs retain the original outlined
// lettering and editable geometry. Their light counterparts differ only in ink.
use std::{env, fs, path::Path, process::Command};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const COLORS: [(&str, &str); 13] = [
    ("#0D0C0B", "#FBF8F2"),
    ("#131110", "#F5F0E6"),
    ("#171513", "#FFFFFF"),
    ("#1D1A17", "#F7F2E8"),
    ("#2E2924", "#E0D6C4"),
    ("#F4EFE6", "#17150F"),
    ("#A79E8F", "#6B6459"),
    ("#6E675D", "#9A9184"),
    ("#E39B3E", "#A35C05"),
    ("#8A5A1E", "#D9A96A"),
    ("#6FAF8A", "#2F7A53"),
    ("#D2705C", "#A8402C"),
    ("#1A1715", "#EDE5D7"),
];
fn light(s: &str) -> String {
    COLORS
        .iter()
        .fold(s.to_owned(), |svg, (a, b)| svg.replace(a, b))
}
fn dimension(svg: &str, field: &str) -> Result<u32> {
    let value = svg
        .split('>')
        .next()
        .unwrap()
        .split_once(&format!(" {field}=\""))
        .ok_or("missing SVG dimension")?
        .1
        .split('"')
        .next()
        .unwrap();
    Ok(value.parse()?)
}
fn render(svg: &Path, out: &Path) -> Result<()> {
    let text = fs::read_to_string(svg)?;
    let width = dimension(&text, "width")?;
    let height = dimension(&text, "height")?;
    let status = Command::new("inkscape")
        .arg(svg)
        .arg("--export-area-page")
        .arg("--export-type=png")
        .arg(format!("--export-filename={}", out.display()))
        .status()?;
    if !status.success() {
        return Err("Inkscape export failed".into());
    }
    let bytes = fs::read(out)?;
    if bytes.len() < 24
        || &bytes[..8] != b"\x89PNG\r\n\x1a\n"
        || bytes[16..20] != width.to_be_bytes()
        || bytes[20..24] != height.to_be_bytes()
    {
        return Err("invalid PNG dimensions".into());
    }
    println!("{} {width}x{height}", out.display());
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let check = match args.as_slice() {
        [] => false,
        [s] if s == "--check" => true,
        _ => return Err("render [--check]".into()),
    };
    let root = Path::new("assets");
    for name in ["lang-hero", "lang-planes"] {
        let dark = root.join(format!("src/{name}-dark.svg"));
        let pale = root.join(format!("src/{name}-light.svg"));
        let generated = light(&fs::read_to_string(&dark)?);
        if check {
            if fs::read_to_string(pale)? != generated {
                return Err(format!("{name} has theme drift").into());
            }
            continue;
        }
        fs::write(&pale, generated)?;
        for source in [dark, pale] {
            let png = root.join(source.file_name().unwrap()).with_extension("png");
            let tmp = png.with_extension(format!("{}.tmp.png", std::process::id()));
            if let Err(e) = render(&source, &tmp).and_then(|_| Ok(fs::rename(&tmp, &png)?)) {
                let _ = fs::remove_file(tmp);
                return Err(e);
            }
        }
    }
    Ok(())
}
