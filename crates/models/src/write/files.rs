//! Laying baked meshes out as OBJ text, binary STL and binary PLY.  The
//! conventions each file is written in are explained in `write`'s module
//! comment.

use super::{Baked, BakedMesh};
use crate::common::linear_to_srgb;
use slerp_scene::glam::{Vec2, Vec3, Vec4};
use std::io::Write;

/*┌─────────────────╮
| OBJ             |
└─────────────────╯*/
//region OBJ

/// Wavefront OBJ text: one `o` per mesh, `v`, `vt`, `vn`, `f` (1-based,
/// v/vt/vn).  Meshes with vertex colours write them after the position
/// (`v x y z r g b`, sRGB), which Blender, MeshLab and Slerp read.  Meshes
/// without triangles (point clouds) are left out, as is a mesh's `points`.
pub fn obj(b: &Baked) -> Vec<u8> {
    let estimate: usize = b.meshes.iter().map(|m| m.positions.len() * 64 + m.triangles.len() * 40).sum();
    let mut out = Vec::with_capacity(estimate.min(1 << 30) + 64);
    out.extend_from_slice(b"# Written by Slerp\n");
    // OBJ numbers positions, texture coordinates and normals separately,
    // across the whole file.
    let (mut v, mut vt, mut vn) = (1u64, 1u64, 1u64);
    for m in b.meshes.iter().filter(|m| !m.triangles.is_empty()) {
        out.extend_from_slice(b"o ");
        out.extend(m.name.bytes().map(|c| if c == b'\n' || c == b'\r' { b' ' } else { c }));
        out.push(b'\n');
        let alpha = m.colors.iter().any(|c| c.w < 1.0);
        for (i, p) in m.positions.iter().enumerate() {
            let _ = write!(out, "v {} {} {}", p.x, p.y, p.z);
            if let Some(c) = m.colors.get(i) {
                let s = srgb(*c);
                let _ = write!(out, " {:.4} {:.4} {:.4}", s[0], s[1], s[2]);
                if alpha {
                    let _ = write!(out, " {:.4}", c.w);
                }
            }
            out.push(b'\n');
        }
        for uv in &m.uvs {
            let _ = writeln!(out, "vt {} {}", uv.x, 1.0 - uv.y);
        }
        for n in &m.normals {
            let _ = writeln!(out, "vn {} {} {}", n.x, n.y, n.z);
        }
        let (has_uv, has_n) = (!m.uvs.is_empty(), !m.normals.is_empty());
        for t in &m.triangles {
            out.push(b'f');
            for &i in t {
                let i = i as u64;
                out.push(b' ');
                integer(&mut out, v + i);
                if has_uv || has_n {
                    out.push(b'/');
                }
                if has_uv {
                    integer(&mut out, vt + i);
                }
                if has_n {
                    out.push(b'/');
                    integer(&mut out, vn + i);
                }
            }
            out.push(b'\n');
        }
        v += m.positions.len() as u64;
        vt += m.uvs.len() as u64;
        vn += m.normals.len() as u64;
    }
    out
}

/// Writes a decimal integer without the formatting machinery, since faces
/// hold three to nine of them per line.
fn integer(out: &mut Vec<u8>, mut n: u64) {
    let mut digits = [0u8; 20];
    let mut at = digits.len();
    loop {
        at -= 1;
        digits[at] = b'0' + (n % 10) as u8;
        n /= 10;
        if n == 0 {
            break;
        }
    }
    out.extend_from_slice(&digits[at..]);
}

//endregion

/*┌─────────────────╮
| STL             |
└─────────────────╯*/
//region STL

/// Binary STL of every triangle (normal per facet), Z up and in
/// millimetres.
pub fn stl(b: &Baked) -> Vec<u8> {
    let total: usize = b.meshes.iter().map(|m| m.triangles.len()).sum();
    let count = total.min(u32::MAX as usize);
    let mut out = Vec::with_capacity(84 + count * 50);
    // The header must not start with "solid", which marks ASCII STL.
    let mut header = [0u8; 80];
    let text = b"Binary STL written by Slerp; Z up, millimetres";
    header[..text.len()].copy_from_slice(text);
    out.extend_from_slice(&header);
    out.extend_from_slice(&(count as u32).to_le_bytes());
    let triangles = b.meshes.iter().flat_map(|m| m.triangles.iter().map(move |t| (m, t))).take(count);
    for (m, t) in triangles {
        let p = t.map(|i| stl_space(m.positions.get(i as usize).copied().unwrap_or(Vec3::ZERO)));
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or_zero();
        for v in std::iter::once(n).chain(p) {
            for c in v.to_array() {
                out.extend_from_slice(&c.to_le_bytes());
            }
        }
        out.extend_from_slice(&[0, 0]);
    }
    out
}

/// From the scene's Y up and metres to Z up and millimetres: the inverse of
/// the STL loader's turn (-90 degrees about X) and scale.
fn stl_space(p: Vec3) -> Vec3 {
    Vec3::new(p.x, -p.z, p.y) * 1000.0
}

//endregion

/*┌─────────────────╮
| PLY             |
└─────────────────╯*/
//region PLY

/// Binary little-endian PLY: x y z, nx ny nz and s t properties when every
/// mesh has them, red green blue alpha (uchar) when any mesh has colours
/// (the others white, so one textured part doesn't take every colour
/// away), faces as `list uchar int vertex_indices`.  Every mesh's vertices go into the one
/// vertex element, points included: a file without faces is a point cloud.
pub fn ply(b: &Baked) -> Vec<u8> {
    // 1. The properties to write.
    let meshes: Vec<&BakedMesh> = b.meshes.iter().filter(|m| !m.positions.is_empty()).collect();
    let all = |f: fn(&BakedMesh) -> bool| !meshes.is_empty() && meshes.iter().all(|m| f(m));
    let (normals, uvs) = (all(|m| !m.normals.is_empty()), all(|m| !m.uvs.is_empty()));
    let colors = meshes.iter().any(|m| !m.colors.is_empty());
    let vertices: usize = meshes.iter().map(|m| m.positions.len()).sum();
    // PLY's int index holds 2^31 vertices, far more than fit in memory.
    let faces: usize = meshes.iter().map(|m| m.triangles.len()).sum();

    // 2. The header.
    let mut header = String::from("ply\nformat binary_little_endian 1.0\ncomment Written by Slerp\n");
    header += &format!("element vertex {vertices}\nproperty float x\nproperty float y\nproperty float z\n");
    if normals {
        header += "property float nx\nproperty float ny\nproperty float nz\n";
    }
    if uvs {
        header += "property float s\nproperty float t\n";
    }
    if colors {
        header += "property uchar red\nproperty uchar green\nproperty uchar blue\nproperty uchar alpha\n";
    }
    header += &format!("element face {faces}\nproperty list uchar int vertex_indices\nend_header\n");

    // 3. Vertices, then faces with each mesh's indices moved past the
    //    vertices of the meshes before it.
    let row = 12 + if normals { 12 } else { 0 } + if uvs { 8 } else { 0 } + if colors { 4 } else { 0 };
    let mut out = Vec::with_capacity(header.len() + vertices * row + faces * 13);
    out.extend_from_slice(header.as_bytes());
    let f32s = |out: &mut Vec<u8>, values: &[f32]| values.iter().for_each(|v| out.extend_from_slice(&v.to_le_bytes()));
    for m in &meshes {
        for i in 0..m.positions.len() {
            f32s(&mut out, &m.positions[i].to_array());
            if normals {
                f32s(&mut out, &m.normals.get(i).copied().unwrap_or(Vec3::ZERO).to_array());
            }
            if uvs {
                let uv = m.uvs.get(i).copied().unwrap_or(Vec2::ZERO);
                f32s(&mut out, &[uv.x, 1.0 - uv.y]);
            }
            if colors {
                let c = m.colors.get(i).copied().unwrap_or(Vec4::ONE);
                let s = srgb(c);
                let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
                out.extend_from_slice(&[byte(s[0]), byte(s[1]), byte(s[2]), byte(c.w)]);
            }
        }
    }
    let mut base = 0usize;
    for m in &meshes {
        for t in &m.triangles {
            out.push(3);
            for &i in t {
                out.extend_from_slice(&((base + i as usize) as i32).to_le_bytes());
            }
        }
        base += m.positions.len();
    }
    out
}

//endregion

/// A linear colour's red, green and blue encoded as sRGB, 0..1.
fn srgb(c: Vec4) -> [f32; 3] {
    [linear_to_srgb(c.x), linear_to_srgb(c.y), linear_to_srgb(c.z)]
}
