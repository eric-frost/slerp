//! KTX2 and DDS through the Basis Universal C++ encoder, called through
//! `basisu_c_sys`'s raw C API (`bu_*`) rather than its `extra` wrapper,
//! which panics on misuse and computes buffer sizes in 32 bits that
//! overflow for large floating-point pictures.
//!
//! KTX2 files are the encoder's own output.  DDS files are UASTC (or UASTC
//! HDR 4x4) from the same encoder, transcoded block by block to BC7 (or
//! BC6H) by its transcoder, which is what those codecs were designed for:
//! the result is close to what a dedicated BC7 encoder makes, and the mip
//! chain, arrays and cube maps come from one code path.
//!
//! The encoder is safe to run from several threads at once: its global
//! tables are filled once (`crate::basis::init_c_library`) and only read
//! afterwards, and each compression has its own parameters and
//! thread pool.  The C++ asserts on some bad inputs, and asserts aren't
//! compiled out, so everything is checked here before it is handed over.

use super::dds::{DXGI_BC6H_UF16, DXGI_BC7_UNORM, DXGI_BC7_UNORM_SRGB, Shape};
use super::{Ktx2Codec, Ktx2Options};
use crate::util::{check_bytes, invalid, too_large, unsupported};
use crate::{ColorSpace, Pixels, Texture, TextureError, TextureKind};
use basisu_c_sys::common as c;
use basisu_c_sys::encoder as bu;
use basisu_c_sys::transcoder as bt;
use std::borrow::Cow;

/// The longest side Basis Universal encodes.
const MAX_SIDE: u32 = 16384;

/// The largest value the UASTC HDR 4x4 encoder takes as it is.  Its ASTC
/// HDR blocks stop short of half float's 65504; above this it scales the
/// whole picture down and records the factor in a KTX2 key that readers,
/// including this crate's, ignore.
const MAX_HALF: f32 = 65216.0;

/// ETC1S's unified quality, 1 to 100.  ETC1S is the small choice, so this
/// sits near the encoder's own default rather than at its best.
const ETC1S_QUALITY: i32 = 75;

/// UASTC LDR's unified quality: 100 turns off rate-distortion optimisation,
/// which trades quality for smaller zstd output, so the blocks stay as close
/// to the picture as UASTC gets.
const UASTC_QUALITY: i32 = 100;

/// Names the zstd functions Basis Universal's encoder and transcoder call,
/// so the program has one zstd.  With its encoder, `basisu_c_sys` builds
/// all of zstd into one object, and two of these functions (the
/// compressing ones) are called by Basis Universal alone; a linker that
/// meets that call after it has passed libzstd (the `zstd-sys` build every
/// other zstd user here shares) takes Basis Universal's object whole, and
/// every zstd function is then defined twice, which fails release builds.
/// Named from here, all five are taken from libzstd before any Basis
/// Universal object is read; both copies are zstd 1.5.7.
fn keep_one_zstd() {
    use zstd::zstd_safe::zstd_sys as z;
    std::hint::black_box([
        z::ZSTD_compress as *const (),
        z::ZSTD_compressBound as *const (),
        z::ZSTD_decompress as *const (),
        z::ZSTD_getFrameContentSize as *const (),
        z::ZSTD_isError as *const (),
    ]);
}

/*┌─────────────────╮
| KTX2 and DDS    |
└─────────────────╯*/
//region KTX2 and DDS

pub(super) fn ktx2(tex: &Texture, opts: &Ktx2Options) -> Result<Vec<u8>, TextureError> {
    let src = Source::of(tex, "KTX2")?;
    let hdr = matches!(src.pixels, Surfaces::Hdr(_));
    let srgb = !hdr && opts.srgb.unwrap_or(tex.color_space != ColorSpace::Linear);
    let (format, quality, extra) = match (hdr, opts.codec) {
        (true, _) => (c::BTF_UASTC_HDR_4X4, -1, 0),
        (false, Ktx2Codec::Uastc) => (c::BTF_UASTC_LDR_4X4, UASTC_QUALITY, c::BU_COMP_FLAGS_KTX2_UASTC_ZSTD),
        (false, Ktx2Codec::Etc1s) => (c::BTF_ETC1S, ETC1S_QUALITY, 0),
    };
    encode(&src, format, quality, src.flags(srgb, opts.mips) | extra)
}

pub(super) fn dds(tex: &Texture, mips: bool, srgb: Option<bool>) -> Result<Vec<u8>, TextureError> {
    // 1. Encode UASTC, without supercompression, which would only be undone.
    let src = Source::of(tex, "DDS")?;
    let hdr = matches!(src.pixels, Surfaces::Hdr(_));
    let srgb = !hdr && srgb.unwrap_or(tex.color_space != ColorSpace::Linear);
    let (format, quality, target, dxgi) = match (hdr, srgb) {
        (true, _) => (c::BTF_UASTC_HDR_4X4, -1, c::TF_BC6H, DXGI_BC6H_UF16),
        (false, true) => (c::BTF_UASTC_LDR_4X4, UASTC_QUALITY, c::TF_BC7_RGBA, DXGI_BC7_UNORM_SRGB),
        (false, false) => (c::BTF_UASTC_LDR_4X4, UASTC_QUALITY, c::TF_BC7_RGBA, DXGI_BC7_UNORM),
    };
    let ktx = encode(&src, format, quality, src.flags(srgb, mips))?;

    // 2. Transcode every surface, in DDS order: layer by layer (faces count
    //    as layers), each with its whole mip chain.
    let file = Ktx2File::open(&ktx)?;
    // SAFETY: a plain query on an open handle.
    let levels = unsafe { bt::bt_ktx2_get_levels(file.0) };
    if levels == 0 || levels > 32 {
        return Err(invalid("Basis Universal wrote a texture without levels"));
    }
    let mut data = Vec::new();
    for layer in 0..src.layers {
        for face in 0..src.faces {
            for level in 0..levels {
                data.extend_from_slice(&file.transcode(level, layer, face, target)?);
            }
        }
    }
    let shape =
        Shape { width: src.width, height: src.height, mips: levels, layers: src.layers, cube: src.faces == 6, dxgi };
    Ok(super::dds::write(&shape, &data))
}

//endregion

/*┌─────────────────╮
| Source pixels   |
└─────────────────╯*/
//region Source pixels

/// Every surface of the largest level, as the encoder takes them.
enum Surfaces<'a> {
    Ldr(Vec<Cow<'a, [u8]>>),
    Hdr(Vec<Vec<f32>>),
}

/// The part of a texture that is encoded: its largest level, checked.
struct Source<'a> {
    width: u32,
    height: u32,
    layers: u32,
    /// 6 for cube maps, otherwise 1.
    faces: u32,
    /// Layer by layer, each layer's faces in turn.
    pixels: Surfaces<'a>,
}

impl<'a> Source<'a> {
    /// The largest level of `tex`, with GPU blocks decoded and floating-point
    /// values brought into the range UASTC HDR holds; `container` names the
    /// file for messages.
    fn of(tex: &'a Texture, container: &str) -> Result<Self, TextureError> {
        // 1. The shape: 2D textures, arrays and cube maps only.
        let level = tex.levels.first().ok_or_else(|| invalid("the texture has no levels"))?;
        if tex.kind == TextureKind::D3 || level.depth > 1 {
            return Err(unsupported(format!(
                "a 3D texture can't be saved as {container}: Slerp writes only 2D textures, arrays and cube maps"
            )));
        }
        let (width, height) = (level.width, level.height);
        if width == 0 || height == 0 {
            return Err(invalid(format!("an empty texture ({width}x{height}) can't be saved")));
        }
        if width > MAX_SIDE || height > MAX_SIDE {
            return Err(too_large(format!(
                "{width}x{height}: {container} files are written up to {MAX_SIDE} pixels a side"
            )));
        }
        let faces = match (tex.kind, tex.faces) {
            (TextureKind::Cube, 6) if width == height => 6,
            (TextureKind::Cube, 6) => {
                return Err(invalid(format!("a cube map's faces must be square, not {width}x{height}")));
            }
            (TextureKind::D2, 1) => 1,
            (kind, faces) => return Err(invalid(format!("a {kind:?} texture with {faces} faces"))),
        };
        let count = level.surfaces.len();
        if count == 0 || !count.is_multiple_of(faces as usize) {
            return Err(invalid(format!("{count} surfaces don't make whole layers of {faces} faces")));
        }
        let layers = u32::try_from(count / faces as usize).map_err(|_| too_large("too many layers"))?;
        let texels = width as u64 * height as u64;
        let hdr = level.surfaces.iter().any(Pixels::is_hdr);
        check_bytes(texels * count as u64 * if hdr { 16 } else { 4 })?;

        // 2. The pixels, each surface checked against the level's size.
        let texels = texels as usize;
        let short = |n: usize| invalid(format!("a {width}x{height} surface holds {n} values, not {}", texels * 4));
        let pixels = if hdr {
            let surfaces = level.surfaces.iter().map(|s| match s {
                Pixels::Rgba32F(v) if v.len() == texels * 4 => Ok(v.iter().map(|&x| to_half_range(x)).collect()),
                Pixels::Rgba32F(v) => Err(short(v.len())),
                _ => Err(invalid("the texture mixes 8-bit and floating-point surfaces")),
            });
            Surfaces::Hdr(surfaces.collect::<Result<_, _>>()?)
        } else {
            let srgb = tex.color_space == ColorSpace::Srgb;
            let surfaces = level.surfaces.iter().map(|s| {
                let v = match s {
                    Pixels::Rgba8(v) => Cow::Borrowed(v.as_slice()),
                    Pixels::Blocks(format, data) => {
                        match crate::blocks::decode_gpu_blocks(*format, width, height, data, srgb)? {
                            Pixels::Rgba8(v) => Cow::Owned(v),
                            _ => return Err(invalid("GPU blocks didn't decode to 8-bit pixels")),
                        }
                    }
                    Pixels::Rgba32F(_) => return Err(invalid("the texture mixes 8-bit and floating-point surfaces")),
                };
                if v.len() == texels * 4 { Ok(v) } else { Err(short(v.len())) }
            });
            Surfaces::Ldr(surfaces.collect::<Result<_, _>>()?)
        };
        Ok(Source { width, height, layers, faces, pixels })
    }

    /// The encoder flags for this shape: KTX2 output, every core, sRGB
    /// (which also makes mips average in linear light and errors weigh as
    /// eyes see them), mips, and arrays or cube maps.
    fn flags(&self, srgb: bool, mips: bool) -> u64 {
        let mut flags = c::BU_COMP_FLAGS_KTX2_OUTPUT | c::BU_COMP_FLAGS_THREADED;
        if srgb {
            flags |= c::BU_COMP_FLAGS_SRGB;
        }
        if mips && self.width.max(self.height) > 1 {
            flags |= c::BU_COMP_FLAGS_GEN_MIPS_CLAMP;
        }
        flags
            | if self.faces == 6 {
                c::BU_COMP_FLAGS_TEXTURE_TYPE_CUBEMAP_ARRAY
            } else if self.layers > 1 {
                c::BU_COMP_FLAGS_TEXTURE_TYPE_2D_ARRAY
            } else {
                c::BU_COMP_FLAGS_TEXTURE_TYPE_2D
            }
    }
}

/// A floating-point value as UASTC HDR 4x4 can hold it: from 0 to
/// [`MAX_HALF`], with not-a-number as 0 and infinity as the largest.
fn to_half_range(v: f32) -> f32 {
    if v.is_nan() { 0.0 } else { v.clamp(0.0, MAX_HALF) }
}

//endregion

/*┌─────────────────╮
| Encoder         |
└─────────────────╯*/
//region Encoder

/// Compresses the source to a KTX2 file in Basis Universal `format` (a
/// `BTF_*` constant), at a unified `quality` (1 to 100, or -1 for the
/// codec's own default) and the default effort.
fn encode(src: &Source, format: u32, quality: i32, flags: u64) -> Result<Vec<u8>, TextureError> {
    init();
    let params = Params::new()?;
    let (w, h) = (src.width, src.height);
    let ok = match &src.pixels {
        // SAFETY: each surface holds `h` rows of `w` texels, checked in
        // `Source::of`, which is the size and pitch passed; the encoder
        // copies them before the call returns.  Pitches are at most 16384
        // texels of 16 bytes, well within `u32`.
        Surfaces::Ldr(surfaces) => surfaces.iter().enumerate().all(|(i, s)| unsafe {
            bu::bu_comp_params_set_image_rgba32(params.0, i as u32, s.as_ptr() as u64, w, h, w * 4).is_ok()
        }),
        Surfaces::Hdr(surfaces) => surfaces.iter().enumerate().all(|(i, s)| unsafe {
            bu::bu_comp_params_set_image_float_rgba(params.0, i as u32, s.as_ptr() as u64, w, h, w * 16).is_ok()
        }),
    };
    if !ok {
        return Err(invalid("Basis Universal refused the texture's pixels"));
    }
    keep_one_zstd();
    // SAFETY: the parameters hold at least one image of one kind, which is
    // all the call asks of its inputs.
    let ok = unsafe { bu::bu_compress_texture(params.0, format, quality, c::BU_EFFORT_DEFAULT, flags, 0.0) };
    if ok.is_err() {
        return Err(invalid("Basis Universal couldn't encode the texture"));
    }
    // SAFETY: after a successful compression the parameters own `len` bytes
    // of output at `ptr`, which are copied before `params` is dropped.
    unsafe {
        let len = bu::bu_comp_params_get_comp_data_size(params.0);
        let ptr = bu::bu_comp_params_get_comp_data_ofs(params.0);
        if ptr == 0 || len == 0 {
            return Err(invalid("Basis Universal wrote nothing"));
        }
        Ok(std::slice::from_raw_parts(ptr as *const u8, len as usize).to_vec())
    }
}

/// Fills the encoder's and transcoder's global tables, once, shared with
/// the XUBC7 reader.
fn init() {
    crate::basis::init_c_library();
}

/// One compression's parameters, images and output, freed when dropped.
struct Params(u64);

impl Params {
    fn new() -> Result<Self, TextureError> {
        // SAFETY: allocates an empty parameter block.
        let handle = unsafe { bu::bu_new_comp_params() };
        if handle == 0 { Err(too_large("Basis Universal: out of memory")) } else { Ok(Params(handle)) }
    }
}

impl Drop for Params {
    fn drop(&mut self) {
        // SAFETY: the handle came from `bu_new_comp_params` and is freed once.
        let _ = unsafe { bu::bu_delete_comp_params(self.0) };
    }
}

/// A KTX2 file this module just wrote, open in the transcoder.  It borrows
/// the bytes, which the transcoder reads in place.
struct Ktx2File<'a>(u64, std::marker::PhantomData<&'a [u8]>);

impl<'a> Ktx2File<'a> {
    fn open(bytes: &'a [u8]) -> Result<Self, TextureError> {
        let len = u32::try_from(bytes.len()).map_err(|_| too_large("a KTX2 file over 4 GiB"))?;
        // SAFETY: the transcoder reads `len` bytes from the pointer while the
        // handle is open, and the handle can't outlive `bytes`.
        let file = Ktx2File(unsafe { bt::bt_ktx2_open(bytes.as_ptr() as u64, len) }, std::marker::PhantomData);
        if file.0 == 0 || unsafe { bt::bt_ktx2_start_transcoding(file.0) }.is_err() {
            return Err(invalid("Basis Universal couldn't read back its own KTX2 file"));
        }
        Ok(file)
    }

    /// One surface as blocks of `target` (a `TF_*` block format of 16-byte
    /// 4x4 blocks), in rows from the top.
    fn transcode(&self, level: u32, layer: u32, face: u32, target: u32) -> Result<Vec<u8>, TextureError> {
        // SAFETY: plain queries on an open handle; out-of-range indices give 0.
        let (w, h) = unsafe {
            (
                bt::bt_ktx2_get_level_orig_width(self.0, level, layer, face),
                bt::bt_ktx2_get_level_orig_height(self.0, level, layer, face),
            )
        };
        if w == 0 || h == 0 || w > MAX_SIDE || h > MAX_SIDE {
            return Err(invalid(format!("Basis Universal: level {level} is {w}x{h}")));
        }
        let blocks = w.div_ceil(4) * h.div_ceil(4);
        let mut out = vec![0u8; blocks as usize * 16];
        // SAFETY: `out` holds exactly `blocks` 16-byte blocks, the size
        // passed, and the call writes no more.
        let ok = unsafe {
            bt::bt_ktx2_transcode_image_level(
                self.0,
                level,
                layer,
                face,
                out.as_mut_ptr() as u64,
                blocks,
                target,
                c::DECODE_FLAGS_HIGH_QUALITY,
                0,
                0,
                -1,
                -1,
                0,
            )
        };
        if ok.is_err() {
            return Err(invalid(format!("Basis Universal couldn't transcode level {level}")));
        }
        Ok(out)
    }
}

impl Drop for Ktx2File<'_> {
    fn drop(&mut self) {
        if self.0 != 0 {
            // SAFETY: the handle came from `bt_ktx2_open` and is closed once.
            unsafe { bt::bt_ktx2_close(self.0) }
        }
    }
}

//endregion
