//! Every encoder's output read back through this crate's own decoders.

use super::*;
use crate::{ColorSpace, DecodeOptions, GpuBlocks, Level, Pixels, Texture, TextureKind};

/// A picture with smooth gradients, hard edges and a varying alpha, offset
/// by `seed` so that layers and faces differ.
fn pattern(w: u32, h: u32, seed: u32) -> Vec<u8> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let checker = if (x / 8 + y / 8 + seed).is_multiple_of(2) { 40 } else { 200 };
            out.extend_from_slice(&[
                (x * 255 / w.max(2)) as u8,
                (y * 255 / h.max(2)) as u8,
                checker,
                (255 - (x + y + seed * 16) % 64) as u8,
            ]);
        }
    }
    out
}

fn hdr_pattern(w: u32, h: u32) -> Vec<f32> {
    let mut out = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            let sun = if (x as i32 - 20).pow(2) + (y as i32 - 20).pow(2) < 25 { 500.0 } else { 0.0 };
            out.extend_from_slice(&[0.05 + x as f32 / 16.0 + sun, 0.1 + y as f32 / 32.0, 0.5 + sun * 0.5, 1.0]);
        }
    }
    out
}

/// Mean absolute difference of 8-bit values, as a fraction of 255,
/// counting only the channels `take` keeps of each texel.
fn mae(a: &[u8], b: &[u8], take: usize) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut sum = 0u64;
    let mut n = 0u64;
    for (p, q) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        for c in 0..take {
            sum += p[c].abs_diff(q[c]) as u64;
            n += 1;
        }
    }
    sum as f64 / n as f64 / 255.0
}

/// Mean error of the colour channels of floating-point texels, relative to
/// each texel's brightest channel, since RGBE and the HDR block codecs share
/// one exponent per texel or block.
fn relative(a: &[f32], b: &[f32]) -> f64 {
    assert_eq!(a.len(), b.len());
    let mut sum = 0.0;
    let mut n = 0.0;
    for (p, q) in a.chunks_exact(4).zip(b.chunks_exact(4)) {
        let max = p[0].max(p[1]).max(p[2]).max(0.01);
        for c in 0..3 {
            sum += ((p[c] - q[c]).abs() / max) as f64;
            n += 1.0;
        }
    }
    sum / n
}

fn rgba8(p: &Pixels) -> &[u8] {
    match p {
        Pixels::Rgba8(v) => v,
        other => panic!("expected 8-bit pixels, got {other:?}"),
    }
}

fn rgba32f(p: &Pixels) -> &[f32] {
    match p {
        Pixels::Rgba32F(v) => v,
        other => panic!("expected float pixels, got {other:?}"),
    }
}

fn texture(kind: TextureKind, w: u32, h: u32, layers: u32, faces: u32, color_space: ColorSpace) -> Texture {
    let surfaces = (0..layers * faces).map(|i| Pixels::Rgba8(pattern(w, h, i))).collect();
    let mut tex = Texture::from_rgba8(w, h, pattern(w, h, 0), color_space);
    tex.kind = kind;
    tex.layers = layers;
    tex.faces = faces;
    tex.levels = vec![Level { width: w, height: h, depth: 1, surfaces }];
    tex
}

fn decode(bytes: &[u8]) -> Texture {
    crate::decode(bytes, &DecodeOptions::full()).expect("the written file decodes")
}

/// Checks the decoded texture's shape and that every surface of its largest
/// level is within `tolerance` of the source's.
fn assert_close(src: &Texture, out: &Texture, mips: usize, tolerance: f64, alpha: bool) {
    assert_eq!((out.width(), out.height()), (src.width(), src.height()));
    assert_eq!((out.kind, out.layers, out.faces), (src.kind, src.layers, src.faces));
    assert_eq!(out.levels.len(), mips);
    for (i, level) in out.levels.iter().enumerate() {
        assert_eq!(level.width, crate::util::mip_dim(src.width(), i as u32));
        assert_eq!(level.surfaces.len(), src.levels[0].surfaces.len());
    }
    for (a, b) in src.levels[0].surfaces.iter().zip(&out.levels[0].surfaces) {
        let e = mae(rgba8(a), rgba8(b), if alpha { 4 } else { 3 });
        assert!(e < tolerance, "mean error {e:.4} over {tolerance}");
    }
}

/*┌─────────────────╮
| KTX2            |
└─────────────────╯*/
//region KTX2

#[test]
fn encode_ktx2_uastc_round_trip() {
    let src = texture(TextureKind::D2, 64, 64, 1, 1, ColorSpace::Srgb);
    let out = decode(&ktx2(&src, &Ktx2Options::default()).unwrap());
    assert_eq!(out.source.container, "KTX2");
    assert!(out.source.format.starts_with("UASTC LDR"), "{}", out.source.format);
    assert_eq!(out.source.supercompression.as_deref(), Some("zstd"));
    assert_eq!(out.color_space, ColorSpace::Srgb);
    assert_close(&src, &out, 7, 0.02, true);
}

#[test]
fn encode_ktx2_etc1s_round_trip() {
    let src = texture(TextureKind::D2, 64, 64, 1, 1, ColorSpace::Srgb);
    let opts = Ktx2Options { codec: Ktx2Codec::Etc1s, mips: false, srgb: None };
    let out = decode(&ktx2(&src, &opts).unwrap());
    assert!(out.source.format.starts_with("ETC1S"), "{}", out.source.format);
    assert_close(&src, &out, 1, 0.05, true);
}

#[test]
fn encode_ktx2_sizes_not_in_whole_blocks() {
    let src = texture(TextureKind::D2, 37, 19, 1, 1, ColorSpace::Linear);
    let out = decode(&ktx2(&src, &Ktx2Options::default()).unwrap());
    assert_close(&src, &out, 6, 0.02, true);
}

#[test]
fn encode_ktx2_cube_map_and_array() {
    let cube = texture(TextureKind::Cube, 32, 32, 1, 6, ColorSpace::Srgb);
    assert_close(&cube, &decode(&ktx2(&cube, &Ktx2Options::default()).unwrap()), 6, 0.02, true);
    let cubes = texture(TextureKind::Cube, 16, 16, 2, 6, ColorSpace::Srgb);
    assert_close(&cubes, &decode(&ktx2(&cubes, &Ktx2Options::default()).unwrap()), 5, 0.02, true);
    let array = texture(TextureKind::D2, 32, 16, 3, 1, ColorSpace::Srgb);
    let opts = Ktx2Options { codec: Ktx2Codec::Etc1s, ..Default::default() };
    assert_close(&array, &decode(&ktx2(&array, &opts).unwrap()), 6, 0.05, true);
}

#[test]
fn encode_ktx2_srgb_flag() {
    let linear = texture(TextureKind::D2, 16, 16, 1, 1, ColorSpace::Linear);
    let unsaid = texture(TextureKind::D2, 16, 16, 1, 1, ColorSpace::Unspecified);
    let space =
        |tex: &Texture, srgb| decode(&ktx2(tex, &Ktx2Options { srgb, ..Default::default() }).unwrap()).color_space;
    assert_eq!(space(&linear, None), ColorSpace::Linear);
    assert_eq!(space(&linear, Some(true)), ColorSpace::Srgb);
    assert_eq!(space(&unsaid, None), ColorSpace::Srgb);
    assert_eq!(space(&unsaid, Some(false)), ColorSpace::Linear);
}

#[test]
fn encode_ktx2_hdr_round_trip() {
    let pixels = hdr_pattern(64, 32);
    let src = Texture::from_rgba32f(64, 32, pixels.clone());
    let out = decode(&ktx2(&src, &Ktx2Options::default()).unwrap());
    assert!(out.is_hdr());
    assert_eq!(out.levels.len(), 7);
    let e = relative(&pixels, rgba32f(out.base()));
    assert!(e < 0.05, "mean relative error {e:.4}");
}

#[test]
fn encode_ktx2_from_gpu_blocks() {
    // A texture kept in BC7 blocks for the GPU is decoded before encoding.
    let src = texture(TextureKind::D2, 64, 64, 1, 1, ColorSpace::Srgb);
    let file = ktx2(&src, &Ktx2Options::default()).unwrap();
    let blocks = crate::decode_for_gpu(&file, &DecodeOptions::full(), GpuBlocks { bc: true, astc: false }).unwrap();
    assert!(crate::is_compressed(&blocks));
    let out = decode(&ktx2(&blocks, &Ktx2Options::default()).unwrap());
    assert_close(&src, &out, 7, 0.03, true);
}

//endregion

/*┌─────────────────╮
| DDS             |
└─────────────────╯*/
//region DDS

#[test]
fn encode_dds_bc7_round_trip() {
    let src = texture(TextureKind::D2, 64, 64, 1, 1, ColorSpace::Srgb);
    let out = decode(&dds(&src, true, None).unwrap());
    assert_eq!(out.source.container, "DDS");
    assert_eq!(out.source.format, "BC7_UNORM_SRGB");
    assert_eq!(out.color_space, ColorSpace::Srgb);
    assert_close(&src, &out, 7, 0.02, true);

    let linear = texture(TextureKind::D2, 37, 19, 1, 1, ColorSpace::Linear);
    let out = decode(&dds(&linear, false, None).unwrap());
    assert_eq!(out.source.format, "BC7_UNORM");
    assert_close(&linear, &out, 1, 0.02, true);
}

#[test]
fn encode_dds_cube_maps_and_arrays() {
    let cubes = texture(TextureKind::Cube, 16, 16, 2, 6, ColorSpace::Srgb);
    assert_close(&cubes, &decode(&dds(&cubes, true, None).unwrap()), 5, 0.02, true);
    let array = texture(TextureKind::D2, 32, 16, 3, 1, ColorSpace::Linear);
    assert_close(&array, &decode(&dds(&array, true, None).unwrap()), 6, 0.02, true);
}

#[test]
fn encode_dds_bc6h_round_trip() {
    let pixels = hdr_pattern(64, 32);
    let src = Texture::from_rgba32f(64, 32, pixels.clone());
    let out = decode(&dds(&src, true, None).unwrap());
    assert_eq!(out.source.format, "BC6H_UF16");
    assert_eq!(out.levels.len(), 7);
    let e = relative(&pixels, rgba32f(out.base()));
    assert!(e < 0.05, "mean relative error {e:.4}");
}

//endregion

/*┌─────────────────╮
| Pictures        |
└─────────────────╯*/
//region Pictures

#[test]
fn encode_jpeg_round_trip() {
    let src = pattern(64, 48, 0);
    let out = decode(&jpeg(64, 48, &src, 92).unwrap());
    assert_eq!(out.source.container, "JPEG");
    assert_eq!((out.width(), out.height()), (64, 48));
    let e = mae(&src, rgba8(out.base()), 3);
    assert!(e < 0.03, "mean error {e:.4}");
}

#[test]
fn encode_webp_round_trip() {
    let src = pattern(64, 48, 0);
    let out = decode(&webp(64, 48, &src, true, 0.0).unwrap());
    assert_eq!(rgba8(out.base()), &src[..]);
    let out = decode(&webp(64, 48, &src, false, 90.0).unwrap());
    let e = mae(&src, rgba8(out.base()), 4);
    assert!(e < 0.03, "mean error {e:.4}");
}

#[test]
fn encode_hdr_round_trip() {
    // 64 wide is run-length encoded, 5 wide is flat.
    for (w, h) in [(64, 32), (5, 3)] {
        let pixels = hdr_pattern(w, h);
        let out = decode(&hdr(w, h, &pixels).unwrap());
        assert_eq!((out.width(), out.height()), (w, h));
        let e = relative(&pixels, rgba32f(out.base()));
        assert!(e < 0.01, "{w}x{h}: mean relative error {e:.4}");
    }
}

#[test]
fn encode_hdr_odd_values() {
    let pixels = [f32::NAN, -1.0, f32::INFINITY, 1.0, 0.0, 1e-40, f32::MAX, 0.0];
    let out = decode(&hdr(2, 1, &pixels).unwrap());
    let v = rgba32f(out.base());
    assert!(v.iter().all(|x| x.is_finite() && *x >= 0.0));
    assert_eq!(v[0..2], [0.0, 0.0]);
    assert!(v[2] > 1e37 && v[6] > 1e37);
}

//endregion

/*┌─────────────────╮
| Bad input       |
└─────────────────╯*/
//region Bad input

#[test]
fn encode_bad_pictures_give_errors() {
    let px = vec![0u8; 16 * 16 * 4];
    assert!(jpeg(0, 16, &[], 90).is_err());
    assert!(jpeg(16, 16, &px[1..], 90).is_err());
    assert!(jpeg(70000, 1, &vec![0; 70000 * 4], 90).is_err());
    assert!(jpeg(16, 16, &px, 0).is_ok());
    assert!(webp(16, 16, &px[..100], true, 50.0).is_err());
    assert!(webp(16384, 1, &vec![0; 16384 * 4], false, 50.0).is_err());
    assert!(webp(16, 16, &px, false, f32::NAN).is_ok());
    assert!(hdr(16, 0, &[]).is_err());
    assert!(hdr(4, 4, &[0.0; 63]).is_err());
}

#[test]
fn encode_bad_textures_give_errors() {
    let ok = Ktx2Options::default();
    let mut volume = texture(TextureKind::D3, 8, 8, 1, 1, ColorSpace::Srgb);
    volume.levels[0] = Level { width: 8, height: 8, depth: 2, surfaces: vec![Pixels::Rgba8(vec![0; 8 * 8 * 2 * 4])] };
    assert!(matches!(ktx2(&volume, &ok), Err(TextureError::Unsupported(_))));
    assert!(matches!(dds(&volume, true, None), Err(TextureError::Unsupported(_))));

    let mut short = texture(TextureKind::D2, 16, 16, 1, 1, ColorSpace::Srgb);
    short.levels[0].surfaces[0] = Pixels::Rgba8(vec![0; 100]);
    assert!(ktx2(&short, &ok).is_err());
    assert!(dds(&short, true, None).is_err());

    let mut empty = texture(TextureKind::D2, 16, 16, 1, 1, ColorSpace::Srgb);
    empty.levels[0].surfaces.clear();
    assert!(ktx2(&empty, &ok).is_err());
    empty.levels.clear();
    assert!(dds(&empty, true, None).is_err());

    let flat = texture(TextureKind::Cube, 16, 8, 1, 6, ColorSpace::Srgb);
    assert!(ktx2(&flat, &ok).is_err());
    let mut five = texture(TextureKind::Cube, 8, 8, 1, 6, ColorSpace::Srgb);
    five.levels[0].surfaces.pop();
    assert!(dds(&five, true, None).is_err());

    let mut mixed = texture(TextureKind::D2, 4, 4, 2, 1, ColorSpace::Linear);
    mixed.levels[0].surfaces[1] = Pixels::Rgba32F(vec![0.0; 64]);
    assert!(ktx2(&mixed, &ok).is_err());

    let huge = Texture::from_rgba8(20000, 1, vec![0; 20000 * 4], ColorSpace::Srgb);
    assert!(matches!(ktx2(&huge, &ok), Err(TextureError::TooLarge(_))));
    let zero = Texture {
        levels: vec![Level { width: 0, height: 4, depth: 1, surfaces: vec![Pixels::Rgba8(vec![])] }],
        ..huge
    };
    assert!(dds(&zero, true, None).is_err());

    // Floating-point values the codec can't hold are clamped, not refused.
    let odd = Texture::from_rgba32f(4, 4, [f32::NAN, f32::INFINITY, -5.0, 1.0].repeat(16));
    let out = decode(&ktx2(&odd, &ok).unwrap());
    assert!(rgba32f(out.base()).iter().all(|v| v.is_finite()));
}

//endregion
