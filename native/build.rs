use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// Embeds sprite sheets and optional Luna.ico for a single portable file.
fn main() {
    #[cfg(windows)]
    {
        let icon = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap()).join("Luna.ico");
        if icon.exists() {
            let mut res = winres::WindowsResource::new();
            res.set_icon(icon.to_str().unwrap());
            res.set("FileDescription", "Luna desktop cat");
            res.set("ProductName", "Luna");
            res.set("LegalCopyright", "MIT; sprites from Mona (himself65/Mona)");
            if let Err(err) = res.compile() {
                eprintln!("winres: {err}");
            }
        }
    }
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