//! Flattening a scene part into world-space meshes at rest, as Slerp draws
//! it: node transforms applied, skinned meshes posed by their joints,
//! default morph weights applied, hidden nodes left out.

use super::{Baked, BakedMesh, Part};
use slerp_scene::glam::{Mat3, Mat4, Vec2, Vec3, Vec4};
use slerp_scene::{Aabb, Material, Mesh, Pose, Primitive, Scene, Topology};
use std::collections::HashMap;

/// Bakes `part` at rest: node world transforms applied (normals by the
/// inverse transpose, winding flipped for mirroring transforms), skinned
/// meshes posed at rest by their joints, hidden nodes left out, then moved
/// so the box's centre is at the origin when `centre`.
///
/// A skinned mesh ignores its node's transform and follows the joints, as
/// in glTF and Slerp's renderer; its winding still flips with its node's
/// world matrix, as the renderer draws it.  Damaged scenes (indices out of
/// range, attribute arrays of the wrong length) lose only the broken
/// pieces, never panic.
pub fn bake(scene: &Scene, part: &Part, centre: bool) -> Baked {
    let mut b = Baker { scene, out: Baked::default(), names: HashMap::new(), lost: Lost::default() };
    match part {
        Part::Mesh(m) => match scene.meshes.get(*m) {
            Some(mesh) => {
                let name = if mesh.name.is_empty() { "mesh".to_string() } else { mesh.name.clone() };
                b.add(name, mesh, &Placed { world: Mat4::IDENTITY, joints: None, weights: &[] });
            }
            None => b.out.warnings.push(format!("The scene has no mesh {m}.")),
        },
        Part::Nodes(picked) => {
            let missing: Vec<String> =
                picked.iter().filter(|&&x| x >= scene.nodes.len()).map(|x| x.to_string()).collect();
            if !missing.is_empty() {
                b.out.warnings.push(format!("The scene has no node {}.", missing.join(", ")));
            }
            b.nodes(&shown_nodes(scene, picked, true));
        }
        Part::Scene => {
            b.nodes(&shown_nodes(scene, &scene.roots, false));
            if scene.splats.as_ref().is_some_and(|s| !s.is_empty()) {
                b.out.warnings.push("Gaussian splats are left out: these formats hold only meshes and points.".into());
            }
        }
    }
    if centre {
        let mut bounds = Aabb::EMPTY;
        b.out.meshes.iter().flat_map(|m| &m.positions).for_each(|&p| bounds.add(p));
        if !bounds.is_empty() {
            let c = bounds.center();
            b.out.meshes.iter_mut().flat_map(|m| &mut m.positions).for_each(|p| *p -= c);
        }
    }
    b.finish()
}

/// The nodes under `starts` (each with its subtree) whose meshes Slerp
/// draws, each once, in depth-first order.  A hidden node hides its
/// subtree, as in the renderer; with `picked_show` the starting nodes show
/// even when hidden themselves, as the Contents panel's pictures show them.
fn shown_nodes(scene: &Scene, starts: &[usize], picked_show: bool) -> Vec<usize> {
    let n = scene.nodes.len();
    let shows = |x: usize| scene.nodes[x].visible;
    let mut seen = vec![false; n];
    let mut order = Vec::new();
    let mut stack: Vec<usize> = starts.iter().rev().copied().filter(|&x| x < n && (picked_show || shows(x))).collect();
    while let Some(x) = stack.pop() {
        if std::mem::replace(&mut seen[x], true) {
            continue;
        }
        order.push(x);
        stack.extend(scene.nodes[x].children.iter().rev().copied().filter(|&c| c < n && shows(c)));
    }
    order
}

/// Where a mesh goes: its node's world matrix, the skin's joint matrices
/// when it is skinned, and its morph weights.
struct Placed<'a> {
    world: Mat4,
    joints: Option<&'a [Mat4]>,
    weights: &'a [f32],
}

/// What was left out, turned into warnings at the end.
#[derive(Default)]
struct Lost {
    lines: usize,
    broken_triangles: usize,
    broken_points: usize,
    materials: bool,
    skinned: bool,
    morphed: bool,
    points: bool,
    second_uvs: bool,
    too_many_vertices: bool,
}

struct Baker<'a> {
    scene: &'a Scene,
    out: Baked,
    /// The names given so far, each with the last number used to make it
    /// unique.
    names: HashMap<String, usize>,
    lost: Lost,
}

impl Baker<'_> {
    /// Bakes the meshes of `nodes`, posed at rest.
    fn nodes(&mut self, nodes: &[usize]) {
        let scene = self.scene;
        let pose = Pose::rest(scene);
        let mut joints: Vec<Option<Vec<Mat4>>> = vec![None; scene.skins.len()];
        for &x in nodes {
            let node = &scene.nodes[x];
            let Some(mesh) = node.mesh.and_then(|m| scene.meshes.get(m)) else { continue };
            let skin = node.skin.filter(|&s| s < scene.skins.len());
            if let Some(s) = skin
                && joints[s].is_none()
            {
                joints[s] = Some(pose.joint_matrices(scene, s));
            }
            let name = [&node.name, &mesh.name].into_iter().find(|n| !n.is_empty()).cloned();
            let placed = Placed {
                world: pose.world.get(x).copied().unwrap_or(Mat4::IDENTITY),
                joints: skin.and_then(|s| joints[s].as_deref()),
                weights: pose.weights.get(x).map_or(&[], Vec::as_slice),
            };
            self.add(name.unwrap_or_else(|| format!("node {x}")), mesh, &placed);
        }
        if !scene.animations.is_empty() {
            self.out.warnings.push("Animations aren't saved; the model is written in its rest pose.".into());
        }
    }

    /// Bakes one mesh's triangle and point primitives into a new
    /// `BakedMesh`; lines are left out.
    fn add(&mut self, name: String, mesh: &Mesh, placed: &Placed) {
        // 1. Which attributes the baked mesh has: each one any of its
        //    primitives has, filled in for the others.  Triangles always
        //    get normals, computed where the file has none.  Colours are
        //    vertex colours times base colours; the light grey of
        //    `Material::default`, which loaders give files that say
        //    nothing about colour, counts as white, so that a mesh with
        //    neither vertex colours nor a chosen colour gets none, and
        //    colours read back from a written file come out as they went
        //    in.
        let scene = self.scene;
        let mut kept: Vec<&Primitive> = Vec::with_capacity(mesh.primitives.len());
        for p in &mesh.primitives {
            match p.topology {
                Topology::Lines => self.lost.lines += 1,
                _ => kept.push(p),
            }
        }
        let has = |len: usize, p: &Primitive| len > 0 && len == p.positions.len();
        let grey = Material::default().base_color;
        let factor = |p: &Primitive| match p.material.and_then(|m| scene.materials.get(m)) {
            Some(m) if m.base_color != grey => m.base_color,
            _ => Vec4::ONE,
        };
        let any_normals = kept.iter().any(|p| p.topology == Topology::Triangles || has(p.normals.len(), p));
        let any_uvs = kept.iter().any(|p| has(p.uv0.len(), p));
        let any_colors = kept.iter().any(|p| has(p.colors.len(), p) || factor(p) != Vec4::ONE);

        let mut out = BakedMesh { name: self.unique(name), ..BakedMesh::default() };
        for p in kept {
            let Ok(base) = u32::try_from(out.positions.len()) else {
                self.lost.too_many_vertices = true;
                break;
            };
            let count = p.positions.len().min((u32::MAX - base) as usize);
            self.lost.too_many_vertices |= count < p.positions.len();
            self.lost.materials |= p.material.is_some();
            self.lost.second_uvs |= !p.uv1.is_empty();
            self.lost.morphed |= !p.targets.is_empty();

            // 2. Vertices: morphed by the default weights, then skinned or
            //    moved by the node.
            let skinned = placed.joints.filter(|_| has(p.joints.len(), p) && has(p.weights.len(), p));
            self.lost.skinned |= skinned.is_some();
            let morphs: Vec<(usize, f32)> = placed
                .weights
                .iter()
                .enumerate()
                .filter(|&(t, &w)| w != 0.0 && w.is_finite() && t < p.targets.len())
                .map(|(t, &w)| (t, w))
                .collect();
            let normals = has(p.normals.len(), p).then_some(&p.normals);
            let world_normals = normal_matrix(placed.world);
            out.positions.reserve(count);
            if any_normals {
                out.normals.reserve(count);
            }
            for i in 0..count {
                let mut pos = p.positions[i];
                let mut normal = normals.map_or(Vec3::ZERO, |n| n[i]);
                for &(t, w) in &morphs {
                    let target = &p.targets[t];
                    pos += target.positions.get(i).copied().unwrap_or(Vec3::ZERO) * w;
                    if normals.is_some() {
                        normal += target.normals.get(i).copied().unwrap_or(Vec3::ZERO) * w;
                    }
                }
                let (pos, normal) = match skinned {
                    Some(joints) => {
                        let (j, w) = (p.joints[i], p.weights[i]);
                        let mut m = Mat4::ZERO;
                        for k in 0..4 {
                            if w[k] != 0.0 {
                                m += joints.get(j[k] as usize).copied().unwrap_or(Mat4::IDENTITY) * w[k];
                            }
                        }
                        (m.transform_point3(pos), normal_matrix(m) * normal)
                    }
                    None => (placed.world.transform_point3(pos), world_normals * normal),
                };
                out.positions.push(if pos.is_finite() { pos } else { Vec3::ZERO });
                if any_normals {
                    out.normals.push(normal.normalize_or_zero());
                }
            }

            // 3. Texture coordinates and colours, filled in where missing.
            if any_uvs {
                if has(p.uv0.len(), p) {
                    out.uvs.extend(p.uv0[..count].iter().map(|&uv| if uv.is_finite() { uv } else { Vec2::ZERO }));
                } else {
                    out.uvs.resize(out.positions.len(), Vec2::ZERO);
                }
            }
            if any_colors {
                let f = factor(p);
                let clamp = |c: Vec4| if c.is_finite() { c.clamp(Vec4::ZERO, Vec4::ONE) } else { Vec4::ONE };
                if has(p.colors.len(), p) {
                    out.colors.extend(p.colors[..count].iter().map(|&c| clamp(c * f)));
                } else {
                    out.colors.resize(out.positions.len(), clamp(f));
                }
            }

            // 4. Triangles and points, with indices into the new vertices;
            //    ones that point past the vertices are dropped.
            let valid = |i: u32| (i as usize) < count;
            match p.topology {
                Topology::Triangles => {
                    let first = out.triangles.len();
                    let mirrored = placed.world.determinant() < 0.0;
                    for t in p.indices.chunks_exact(3) {
                        if !t.iter().all(|&i| valid(i)) {
                            self.lost.broken_triangles += 1;
                            continue;
                        }
                        let [a, b, c] = [t[0] + base, t[1] + base, t[2] + base];
                        out.triangles.push(if mirrored { [a, c, b] } else { [a, b, c] });
                    }
                    if normals.is_none() {
                        smooth_normals(&out.positions, &mut out.normals, &out.triangles[first..], base as usize);
                    }
                }
                Topology::Points => {
                    self.lost.points = true;
                    let before = out.points.len();
                    out.points.extend(p.indices.iter().filter(|&&i| valid(i)).map(|&i| i + base));
                    self.lost.broken_points += p.indices.len() - (out.points.len() - before);
                }
                Topology::Lines => {}
            }
        }
        self.out.meshes.push(out);
    }

    /// `name`, or `name.001`, `name.002` and so on (Blender's way) when a
    /// mesh already has it.
    fn unique(&mut self, name: String) -> String {
        let Some(&last) = self.names.get(&name) else {
            self.names.insert(name.clone(), 0);
            return name;
        };
        let mut k = last;
        let unique = loop {
            k += 1;
            let candidate = format!("{name}.{k:03}");
            if !self.names.contains_key(&candidate) {
                break candidate;
            }
        };
        self.names.insert(name, k);
        self.names.insert(unique.clone(), 0);
        unique
    }

    fn finish(mut self) -> Baked {
        let l = &self.lost;
        let w = &mut self.out.warnings;
        if l.materials {
            w.push("Materials and textures aren't saved; OBJ and PLY keep base colours as vertex colours.".into());
        }
        if l.skinned {
            w.push("Skeletons aren't saved; skinned meshes are written posed at rest.".into());
        }
        if l.morphed {
            w.push("Morph targets (shape keys) aren't saved; meshes keep their default shape.".into());
        }
        if l.second_uvs {
            w.push("Second texture coordinate sets (lightmap UVs) aren't saved.".into());
        }
        if l.lines > 0 {
            let (s, verb) = (plural(l.lines, "", "s"), plural(l.lines, "is", "are"));
            w.push(format!("{} line primitive{s} {verb} left out: these formats get triangles and points.", l.lines));
        }
        if l.points {
            w.push("Points are kept only in PLY files; OBJ and STL leave them out.".into());
        }
        for (n, what) in [(l.broken_triangles, "triangle"), (l.broken_points, "point")] {
            if n > 0 {
                let (s, verb) = (plural(n, "", "s"), plural(n, "was", "were"));
                w.push(format!("{n} {what}{s} that referred to missing vertices {verb} left out."));
            }
        }
        if l.too_many_vertices {
            w.push("A mesh has more than 4 billion vertices; the rest are left out.".into());
        }
        self.out
    }
}

fn plural(n: usize, one: &'static str, many: &'static str) -> &'static str {
    if n == 1 { one } else { many }
}

/// Carries normals through `m`: the inverse transpose, computed as the
/// cofactor matrix (the determinant times the inverse transpose) with the
/// determinant's sign, so that a mesh flattened by a zero scale doesn't
/// divide by zero.
fn normal_matrix(m: Mat4) -> Mat3 {
    let m = Mat3::from_mat4(m);
    let cofactor = Mat3::from_cols(m.y_axis.cross(m.z_axis), m.z_axis.cross(m.x_axis), m.x_axis.cross(m.y_axis));
    cofactor * m.determinant().signum()
}

/// Fills `normals[base..]` for `triangles` (whose indices start at `base`)
/// with smooth vertex normals, each face weighted by its corner's angle,
/// as `Primitive::ensure_normals` makes them for drawing.
fn smooth_normals(positions: &[Vec3], normals: &mut [Vec3], triangles: &[[u32; 3]], base: usize) {
    let normals = &mut normals[base..];
    for t in triangles {
        let [a, b, c] = t.map(|i| i as usize);
        let [pa, pb, pc] = [positions[a], positions[b], positions[c]];
        let n = (pb - pa).cross(pc - pa).normalize_or_zero();
        normals[a - base] += n * angle(pb - pa, pc - pa);
        normals[b - base] += n * angle(pc - pb, pa - pb);
        normals[c - base] += n * angle(pa - pc, pb - pc);
    }
    for n in normals {
        *n = n.try_normalize().unwrap_or(Vec3::Y);
    }
}

/// The angle between two edges, 0 when either has no length.
fn angle(a: Vec3, b: Vec3) -> f32 {
    a.normalize_or_zero().dot(b.normalize_or_zero()).clamp(-1.0, 1.0).acos()
}
