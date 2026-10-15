//! Radiance HDR (RGBE) writing: a shared 8-bit exponent and three 8-bit
//! mantissas per pixel, which holds about 1% precision over a range of
//! 10^-38 to 10^38.  Scanlines 8 to 32767 pixels wide are written in the
//! new-style run-length encoding every reader expects (each channel's
//! bytes run-length encoded separately); others can't be, and are flat.

use super::check_pixels;
use crate::TextureError;

/// Widths the new-style encoding can mark: its scanline header stores the
/// width in 15 bits, and readers take narrower lines as flat.
const RLE_WIDTHS: std::ops::RangeInclusive<u32> = 8..=0x7fff;

pub(super) fn encode(width: u32, height: u32, rgba: &[f32]) -> Result<Vec<u8>, TextureError> {
    check_pixels(width, height, crate::MAX_DIMENSION, rgba.len())?;
    let mut out = format!("#?RADIANCE\nFORMAT=32-bit_rle_rgbe\n\n-Y {height} +X {width}\n").into_bytes();
    let w = width as usize;
    let mut line = vec![[0u8; 4]; w];
    for row in rgba.chunks_exact(w * 4) {
        for (rgbe, px) in line.iter_mut().zip(row.chunks_exact(4)) {
            *rgbe = to_rgbe(px[0], px[1], px[2]);
        }
        if RLE_WIDTHS.contains(&width) {
            out.extend_from_slice(&[2, 2, (width >> 8) as u8, width as u8]);
            for c in 0..4 {
                let bytes: Vec<u8> = line.iter().map(|p| p[c]).collect();
                run_length(&bytes, &mut out);
            }
        } else {
            line.iter().for_each(|p| out.extend_from_slice(p));
        }
    }
    Ok(out)
}

/// One pixel as RGBE, as Greg Ward's `float2rgbe` makes it: the mantissas
/// are the channels scaled so the largest falls in 128..256.
fn to_rgbe(r: f32, g: f32, b: f32) -> [u8; 4] {
    // The largest value RGBE holds is 255 * 2^(127 - 8), just under 2^127.
    const MAX: f32 = 255.0 * (1u128 << 119) as f32;
    let clean = |v: f32| if v.is_nan() || v <= 0.0 { 0.0 } else { v.min(MAX) };
    let (r, g, b) = (clean(r), clean(g), clean(b));
    let max = r.max(g).max(b);
    if max < 1e-32 {
        return [0; 4];
    }
    // frexp: max = m * 2^e with m in [0.5, 1).
    let e = max.log2().floor() as i32 + 1;
    let mut scale = 2f32.powi(8 - e);
    // log2 can round across a power of two; keep the mantissa below 256.
    let e = if max * scale >= 256.0 {
        scale *= 0.5;
        e + 1
    } else {
        e
    };
    let m = |v: f32| (v * scale).clamp(0.0, 255.0) as u8;
    [m(r), m(g), m(b), (e + 128).clamp(0, 255) as u8]
}

/// Appends one channel of a scanline in Radiance's run-length encoding:
/// a count byte above 128 repeats the next byte `count - 128` times; one
/// of 128 or below is followed by that many literal bytes.  Runs shorter
/// than four aren't worth their two bytes and go out as literals.
fn run_length(data: &[u8], out: &mut Vec<u8>) {
    const MIN_RUN: usize = 4;
    let mut i = 0;
    while i < data.len() {
        // 1. Find the next run of at least MIN_RUN equal bytes.
        let mut run_start = i;
        let mut run_len = 0;
        while run_start < data.len() {
            run_len = 1;
            while run_start + run_len < data.len() && run_len < 127 && data[run_start + run_len] == data[run_start] {
                run_len += 1;
            }
            if run_len >= MIN_RUN {
                break;
            }
            run_start += run_len;
        }
        if run_len < MIN_RUN {
            run_start = data.len();
        }
        // 2. The bytes before it go out as literals, 128 at a time.
        while i < run_start {
            let n = (run_start - i).min(128);
            out.push(n as u8);
            out.extend_from_slice(&data[i..i + n]);
            i += n;
        }
        // 3. Then the run itself.
        if run_start < data.len() {
            out.extend_from_slice(&[128 + run_len as u8, data[run_start]]);
            i = run_start + run_len;
        }
    }
}
