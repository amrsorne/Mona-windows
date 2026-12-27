pub fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

pub fn fill_wide(dst: &mut [u16], text: &str) {
    let src = wide(text);
    let n = src.len().min(dst.len());
    dst[..n].copy_from_slice(&src[..n]);
    if n == dst.len() {
        dst[dst.len() - 1] = 0;
    }
}