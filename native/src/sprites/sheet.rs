use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;

use super::scale::{axis_map, reduce_row, to_bgra};

pub const COLUMNS: usize = 4;

/// One sprite sheet decoded straight into display-sized premultiplied BGRA
/// frames. Rows stream through the decoder so a tall sheet never needs a
/// full-resolution buffer in memory.
pub struct Sheet {
    pub side: usize,
    pub frames: Vec<Vec<u8>>,
}

impl Sheet {
    pub fn load(path: &Path, dst: usize) -> Option<Sheet> {
        let file = File::open(path).ok()?;
        Sheet::decode(BufReader::new(file), dst)
    }

    pub fn from_bytes(bytes: &[u8], dst: usize) -> Option<Sheet> {
        Sheet::decode(bytes, dst)
    }

    fn decode<R: Read>(source: R, dst: usize) -> Option<Sheet> {
        let mut decoder = png::Decoder::new(source);
        decoder.set_transformations(png::Transformations::EXPAND);
        let mut reader = decoder.read_info().ok()?;
        let info = reader.info();
        let width = info.width as usize;
        let height = info.height as usize;
        let channels = match info.color_type {
            png::ColorType::Rgba => 4,
            png::ColorType::Rgb => 3,
            _ => return None,
        };
        if info.bit_depth != png::BitDepth::Eight || width % COLUMNS != 0 {
            return None;
        }
        let src_side = width / COLUMNS;
        if src_side == 0 || height % src_side != 0 {
            return None;
        }
        let bands = height / src_side;

        let xmap = axis_map(src_side, dst);
        let ymap = axis_map(src_side, dst);
        let mut frames: Vec<Vec<u8>> = Vec::with_capacity(bands * COLUMNS);
        let mut acc = vec![0f32; COLUMNS * dst * dst * 4];
        let mut line = vec![0f32; COLUMNS * dst * 4];

        for _ in 0..bands {
            acc.fill(0.0);
            for ry in 0..src_side {
                let Ok(Some(row)) = reader.next_row() else {
                    return None;
                };
                reduce_row(row.data(), channels, COLUMNS, src_side, dst, &xmap, &mut line);
                for &(oy, wy) in &ymap[ry] {
                    for column in 0..COLUMNS {
                        let src = column * dst * 4;
                        let dstoff = column * dst * dst * 4 + oy * dst * 4;
                        for i in 0..dst * 4 {
                            acc[dstoff + i] += line[src + i] * wy;
                        }
                    }
                }
            }
            for column in 0..COLUMNS {
                let start = column * dst * dst * 4;
                frames.push(to_bgra(&acc[start..start + dst * dst * 4], dst));
            }
        }

        Some(Sheet { side: dst, frames })
    }

    pub fn bytes(&self) -> usize {
        self.frames.len() * self.side * self.side * 4
    }
}