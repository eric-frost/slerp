//! Writers for Wavefront OBJ, binary STL and binary PLY.
//!
//! None of the three formats has nodes, skins, materials or animation, so
//! a part of a scene is first flattened (`bake`) into world-space triangle
//! meshes as Slerp draws them at rest, and each writer then only lays those
//! out in its own syntax.  What the flattening can't keep is listed in
//! `Baked::warnings`, for the person saving the file.
//!
//! Each writer stores coordinates and texture coordinates so that Slerp's
//! own loader in this crate reads the file back as it was written:
//!
//! - OBJ and PLY keep the scene's axes (Y up, metres), since neither has an
//!   up axis or a unit and the loaders keep coordinates as stored.  Both
//!   store v upwards from the bottom of the picture, as Blender and MeshLab
//!   do, while Slerp's scene counts it downwards from the top (glTF's
//!   convention), so v is written as `1 - v`, the inverse of what the
//!   loaders do.  Vertex colours are written sRGB-encoded, as the loaders
//!   expect and other programs show them; alpha stays linear.
//! - STL is written Z up and in millimetres, as CAD programs and slicers
//!   read it.  Slerp's STL loader turns Z up back to Y up, and takes a part
//!   larger than 10 units to be in millimetres, so a part larger than 1 cm
//!   comes back at its own size.  Smaller parts come back 1000 times too
//!   large, and a part lying flat in the scene's XY plane can be taken for
//!   Y up; both are guesses the loader makes because STL says nothing.
//!
//! The writers build the whole file in memory, as one buffer, formatting
//! numbers straight into it; meshes of tens of millions of triangles cost
//! the file's size and nothing per vertex beyond it.

mod bake;
mod files;
#[cfg(test)]
mod tests;

pub use bake::bake;
pub use files::{obj, ply, stl};

use slerp_scene::glam::{Vec2, Vec3, Vec4};

/// What part of a scene to write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Part {
    /// Every node the viewer draws: those reached from the scene's roots,
    /// less the hidden ones and everything beneath them.
    Scene,
    /// These nodes, each with everything beneath it.  A node picked here
    /// is written even when hidden, as the Contents panel shows it alone;
    /// hidden nodes beneath it are left out.
    Nodes(Vec<usize>),
    /// One mesh alone, in its own coordinates (no node transform).
    Mesh(usize),
}

/// A scene part flattened into world-space triangle meshes at rest.
#[derive(Clone, Debug, Default)]
pub struct Baked {
    pub meshes: Vec<BakedMesh>,
    /// What couldn't be kept, in sentences for people (materials and
    /// animation aren't saved, morph targets ignored, splats left out, ...).
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Default)]
pub struct BakedMesh {
    /// The node's name (or the mesh's for `Part::Mesh`), unique within the
    /// file.
    pub name: String,
    pub positions: Vec<Vec3>,
    /// One per position, or empty.
    pub normals: Vec<Vec3>,
    /// One per position, or empty.  The scene's convention (as loaded).
    pub uvs: Vec<Vec2>,
    /// One per position (linear RGBA, 0..1), or empty: vertex colours times
    /// the material's base colour factor.
    pub colors: Vec<Vec4>,
    pub triangles: Vec<[u32; 3]>,
    /// Point primitives' vertex indices (PLY keeps them; OBJ and STL
    /// don't).
    pub points: Vec<u32>,
}
