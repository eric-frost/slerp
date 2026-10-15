//! The facts about one piece that the viewer's Contents panel lists under
//! it: what a texture, mesh, node, material, clip or skeleton is made of.
//! Facts about a scene's pieces need the scene the viewer shows (the one
//! the listing indexes); pictures are read from what the listing holds.

use super::pieces::{Piece, count, group_digits as group, material_slots, own_name};
use super::{Contents, ItemId, Source};
use slerp_scene::{AlphaMode, Material, Scene, Texture};
use slerp_textures::{ColorSpace, Pixels};
use std::sync::Arc;

type Facts = Vec<(String, String)>;

impl Contents {
    /// What piece `id` is made of, as name and value pairs, most telling
    /// first.  Empty for items with nothing to add to their one-line
    /// detail, and for scene pieces when `scene` is `None`.
    pub fn details(&self, id: ItemId, scene: Option<&Scene>) -> Facts {
        let Some(Source::Piece(piece)) = self.item(id).map(|i| &i.source) else { return Vec::new() };
        let picture = match piece {
            Piece::Texture(i) => self.held.textures.get(*i),
            Piece::MaterialPreview => self.held.material_preview.as_ref(),
            Piece::SavedPicture => self.held.saved_picture.as_ref(),
            Piece::Picture(i) => self.held.gallery.get(*i).map(|(_, t)| t),
            _ => None,
        };
        if let Some(t) = picture {
            let colour = match piece {
                Piece::Texture(i) => self.held.texture_colour.get(*i).copied().flatten(),
                _ => None,
            };
            return texture(t, colour);
        }
        if let (Piece::MaterialBall, Some((_, m))) = (piece, &self.held.material) {
            return material(m, &self.held.textures, None);
        }
        let Some(scene) = scene else { return Vec::new() };
        match piece {
            Piece::Mesh(i) => scene.meshes.get(*i).map_or_else(Vec::new, |_| mesh(scene, *i)),
            Piece::Node(i) => scene.nodes.get(*i).map_or_else(Vec::new, |_| node(scene, *i)),
            Piece::Material(i) => scene.materials.get(*i).map_or_else(Vec::new, |m| {
                let users = scene.meshes.iter().filter(|mesh| mesh.primitives.iter().any(|p| p.material == Some(*i)));
                material(m, &scene.textures, Some(users.count()))
            }),
            Piece::Animation(i) => scene.animations.get(*i).map_or_else(Vec::new, clip),
            Piece::Skeleton(i) => scene.skins.get(*i).map_or_else(Vec::new, |s| skeleton(scene, s)),
            _ => Vec::new(),
        }
    }
}

/*┌─────────────────╮
| Pictures        |
└─────────────────╯*/
//region Pictures

/// `colour` is what the materials using the texture make of it: colour
/// (sRGB) or data (linear), which an 8-bit file such as a PNG doesn't say.
fn texture(t: &Texture, colour: Option<bool>) -> Facts {
    let s = &t.source;
    let mut facts = vec![("Size".to_string(), format!("{} × {}", s.width.max(t.width()), s.height.max(t.height())))];
    let mut format = s.container.clone();
    if !s.format.is_empty() {
        format = if format.is_empty() { s.format.clone() } else { format!("{format}, {}", s.format) };
    }
    if let Some(sc) = &s.supercompression {
        format += &format!(", {sc}");
    }
    if !format.is_empty() {
        facts.push(("Format".into(), format));
    }
    let levels = (s.mip_count as usize).max(t.levels.len());
    if levels > 1 {
        facts.push(("Mip levels".into(), levels.to_string()));
    }
    if t.layers > 1 {
        facts.push(("Layers".into(), t.layers.to_string()));
    }
    if t.faces == 6 {
        facts.push(("Faces".into(), "6, a cube map".into()));
    }
    let hdr = t.levels.first().and_then(|l| l.surfaces.first()).is_some_and(Pixels::is_hdr);
    let space = match (hdr, colour, t.color_space) {
        (true, _, _) => "linear, floating point",
        (false, Some(false), _) => "data (normals, roughness), linear",
        (false, None, ColorSpace::Linear) => "linear",
        _ => "sRGB",
    };
    facts.push(("Colours".into(), format!("{space}{}", if t.has_alpha { ", with alpha" } else { "" })));
    let decoded: u64 = t
        .levels
        .iter()
        .flat_map(|l| &l.surfaces)
        .map(|p| match p {
            Pixels::Rgba8(v) => v.len() as u64,
            Pixels::Rgba32F(v) => v.len() as u64 * 4,
            Pixels::Blocks(_, v) => v.len() as u64,
        })
        .sum();
    if decoded > 0 {
        facts.push(("In memory".into(), bytes(decoded)));
    }
    facts
}

//endregion

/*┌─────────────────╮
| Scene pieces    |
└─────────────────╯*/
//region Scene pieces

fn mesh(scene: &Scene, i: usize) -> Facts {
    let m = &scene.meshes[i];
    let prims = &m.primitives;
    let triangles: usize = prims.iter().map(|p| p.triangle_count()).sum();
    let vertices: usize = prims.iter().map(|p| p.positions.len()).sum();
    let mut facts = vec![
        ("Triangles".to_string(), group(triangles)),
        ("Vertices".into(), group(vertices)),
        ("Primitives".into(), prims.len().to_string()),
    ];
    let all = |f: &dyn Fn(&slerp_scene::Primitive) -> bool| !prims.is_empty() && prims.iter().all(f);
    let any = |f: &dyn Fn(&slerp_scene::Primitive) -> bool| prims.iter().any(f);
    let mut attributes = Vec::new();
    if all(&|p| !p.normals.is_empty()) {
        attributes.push("normals");
    }
    if any(&|p| !p.tangents.is_empty()) {
        attributes.push("tangents");
    }
    match (any(&|p| !p.uv0.is_empty()), any(&|p| !p.uv1.is_empty())) {
        (true, true) => attributes.push("2 UV sets"),
        (true, false) => attributes.push("UVs"),
        _ => {}
    }
    if any(&|p| !p.colors.is_empty()) {
        attributes.push("vertex colours");
    }
    if any(&|p| p.is_skinned()) {
        attributes.push("skin weights");
    }
    if !attributes.is_empty() {
        facts.push(("Attributes".into(), attributes.join(", ")));
    }
    let mut materials: Vec<usize> = prims.iter().filter_map(|p| p.material).collect();
    materials.sort_unstable();
    materials.dedup();
    if !materials.is_empty() {
        facts.push(("Materials".into(), names(materials.iter().map(|&k| material_name(scene, k)))));
    }
    let targets = prims.iter().map(|p| p.targets.len()).max().unwrap_or(0);
    if targets > 0 {
        facts.push(("Blend shapes".into(), targets.to_string()));
    }
    let users = scene.nodes.iter().filter(|n| n.mesh == Some(i)).count();
    if users > 1 {
        facts.push(("Used by".into(), count(users, "node", "nodes")));
    }
    facts
}

fn node(scene: &Scene, i: usize) -> Facts {
    let n = &scene.nodes[i];
    let mut facts = Vec::new();
    if let Some(m) = n.mesh.and_then(|m| scene.meshes.get(m)) {
        let triangles: usize = m.primitives.iter().map(|p| p.triangle_count()).sum();
        facts.push((
            "Mesh".into(),
            format!("{}, {}", label(&m.name, "unnamed"), count(triangles, "triangle", "triangles")),
        ));
    }
    if let Some(s) = n.skin.and_then(|s| scene.skins.get(s)) {
        facts.push(("Skin".into(), count(s.joints.len(), "joint", "joints")));
    }
    if !n.children.is_empty() {
        facts.push(("Children".into(), n.children.len().to_string()));
    }
    let t = &n.transform;
    facts.push(("Position".into(), triple(t.translation.to_array())));
    let (y, x, z) = t.rotation.to_euler(slerp_scene::glam::EulerRot::YXZ);
    let degrees = [x, y, z].map(|r| r.to_degrees());
    if degrees.iter().any(|d| d.abs() > 0.005) {
        facts.push(("Rotation".into(), degrees.map(|d| format!("{}°", number(d))).join(", ")));
    }
    let s = t.scale;
    if (s - slerp_scene::glam::Vec3::ONE).abs().max_element() > 1e-5 {
        let uniform = (s.x - s.y).abs() < 1e-5 && (s.y - s.z).abs() < 1e-5;
        facts.push(("Scale".into(), if uniform { number(s.x) } else { triple(s.to_array()) }));
    }
    facts
}

/// A material's facts; `textures` are what its slots index, `users` how
/// many meshes wear it, when it is one of a scene's.
fn material(m: &Material, textures: &[Arc<Texture>], users: Option<usize>) -> Facts {
    let c = m.base_color;
    let mut facts =
        vec![("Base colour".to_string(), format!("{}, alpha {}", hex(c.truncate().to_array()), number(c.w)))];
    for (slot, t) in material_slots(m) {
        let name = textures.get(t).and_then(|t| own_name(t)).unwrap_or_else(|| format!("texture {t}"));
        let mut slot = slot.to_string();
        if let Some(first) = slot.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        // "Lightmap" is a map already.
        let key = if slot.ends_with("map") { slot } else { format!("{slot} map") };
        facts.push((key, name));
    }
    facts.push(("Metallic".into(), number(m.metallic)));
    facts.push(("Roughness".into(), number(m.roughness)));
    if m.emissive != slerp_scene::glam::Vec3::ZERO {
        facts.push(("Emissive".into(), triple(m.emissive.to_array())));
    }
    facts.push((
        "Alpha".into(),
        match m.alpha_mode {
            AlphaMode::Opaque => "opaque".into(),
            AlphaMode::Mask(cut) => format!("cut out below {}", number(cut)),
            AlphaMode::Blend => "blended".into(),
        },
    ));
    facts.push(("Sides".into(), if m.double_sided { "both" } else { "front" }.into()));
    if m.unlit {
        facts.push(("Shading".into(), "unlit".into()));
    }
    if m.clearcoat > 0.0 {
        facts.push((
            "Clearcoat".into(),
            format!("{}, roughness {}", number(m.clearcoat), number(m.clearcoat_roughness)),
        ));
    }
    if m.transmission > 0.0 {
        facts.push(("Transmission".into(), number(m.transmission)));
    }
    if m.ior != 1.5 || m.specular != 1.0 {
        facts.push(("Specular".into(), format!("{}, IOR {}", number(m.specular), number(m.ior))));
    }
    if let Some(users) = users.filter(|&u| u > 0) {
        facts.push(("Used by".into(), count(users, "mesh", "meshes")));
    }
    facts
}

fn clip(a: &slerp_scene::Animation) -> Facts {
    let mut nodes: Vec<usize> = a.channels.iter().map(|c| c.node).collect();
    nodes.sort_unstable();
    nodes.dedup();
    let keys: usize = a.channels.iter().map(|c| c.times.len()).sum();
    vec![
        ("Length".to_string(), format!("{} s", number(a.duration))),
        ("Channels".into(), group(a.channels.len())),
        ("Moves".into(), count(nodes.len(), "node", "nodes")),
        ("Keyframes".into(), group(keys)),
    ]
}

fn skeleton(scene: &Scene, s: &slerp_scene::Skin) -> Facts {
    let mut facts = vec![("Joints".to_string(), group(s.joints.len()))];
    if let Some(root) = s.skeleton.and_then(|r| scene.nodes.get(r)) {
        facts.push(("Root".into(), label(&root.name, "unnamed")));
    }
    facts
}

//endregion

/*┌─────────────────╮
| Wording         |
└─────────────────╯*/
//region Wording

fn material_name(scene: &Scene, i: usize) -> String {
    scene.materials.get(i).map_or_else(|| format!("material {i}"), |m| label(&m.name, &format!("material {i}")))
}

fn label(name: &str, fallback: &str) -> String {
    if name.trim().is_empty() { fallback.to_string() } else { name.trim().to_string() }
}

/// Up to five names, then how many more.
fn names(all: impl Iterator<Item = String>) -> String {
    let all: Vec<String> = all.collect();
    let shown = all.iter().take(5).cloned().collect::<Vec<_>>().join(", ");
    if all.len() > 5 { format!("{shown} and {} more", all.len() - 5) } else { shown }
}

/// A number with at most three decimals and no trailing zeros.
fn number(v: f32) -> String {
    if !v.is_finite() {
        return v.to_string();
    }
    let s = format!("{v:.3}");
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" { "0".into() } else { s.to_string() }
}

fn triple(v: [f32; 3]) -> String {
    v.map(number).join(", ")
}

/// A linear colour as the sRGB hex code people know from paint programs.
fn hex(c: [f32; 3]) -> String {
    let byte = |v: f32| {
        let v = if v.is_finite() { v.clamp(0.0, 1.0) } else { 0.0 };
        let s = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (s * 255.0 + 0.5) as u8
    };
    format!("#{:02x}{:02x}{:02x}", byte(c[0]), byte(c[1]), byte(c[2]))
}

/// Bytes as people read them, as the viewer shows sizes.
pub(super) fn bytes(n: u64) -> String {
    let n = n as f64;
    if n >= 1e9 {
        format!("{:.2} GB", n / 1e9)
    } else if n >= 1e6 {
        format!("{:.1} MB", n / 1e6)
    } else if n >= 1e3 {
        format!("{:.0} kB", n / 1e3)
    } else {
        format!("{n:.0} bytes")
    }
}

//endregion
