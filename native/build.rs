use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Embeds the baked sprite sheets so Mona ships as a single portable file.
fn main() {
    let manifest = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let sheets = manifest.join("..").join("assets").join("sheets");
    let out = PathBuf::from(std::env::var("OUT_DIR").unwrap()).join("sheets.rs");

    println!("cargo:rerun-if-changed={}", sheets.display());

    let mut entries: Vec<(String, PathBuf)> = Vec::new();
    if let Ok(dir) = std::fs::read_dir(&sheets) {
        for item in dir.flatten() {
            let path = item.path();
            if path.extension().and_then(|e| e.to_str()) != Some("png") {
                continue;
            }
            if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
                entries.push((stem.to_string(), path));
            }
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let mut code = String::from("pub static SHEETS: &[(&str, &[u8])] = &[\n");
    for (name, path) in &entries {
        writeln!(
            code,
            "    ({:?}, include_bytes!({:?})),",
            name,
            canonical(path)
        )
        .unwrap();
    }
    code.push_str("];\n");
    std::fs::write(out, code).unwrap();
}

fn canonical(path: &Path) -> String {
    std::fs::canonicalize(path)
        .unwrap_or_else(|_| path.to_path_buf())
        .to_string_lossy()
        .trim_start_matches(r"\\?\")
        .replace('\\', "/")
}