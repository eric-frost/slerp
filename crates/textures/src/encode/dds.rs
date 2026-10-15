//! The DDS container: the 124-byte legacy header with the "DX10" FourCC,
//! then the DX10 extension naming the DXGI format, the array size and
//! whether the layers are cube maps.  Every reader since Direct3D 10
//! understands it, and it is the only way to say BC6H, BC7 or sRGB.  The
//! fields mirror what the reader in `crate::dds` takes.

/// DXGI formats this writer produces.
pub(super) const DXGI_BC6H_UF16: u32 = 95;
pub(super) const DXGI_BC7_UNORM: u32 = 98;
pub(super) const DXGI_BC7_UNORM_SRGB: u32 = 99;

// Header flags (DDSD_*): which fields are valid.
const DDSD_CAPS: u32 = 0x1;
const DDSD_HEIGHT: u32 = 0x2;
const DDSD_WIDTH: u32 = 0x4;
const DDSD_PIXELFORMAT: u32 = 0x1000;
const DDSD_MIPMAPCOUNT: u32 = 0x2_0000;
const DDSD_LINEARSIZE: u32 = 0x8_0000;
// The pixel format's flags: the FourCC field is set.
const DDPF_FOURCC: u32 = 0x4;
// Surface capabilities (DDSCAPS_*, DDSCAPS2_*).
const DDSCAPS_COMPLEX: u32 = 0x8;
const DDSCAPS_TEXTURE: u32 = 0x1000;
const DDSCAPS_MIPMAP: u32 = 0x40_0000;
const DDSCAPS2_CUBEMAP_ALL_FACES: u32 = 0xfe00;
// The DX10 extension's resource dimension and its cube map flag.
const D3D10_RESOURCE_DIMENSION_TEXTURE2D: u32 = 3;
const D3D10_RESOURCE_MISC_TEXTURECUBE: u32 = 0x4;

/// The shape of a block-compressed 2D texture, its array or its cube maps.
pub(super) struct Shape {
    pub width: u32,
    pub height: u32,
    pub mips: u32,
    /// Array layers; for cube maps, the number of whole cubes.
    pub layers: u32,
    pub cube: bool,
    pub dxgi: u32,
}

/// The file: `data` holds every surface's blocks in DDS order (each layer's
/// faces in turn, each face with its whole mip chain, largest first).
pub(super) fn write(shape: &Shape, data: &[u8]) -> Vec<u8> {
    let top = shape.width.div_ceil(4) as u64 * shape.height.div_ceil(4) as u64 * 16;
    let many = shape.mips > 1 || shape.layers > 1 || shape.cube;
    let mut flags = DDSD_CAPS | DDSD_HEIGHT | DDSD_WIDTH | DDSD_PIXELFORMAT | DDSD_LINEARSIZE;
    if shape.mips > 1 {
        flags |= DDSD_MIPMAPCOUNT;
    }
    let mut caps = DDSCAPS_TEXTURE;
    if many {
        caps |= DDSCAPS_COMPLEX;
    }
    if shape.mips > 1 {
        caps |= DDSCAPS_MIPMAP;
    }
    let caps2 = if shape.cube { DDSCAPS2_CUBEMAP_ALL_FACES } else { 0 };
    let misc = if shape.cube { D3D10_RESOURCE_MISC_TEXTURECUBE } else { 0 };
    let mut out = Vec::with_capacity(4 + 124 + 20 + data.len());
    out.extend_from_slice(b"DDS ");
    let mut put = |values: &[u32]| values.iter().for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
    // 1. The legacy header: its size, which fields are set, the height,
    //    width, the largest level's bytes, depth and mip count, then 11
    //    reserved values.
    put(&[124, flags, shape.height, shape.width, top.min(u32::MAX as u64) as u32, 0, shape.mips]);
    put(&[0; 11]);
    // 2. Its pixel format, which only points on to the DX10 extension: the
    //    structure's size, flags, FourCC, bit count and four channel masks.
    put(&[32, DDPF_FOURCC, u32::from_le_bytes(*b"DX10"), 0, 0, 0, 0, 0]);
    // 3. Its capabilities, the cube map faces present, and 3 reserved values.
    put(&[caps, caps2, 0, 0, 0]);
    // 4. The DX10 extension: the format, a 2D resource, the cube map flag,
    //    the number of layers (whole cubes for cube maps), and the alpha mode
    //    left unknown.
    put(&[shape.dxgi, D3D10_RESOURCE_DIMENSION_TEXTURE2D, misc, shape.layers, 0]);
    out.extend_from_slice(data);
    out
}
