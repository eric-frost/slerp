//! Ordinary pictures: JPEG through the `image` crate's baseline encoder and
//! WebP through libwebp, the same library that decodes WebP here.

use super::check_pixels;
use crate::TextureError;
use crate::util::invalid;

/// JPEG's frame header stores each side in 16 bits.
const JPEG_MAX: u32 = 65535;

/// WebP's bitstream stores each side in 14 bits.
const WEBP_MAX: u32 = 16383;

pub(super) fn jpeg(width: u32, height: u32, rgba: &[u8], quality: u8) -> Result<Vec<u8>, TextureError> {
    use image::codecs::jpeg::JpegEncoder;
    check_pixels(width, height, JPEG_MAX, rgba.len())?;
    let rgb: Vec<u8> = rgba.chunks_exact(4).flat_map(|p| [p[0], p[1], p[2]]).collect();
    let mut out = Vec::new();
    JpegEncoder::new_with_quality(&mut out, quality.clamp(1, 100))
        .encode(&rgb, width, height, image::ExtendedColorType::Rgb8)
        .map_err(|e| invalid(format!("JPEG: {e}")))?;
    Ok(out)
}

pub(super) fn webp(
    width: u32,
    height: u32,
    rgba: &[u8],
    lossless: bool,
    quality: f32,
) -> Result<Vec<u8>, TextureError> {
    use libwebp_sys::{WebPEncodeLosslessRGBA, WebPEncodeRGBA, WebPFree};
    check_pixels(width, height, WEBP_MAX, rgba.len())?;
    let quality = if quality.is_nan() { 75.0 } else { quality.clamp(0.0, 100.0) };
    // Sides of at most 16383 make every value below fit a C int.
    let (w, h, stride) = (width as i32, height as i32, width as i32 * 4);
    let mut data: *mut u8 = std::ptr::null_mut();
    // SAFETY: `rgba` holds `height` rows of `stride` bytes, checked above;
    // libwebp only reads it, and on success points `data` at `len` bytes
    // it allocated, which are copied and then freed with its own `WebPFree`.
    let len = unsafe {
        if lossless {
            WebPEncodeLosslessRGBA(rgba.as_ptr(), w, h, stride, &mut data)
        } else {
            WebPEncodeRGBA(rgba.as_ptr(), w, h, stride, quality, &mut data)
        }
    };
    if data.is_null() {
        return Err(invalid("WebP: libwebp couldn't encode the picture"));
    }
    // SAFETY: as above; `data` is freed once, after the copy.
    let out = unsafe {
        let out = std::slice::from_raw_parts(data, len).to_vec();
        WebPFree(data.cast());
        out
    };
    if out.is_empty() {
        return Err(invalid("WebP: libwebp couldn't encode the picture"));
    }
    Ok(out)
}
