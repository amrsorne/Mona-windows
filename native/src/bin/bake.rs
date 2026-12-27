//! Downscales the original 256 px sprite sheets to the largest size the app
//! can display. Run once after changing artwork:
//!   cargo run --release --bin bake -- ../assets/resources ../assets/sheets

use std::fs::{self, File};
use std::io::{BufWriter, Read};
use std::path::{Path, PathBuf};

const TARGET: usize = 128;
const COLUMNS: usize = 4;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let src = PathBuf::from(args.get(1).cloned().unwrap_or("../assets/resources".into()));
    let dst = PathBuf::from(args.get(2).cloned().unwrap_or("../assets/sheets".into()));
    if let Err(e) = fs::create_dir_all(&dst) {
        eprintln!("cannot create {}: {e}", dst.display());
        return;
    }

    let mut total_in = 0u64;
    let mut total_out = 0u64;
    let mut count = 0;
    let Ok(entries) = fs::read_dir(&src) else {
        eprintln!("cannot read {}", src.display());
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("png") {
            continue;
        }
        let out = dst.join(path.file_name().unwrap());
        match shrink(&path, &out) {
            Ok(()) => {
                total_in += fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
                total_out += fs::metadata(&out).map(|m| m.len()).unwrap_or(0);
                count += 1;
            }
            Err(e) => eprintln!("skip {}: {e}", path.display()),
        }
    }
    println!(
        "baked {count} sheets: {:.1} MB -> {:.1} MB",
        total_in as f64 / 1_048_576.0,
        total_out as f64 / 1_048_576.0
    );
}

fn shrink(src: &Path, dst: &Path) -> Result<(), String> {
    let mut file = File::open(src).map_err(|e| e.to_string())?;
    let mut raw = Vec::new();
    file.read_to_end(&mut raw).map_err(|e| e.to_string())?;

    let mut decoder = png::Decoder::new(raw.as_slice());
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().map_err(|e| e.to_string())?;
    let info = reader.info();
    let width = info.width as usize;
    let height = info.height as usize;
    let channels = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        other => return Err(format!("unsupported color type {other:?}")),
    };
    let side = width / COLUMNS;
    if width % COLUMNS != 0 || height % side != 0 {
        return Err("unexpected sheet grid".into());
    }
    if side <= TARGET {
        fs::copy(src, dst).map_err(|e| e.to_string())?;
        return Ok(());
    }

    let mut buf = vec![0u8; reader.output_buffer_size()];
    reader.next_frame(&mut buf).map_err(|e| e.to_string())?;

    let factor = side / TARGET;
    let out_width = TARGET * COLUMNS;
    let out_height = height / factor;
    let mut out = vec![0u8; out_width * out_height * 4];

    for oy in 0..out_height {
        for ox in 0..out_width {
            let (mut r, mut g, mut b, mut a) = (0f64, 0f64, 0f64, 0f64);
            for sy in 0..factor {
                for sx in 0..factor {
                    let ix = ox * factor + sx;
                    let iy = oy * factor + sy;
                    let p = (iy * width + ix) * channels;
                    let alpha = if channels == 4 {
                        buf[p + 3] as f64 / 255.0
                    } else {
                        1.0
                    };
                    r += buf[p] as f64 * alpha;
                    g += buf[p + 1] as f64 * alpha;
                    b += buf[p + 2] as f64 * alpha;
                    a += alpha;
                }
            }
            let n = (factor * factor) as f64;
            let o = (oy * out_width + ox) * 4;
            // Store straight alpha so the PNG stays a normal RGBA image.
            if a > 0.0 {
                out[o] = (r / a).round().clamp(0.0, 255.0) as u8;
                out[o + 1] = (g / a).round().clamp(0.0, 255.0) as u8;
                out[o + 2] = (b / a).round().clamp(0.0, 255.0) as u8;
            }
            out[o + 3] = (a / n * 255.0).round().clamp(0.0, 255.0) as u8;
        }
    }

    let file = File::create(dst).map_err(|e| e.to_string())?;
    let mut encoder = png::Encoder::new(BufWriter::new(file), out_width as u32, out_height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Best);
    let mut writer = encoder.write_header().map_err(|e| e.to_string())?;
    writer.write_image_data(&out).map_err(|e| e.to_string())?;
    Ok(())
}