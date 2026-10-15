//! Encoders: a decoded [`Texture`] or plain pixels written back out as a
//! file, for converting pictures and the textures inside other files.
//!
//! GPU texture containers keep everything a texture has: KTX2 (Basis
//! Universal, which any GPU can transcode) and DDS (BC7, or BC6H for high
//! dynamic range) store every array layer and cube face, with a mip chain
//! generated from the largest level.  Both go through the Basis Universal
//! C++ encoder ([`basis`]).  Ordinary pictures take one surface of plain
//! pixels: JPEG (the `image` crate's encoder), WebP (libwebp, which also
//! decodes WebP here) and Radiance HDR (written here).
//!
//! Inputs come from any file a user opens, so every encoder checks sizes
//! and buffer lengths first and returns an error rather than panicking, and
//! nothing malformed reaches the C and C++ libraries.

mod basis;
mod dds;
mod hdr;
mod images;
#[cfg(test)]
mod tests;

use crate::util::{MAX_DIMENSION, invalid, too_large};
use crate::{Texture, TextureError};

/// Which Basis Universal codec an 8-bit KTX2 file holds.  Floating-point
/// textures are always UASTC HDR 4x4, whatever this says.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Ktx2Codec {
    /// UASTC LDR 4x4, supercompressed with zstd: close to the original,
    /// about a byte per texel on disk, and transcodes to BC7 or ASTC.
    #[default]
    Uastc,
    /// ETC1S: about a quarter of UASTC's size, with visible blocks and
    /// banding up close; transcodes fastest, to BC1 or BC3.
    Etc1s,
}

#[derive(Clone, Copy, Debug)]
pub struct Ktx2Options {
    pub codec: Ktx2Codec,
    /// Generate a full mip chain from the largest level.
    pub mips: bool,
    /// Mark the data sRGB; `None` follows `Texture::color_space`, where a
    /// picture that doesn't say (PNG, JPEG) counts as sRGB colour.
    pub srgb: Option<bool>,
}

impl Default for Ktx2Options {
    fn default() -> Self {
        Ktx2Options { codec: Ktx2Codec::Uastc, mips: true, srgb: None }
    }
}

/// A KTX2 file in Basis Universal of the whole texture: every array layer
/// and cube face of its largest level (GPU blocks decoded first), mips
/// generated when asked.  UASTC LDR is zstd-supercompressed.  Floating-point
/// textures become UASTC HDR 4x4, which has no alpha and keeps values from
/// 0 to 65216: negative values and not-a-number become 0, larger ones and
/// infinity 65216.
pub fn ktx2(tex: &Texture, opts: &Ktx2Options) -> Result<Vec<u8>, TextureError> {
    basis::ktx2(tex, opts)
}

/// A DDS file with a DX10 header: BC7 for 8-bit textures, UNORM_SRGB when
/// `srgb` says so (`None` follows the colour space, sRGB where the texture
/// doesn't say), BC6H_UF16 for floating point (clamped as [`ktx2`] does),
/// every layer and cube face, with a full mip chain when `mips`.
pub fn dds(tex: &Texture, mips: bool, srgb: Option<bool>) -> Result<Vec<u8>, TextureError> {
    basis::dds(tex, mips, srgb)
}

/// Baseline JPEG of tightly packed RGBA8 (alpha dropped), quality 1-100.
pub fn jpeg(width: u32, height: u32, rgba: &[u8], quality: u8) -> Result<Vec<u8>, TextureError> {
    images::jpeg(width, height, rgba, quality)
}

/// WebP of tightly packed RGBA8: lossless, or lossy at `quality` 0-100.
pub fn webp(width: u32, height: u32, rgba: &[u8], lossless: bool, quality: f32) -> Result<Vec<u8>, TextureError> {
    images::webp(width, height, rgba, lossless, quality)
}

/// Radiance RGBE (.hdr), run-length encoded, of linear RGBA32F (alpha
/// dropped).  Negative and not-a-number values become 0, infinities the
/// largest value RGBE holds.
pub fn hdr(width: u32, height: u32, rgba: &[f32]) -> Result<Vec<u8>, TextureError> {
    hdr::encode(width, height, rgba)
}

/// Checks a picture's size against the most `max` texels a side and its
/// buffer's length against four values per texel, before any encoder
/// reads it.
fn check_pixels(width: u32, height: u32, max: u32, len: usize) -> Result<(), TextureError> {
    if width == 0 || height == 0 {
        return Err(invalid(format!("an empty picture ({width}x{height}) can't be saved")));
    }
    if width > max.min(MAX_DIMENSION) || height > max.min(MAX_DIMENSION) {
        return Err(too_large(format!("{width}x{height} is larger than {max} pixels a side")));
    }
    let want = width as u64 * height as u64 * 4;
    if len as u64 != want {
        return Err(invalid(format!("{width}x{height} needs {want} values, not {len}")));
    }
    Ok(())
}
