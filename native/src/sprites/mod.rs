pub mod scale;
pub mod sheet;

include!(concat!(env!("OUT_DIR"), "/sheets.rs"));

use std::collections::HashMap;
use std::path::PathBuf;

use crate::motion::pose::Pose;
use crate::motion::Moment;
use sheet::Sheet;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct FrameKey {
    pub pose: &'static str,
    pub view: u8,
    pub index: u16,
    pub flipped: bool,
}

pub fn frame_key(m: &Moment) -> FrameKey {
    let clip = m.pose.clip();
    let progress = m.time.max(0.0) / clip.seconds;
    let t = if clip.looping {
        progress % 1.0
    } else {
        progress.min(1.0)
    };
    let index = ((t * clip.frames as f64) as u32).min(clip.frames - 1) as u16;
    let (view, flipped) = if m.pose.directional() {
        (
            ((m.yaw.abs() * 8.0 / std::f64::consts::PI).round() as u32).min(8) as u8,
            m.yaw < 0.0,
        )
    } else {
        (0u8, !m.pose.mirror_exempt() && m.facing_left)
    };
    FrameKey {
        pose: m.pose.name(),
        view,
        index,
        flipped,
    }
}

/// Lazily decoded sheets at the current display size, with a byte budget so a
/// long session never holds every pose in memory.
pub fn embedded(name: &str) -> Option<&'static [u8]> {
    SHEETS
        .binary_search_by(|(key, _)| (*key).cmp(name))
        .ok()
        .map(|i| SHEETS[i].1)
}

pub struct SpriteBank {
    directory: Option<PathBuf>,
    size: usize,
    sheets: HashMap<(&'static str, u8), Sheet>,
    order: Vec<(&'static str, u8)>,
    bytes: usize,
    budget: usize,
    mirrored: Vec<u8>,
}

impl SpriteBank {
    pub fn new(directory: Option<PathBuf>, size: usize) -> Self {
        Self {
            directory,
            size,
            sheets: HashMap::new(),
            order: Vec::new(),
            bytes: 0,
            budget: 6 * 1024 * 1024,
            mirrored: Vec::new(),
        }
    }

    pub fn resize(&mut self, size: usize) {
        if size == self.size {
            return;
        }
        self.size = size;
        self.sheets.clear();
        self.order.clear();
        self.bytes = 0;
    }

    fn ensure(&mut self, pose: &'static str, view: u8) -> bool {
        let key = (pose, view);
        if self.sheets.contains_key(&key) {
            if let Some(pos) = self.order.iter().position(|k| *k == key) {
                let k = self.order.remove(pos);
                self.order.push(k);
            }
            return true;
        }
        let name = format!("{pose}-{view}");
        let loaded = match embedded(&name) {
            Some(bytes) => Sheet::from_bytes(bytes, self.size),
            None => self
                .directory
                .as_ref()
                .and_then(|dir| Sheet::load(&dir.join(format!("{name}.png")), self.size)),
        };
        let Some(sheet) = loaded else {
            return false;
        };
        self.bytes += sheet.bytes();
        self.sheets.insert(key, sheet);
        self.order.push(key);
        while self.bytes > self.budget && self.order.len() > 2 {
            let victim = self.order.remove(0);
            if let Some(old) = self.sheets.remove(&victim) {
                self.bytes -= old.bytes();
            }
        }
        true
    }

    /// Premultiplied BGRA pixels for this frame, mirrored in place when needed.
    pub fn frame(&mut self, key: FrameKey) -> Option<&[u8]> {
        let lookup = if self.ensure(key.pose, key.view) {
            (key.pose, key.view)
        } else if self.ensure(Pose::Idle.name(), 0) {
            (Pose::Idle.name(), 0)
        } else {
            return None;
        };

        if !key.flipped {
            let sheet = self.sheets.get(&lookup)?;
            let index = (key.index as usize).min(sheet.frames.len().saturating_sub(1));
            return sheet.frames.get(index).map(|f| f.as_slice());
        }

        let size = self.size;
        let mut buf = std::mem::take(&mut self.mirrored);
        let ok = match self.sheets.get(&lookup) {
            Some(sheet) => {
                let index = (key.index as usize).min(sheet.frames.len().saturating_sub(1));
                match sheet.frames.get(index) {
                    Some(frame) => {
                        if buf.len() != frame.len() {
                            buf = vec![0u8; frame.len()];
                        }
                        for y in 0..size {
                            let row = y * size * 4;
                            for x in 0..size {
                                let src = row + x * 4;
                                let dst = row + (size - 1 - x) * 4;
                                buf[dst..dst + 4].copy_from_slice(&frame[src..src + 4]);
                            }
                        }
                        true
                    }
                    None => false,
                }
            }
            None => false,
        };
        self.mirrored = buf;
        if ok {
            Some(&self.mirrored)
        } else {
            None
        }
    }

    pub fn memory(&self) -> usize {
        self.bytes
    }
}