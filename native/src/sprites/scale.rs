/// Area-weighted downscale maps. One entry per source index, listing the
/// destination indices it feeds and how much of them it covers.
pub type AxisMap = Vec<Vec<(usize, f32)>>;

pub fn axis_map(src: usize, dst: usize) -> AxisMap {
    let scale = dst as f64 / src as f64;
    let mut map: AxisMap = vec![Vec::new(); src];
    for (i, slot) in map.iter_mut().enumerate() {
        let a = i as f64 * scale;
        let b = (i + 1) as f64 * scale;
        let first = a.floor() as usize;
        let last = ((b.ceil() as usize).max(first + 1)).min(dst);
        for o in first..last {
            let overlap = b.min(o as f64 + 1.0) - a.max(o as f64);
            if overlap > 0.0 {
                slot.push((o, overlap as f32));
            }
        }
    }
    map
}

/// Horizontal reduction of one RGBA source row into premultiplied float RGBA,
/// for every frame column in the band.
pub fn reduce_row(
    row: &[u8],
    channels: usize,
    columns: usize,
    src_side: usize,
    dst: usize,
    xmap: &AxisMap,
    out: &mut [f32],
) {
    out.fill(0.0);
    for column in 0..columns {
        let base_in = column * src_side * channels;
        let base_out = column * dst * 4;
        for x in 0..src_side {
            let p = base_in + x * channels;
            if p + channels > row.len() {
                break;
            }
            let a = if channels == 4 {
                row[p + 3] as f32 / 255.0
            } else {
                1.0
            };
            if a == 0.0 {
                continue;
            }
            let r = row[p] as f32 * a;
            let g = row[p + 1] as f32 * a;
            let b = row[p + 2] as f32 * a;
            for &(ox, w) in &xmap[x] {
                let o = base_out + ox * 4;
                out[o] += r * w;
                out[o + 1] += g * w;
                out[o + 2] += b * w;
                out[o + 3] += a * 255.0 * w;
            }
        }
    }
}

/// Convert one accumulated frame to premultiplied BGRA bytes for GDI.
pub fn to_bgra(acc: &[f32], dst: usize) -> Vec<u8> {
    let mut out = vec![0u8; dst * dst * 4];
    for i in 0..dst * dst {
        let s = i * 4;
        out[s] = acc[s + 2].round().clamp(0.0, 255.0) as u8;
        out[s + 1] = acc[s + 1].round().clamp(0.0, 255.0) as u8;
        out[s + 2] = acc[s].round().clamp(0.0, 255.0) as u8;
        out[s + 3] = acc[s + 3].round().clamp(0.0, 255.0) as u8;
    }
    out
}