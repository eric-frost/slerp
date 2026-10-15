//! Tests of the OBJ, STL and PLY writers: scenes built here whose baked
//! geometry is worked out by hand, and files read back through this
//! crate's own loaders.

use super::*;
use slerp_scene::glam::{Mat4, Quat, Vec2, Vec3, Vec4};
use slerp_scene::{Limits, Material, Mesh, Node, Primitive, Scene, Skin, Splats, Topology, Transform};
use std::f32::consts::FRAC_PI_2;
use std::path::Path;

/*┌─────────────────╮
| Scenes          |
└─────────────────╯*/
//region Scenes

/// A right triangle in the XY plane facing +Z, with UVs, and its normals
/// when `normals`.
fn triangle(normals: bool) -> Primitive {
    Primitive {
        positions: vec![Vec3::ZERO, Vec3::X, Vec3::Y],
        normals: if normals { vec![Vec3::Z; 3] } else { Vec::new() },
        uv0: vec![Vec2::new(0.0, 1.0), Vec2::new(1.0, 1.0), Vec2::new(0.0, 0.0)],
        indices: vec![0, 1, 2],
        ..Primitive::default()
    }
}

fn mesh(name: &str, primitives: Vec<Primitive>) -> Mesh {
    Mesh { name: name.into(), primitives, target_names: Vec::new() }
}

fn node(name: &str, mesh: Option<usize>, transform: Transform, children: Vec<usize>) -> Node {
    Node { mesh, transform, children, ..Node::new(name) }
}

/// Nodes 0 "root" (moved +2 on X, turned 90 degrees about Y) holding
/// 1 "turned" (the triangle), 2 "mirror" (the triangle mirrored in X),
/// 3 "hidden" (hidden, with the triangle) and its visible child 4
/// "under"; 5 "points" (a point primitive and a line); 6 "broken" (a
/// triangle with an index past its vertices, and one good one).
fn hierarchy() -> Scene {
    let at = |x: f32, y: f32, z: f32| Transform { translation: Vec3::new(x, y, z), ..Transform::IDENTITY };
    let root = Transform { rotation: Quat::from_rotation_y(FRAC_PI_2), ..at(2.0, 0.0, 0.0) };
    let mirror = Transform { scale: Vec3::new(-1.0, 1.0, 1.0), ..at(0.0, 0.0, 1.0) };
    let points = Primitive {
        positions: vec![Vec3::ZERO, Vec3::ONE],
        indices: vec![0, 1, 7],
        topology: Topology::Points,
        ..Primitive::default()
    };
    let lines = Primitive { topology: Topology::Lines, ..triangle(false) };
    let mut broken = triangle(true);
    broken.indices = vec![0, 1, 2, 0, 9, 2];
    let mut scene = Scene {
        nodes: vec![
            node("root", None, root, vec![1, 2, 3]),
            node("turned", Some(0), at(0.0, 0.0, 0.0), vec![]),
            node("mirror", Some(0), mirror, vec![]),
            node("hidden", Some(0), at(0.0, 3.0, 0.0), vec![4]),
            node("under", Some(0), at(0.0, 1.0, 0.0), vec![]),
            node("points", Some(1), at(0.0, 0.0, -1.0), vec![]),
            node("broken", Some(2), at(0.0, -2.0, 0.0), vec![]),
        ],
        roots: vec![0, 5, 6],
        meshes: vec![
            mesh("tri", vec![triangle(true)]),
            mesh("cloud", vec![points, lines]),
            mesh("broken", vec![broken]),
        ],
        ..Scene::default()
    };
    scene.nodes[3].visible = false;
    scene
}

/// Two joints in a line up Y, the second bent 90 degrees about Z at rest,
/// skinning a mesh whose node is moved far away (which skinning ignores).
/// Vertex 0 at the origin follows joint 0; vertex 1 at (0, 2, 0) follows
/// joint 1, which takes it to (-1, 1, 0); vertex 2 at (1, 0, 0) follows
/// joint 0.
fn skinned() -> Scene {
    let joint1 = Transform { translation: Vec3::Y, rotation: Quat::from_rotation_z(FRAC_PI_2), ..Transform::IDENTITY };
    let prim = Primitive {
        positions: vec![Vec3::ZERO, Vec3::new(0.0, 2.0, 0.0), Vec3::X],
        joints: vec![[0, 0, 0, 0], [1, 0, 0, 0], [0, 0, 0, 0]],
        weights: vec![Vec4::X; 3],
        indices: vec![0, 2, 1],
        ..Primitive::default()
    };
    let far = Transform { translation: Vec3::new(50.0, 0.0, 0.0), ..Transform::IDENTITY };
    let mut body = node("body", Some(0), far, vec![]);
    body.skin = Some(0);
    Scene {
        nodes: vec![node("hip", None, Transform::IDENTITY, vec![1]), node("knee", None, joint1, vec![]), body],
        roots: vec![0, 2],
        meshes: vec![mesh("legs", vec![prim])],
        skins: vec![Skin {
            name: "skin".into(),
            joints: vec![0, 1],
            inverse_bind: vec![Mat4::IDENTITY, Mat4::from_translation(-Vec3::Y)],
            skeleton: Some(0),
        }],
        ..Scene::default()
    }
}

/// A closed box with UVs and normals per face (a cube of side 2 m, also
/// stretched and moved so it isn't symmetric), a coloured material and
/// vertex colours on one face, as two meshes.
fn coloured_box() -> Scene {
    let mut prim = Primitive::default();
    for axis in 0..3 {
        for sign in [-1.0f32, 1.0] {
            let n = Vec3::from_array(std::array::from_fn(|i| if i == axis { sign } else { 0.0 }));
            // u x v = n, so the corners below go anticlockwise seen from
            // outside.
            let u = n.any_orthonormal_vector();
            let v = n.cross(u);
            let base = prim.positions.len() as u32;
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)] {
                prim.positions.push(n + u * a + v * b);
                prim.normals.push(n);
                prim.uv0.push(Vec2::new((a + 1.0) * 0.5, (b + 1.0) * 0.25));
            }
            prim.indices.extend([0, 1, 2, 0, 2, 3].map(|i| base + i));
        }
    }
    let mut painted = prim.clone();
    painted.colors = (0..painted.positions.len()).map(|i| Vec4::new(i as f32 / 24.0, 0.5, 1.0, 1.0)).collect();
    prim.material = Some(0);
    let stretch =
        Transform { translation: Vec3::new(0.3, 1.0, -0.2), scale: Vec3::new(1.0, 0.5, 0.75), ..Transform::IDENTITY };
    let beside = Transform { translation: Vec3::new(3.0, 0.0, 0.5), ..Transform::IDENTITY };
    Scene {
        nodes: vec![node("box", Some(0), stretch, vec![]), node("box", Some(1), beside, vec![])],
        roots: vec![0, 1],
        meshes: vec![mesh("plain", vec![prim]), mesh("painted", vec![painted])],
        materials: vec![Material { base_color: Vec4::new(0.5, 0.25, 1.0, 1.0), ..Material::default() }],
        ..Scene::default()
    }
}

//endregion

/*┌─────────────────╮
| Baking          |
└─────────────────╯*/
//region Baking

fn close(a: Vec3, b: Vec3, tolerance: f32) -> bool {
    (a - b).length() <= tolerance
}

fn names(b: &Baked) -> Vec<&str> {
    b.meshes.iter().map(|m| m.name.as_str()).collect()
}

/// The triangle's own normal from its winding.
fn face_normal(m: &BakedMesh, t: [u32; 3]) -> Vec3 {
    let p = t.map(|i| m.positions[i as usize]);
    (p[1] - p[0]).cross(p[2] - p[0]).normalize()
}

#[test]
fn bakes_transforms_and_leaves_out_hidden_nodes() {
    let b = bake(&hierarchy(), &Part::Scene, false);
    assert_eq!(names(&b), ["turned", "mirror", "points", "broken"]);

    // The root turns +X to -Z and moves 2 on X.
    let turned = &b.meshes[0];
    assert!(close(turned.positions[1], Vec3::new(2.0, 0.0, -1.0), 1e-5), "{:?}", turned.positions);
    assert!(close(turned.normals[0], Vec3::X, 1e-5), "{:?}", turned.normals);
    assert_eq!(turned.uvs, triangle(true).uv0);
    assert!(face_normal(turned, turned.triangles[0]).dot(turned.normals[0]) > 0.99);

    // Mirrored: its normal is the mirror image, and the winding still
    // agrees with it.
    let mirror = &b.meshes[1];
    assert_eq!(mirror.triangles, [[0, 2, 1]]);
    assert!(close(mirror.positions[0], Vec3::new(3.0, 0.0, 0.0), 1e-5), "{:?}", mirror.positions);
    assert!(close(mirror.positions[1], Vec3::new(3.0, 0.0, 1.0), 1e-5), "{:?}", mirror.positions);
    assert!(close(mirror.normals[0], Vec3::X, 1e-5), "{:?}", mirror.normals);
    assert!(face_normal(mirror, mirror.triangles[0]).dot(mirror.normals[0]) > 0.99);

    // Points stay, the point past the vertices and the line don't; the
    // triangle past its vertices is dropped and the good one kept.
    let points = &b.meshes[2];
    assert_eq!((points.points.as_slice(), points.triangles.len()), ([0, 1].as_slice(), 0));
    assert!(points.normals.is_empty() && points.uvs.is_empty() && points.colors.is_empty());
    assert!(close(points.positions[1], Vec3::new(1.0, 1.0, 0.0), 1e-6));
    assert_eq!(b.meshes[3].triangles, [[0, 1, 2]]);
    let warned = |s: &str| b.warnings.iter().any(|w| w.contains(s));
    for s in ["1 line primitive is left out", "1 triangle that referred", "1 point that referred", "only in PLY"] {
        assert!(warned(s), "no warning {s:?} in {:?}", b.warnings);
    }
}

#[test]
fn picked_nodes_show_even_when_hidden() {
    let scene = hierarchy();
    let b = bake(&scene, &Part::Nodes(vec![3, 4, 99]), false);
    assert_eq!(names(&b), ["hidden", "under"]);
    // "under" sits 1 above "hidden", 3 above the root.
    assert!(close(b.meshes[1].positions[0], Vec3::new(2.0, 4.0, 0.0), 1e-5), "{:?}", b.meshes[1].positions);
    assert!(b.warnings.iter().any(|w| w.contains("no node 99")), "{:?}", b.warnings);

    let b = bake(&scene, &Part::Nodes(vec![0]), false);
    assert_eq!(names(&b), ["turned", "mirror"]);

    // A mesh alone keeps its own coordinates.
    let b = bake(&scene, &Part::Mesh(0), false);
    assert_eq!(names(&b), ["tri"]);
    assert_eq!(b.meshes[0].positions, triangle(true).positions);
    assert!(bake(&scene, &Part::Mesh(7), false).meshes.is_empty());
}

#[test]
fn names_are_unique() {
    let b = bake(&coloured_box(), &Part::Scene, false);
    assert_eq!(names(&b), ["box", "box.001"]);
}

#[test]
fn skinned_meshes_are_posed_at_rest() {
    let b = bake(&skinned(), &Part::Scene, false);
    let legs = &b.meshes[0];
    assert_eq!(legs.name, "body");
    let expected = [Vec3::ZERO, Vec3::new(-1.0, 1.0, 0.0), Vec3::X];
    for (p, e) in legs.positions.iter().zip(expected) {
        assert!(close(*p, e, 1e-5), "{:?}", legs.positions);
    }
    // No normals in the file: they are made from the posed triangle.
    assert!(close(legs.normals[0], Vec3::Z, 1e-5), "{:?}", legs.normals);
    assert!(b.warnings.iter().any(|w| w.contains("Skeletons")), "{:?}", b.warnings);
}

#[test]
fn morph_targets_take_their_default_weights() {
    let mut scene = hierarchy();
    scene.meshes[0].primitives[0].targets =
        vec![slerp_scene::MorphTarget { positions: vec![Vec3::Y; 3], normals: Vec::new() }];
    scene.nodes[1].weights = vec![0.5];
    let b = bake(&scene, &Part::Scene, false);
    // Moved 0.5 up for "turned" only; "mirror" has no weights.
    assert!(close(b.meshes[0].positions[0], Vec3::new(2.0, 0.5, 0.0), 1e-5), "{:?}", b.meshes[0].positions);
    assert!(close(b.meshes[1].positions[0], Vec3::new(3.0, 0.0, 0.0), 1e-5));
    assert!(b.warnings.iter().any(|w| w.contains("Morph targets")));
}

#[test]
fn centres_the_box() {
    let b = bake(&coloured_box(), &Part::Scene, true);
    let mut bounds = slerp_scene::Aabb::EMPTY;
    b.meshes.iter().flat_map(|m| &m.positions).for_each(|&p| bounds.add(p));
    assert!(bounds.center().length() < 1e-5, "{:?}", bounds);
}

#[test]
fn colours_are_vertex_colours_times_base_colour() {
    let b = bake(&coloured_box(), &Part::Scene, false);
    assert!(b.meshes[0].colors.iter().all(|&c| c == Vec4::new(0.5, 0.25, 1.0, 1.0)));
    // No material: the vertex colours alone.
    assert_eq!(b.meshes[1].colors[23], Vec4::new(23.0 / 24.0, 0.5, 1.0, 1.0));
    assert!(b.warnings.iter().any(|w| w.contains("Materials")));
    // Neither vertex colours nor a colour: none.
    assert!(bake(&hierarchy(), &Part::Scene, false).meshes.iter().all(|m| m.colors.is_empty()));
}

#[test]
fn damaged_scenes_lose_only_the_broken_pieces() {
    let mut scene = hierarchy();
    scene.roots.push(1000);
    scene.nodes[1].mesh = Some(50);
    scene.nodes[2].children.push(2);
    scene.nodes[5].skin = Some(9);
    scene.nodes[6].skin = Some(0);
    scene.skins.push(Skin { joints: vec![999], ..Skin::default() });
    let p = &mut scene.meshes[2].primitives[0];
    p.normals.pop();
    p.uv0.clear();
    p.joints = vec![[300, 0, 0, 0]; 3];
    p.weights = vec![Vec4::ONE; 3];
    p.colors = vec![Vec4::splat(f32::NAN); 3];
    scene.meshes[1].primitives[0].positions[1] = Vec3::splat(f32::INFINITY);
    scene.splats = Some(Splats { positions: vec![Vec3::ZERO], ..Splats::default() });
    let b = bake(&scene, &Part::Scene, true);
    assert_eq!(names(&b), ["mirror", "points", "broken"]);
    assert!(b.meshes.iter().flat_map(|m| &m.positions).all(|p| p.is_finite()));
    assert!(b.meshes.iter().flat_map(|m| &m.colors).all(|c| c.is_finite()));
    assert_eq!(b.meshes[2].normals.len(), 3);
    assert!(b.warnings.iter().any(|w| w.contains("splats")));
    for format in [obj, stl, ply] {
        assert!(!format(&b).is_empty());
    }
}

//endregion

/*┌─────────────────╮
| Round trips     |
└─────────────────╯*/
//region Round trips

fn load(file: &str, bytes: &[u8]) -> Result<Scene, slerp_scene::LoadError> {
    let path = Path::new("/nonexistent").join(file);
    let format = crate::sniff(&path, bytes).expect("recognised");
    match crate::load(format, &path, bytes, &Limits::viewer())? {
        slerp_scene::Asset::Scene(scene) => Ok(scene),
        _ => panic!("not a scene"),
    }
}

/// Every triangle's corners: position, UV (or zero) and colour (or white).
fn corners(b: &Baked) -> Vec<(Vec3, Vec2, Vec4)> {
    let mut out = Vec::new();
    for m in &b.meshes {
        for t in &m.triangles {
            for &i in t {
                let i = i as usize;
                let uv = m.uvs.get(i).copied().unwrap_or(Vec2::ZERO);
                out.push((m.positions[i], uv, m.colors.get(i).copied().unwrap_or(Vec4::ONE)));
            }
        }
    }
    out
}

/// Checks the corners of `back` against `want` within `tolerance` metres,
/// UVs and colours when asked.
fn same_corners(want: &Baked, back: &Baked, tolerance: f32, uvs: bool, colors: bool) {
    let (a, b) = (corners(want), corners(back));
    assert_eq!(a.len(), b.len());
    for (i, (x, y)) in a.iter().zip(&b).enumerate() {
        assert!(close(x.0, y.0, tolerance), "corner {i}: {:?} vs {:?}", x.0, y.0);
        if uvs {
            assert!((x.1 - y.1).length() < 1e-6, "corner {i}: uv {:?} vs {:?}", x.1, y.1);
        }
        if colors {
            assert!((x.2 - y.2).abs().max_element() < 0.01, "corner {i}: colour {:?} vs {:?}", x.2, y.2);
        }
    }
}

#[test]
fn obj_reads_back_the_same() {
    for scene in [hierarchy(), coloured_box(), skinned()] {
        let want = bake(&scene, &Part::Scene, false);
        let file = obj(&want);
        let back = bake(&load("t.obj", &file).unwrap(), &Part::Scene, false);
        let with_triangles: Vec<&str> =
            want.meshes.iter().filter(|m| !m.triangles.is_empty()).map(|m| m.name.as_str()).collect();
        assert_eq!(names(&back), with_triangles);
        same_corners(&want, &back, 1e-6, true, true);
        // Normals as written.
        for (w, b) in want.meshes.iter().filter(|m| !m.triangles.is_empty()).zip(&back.meshes) {
            for (t, u) in w.triangles.iter().zip(&b.triangles) {
                for k in 0..3 {
                    let (n, m) = (w.normals[t[k] as usize], b.normals[u[k] as usize]);
                    assert!(close(n, m, 1e-5), "{n:?} vs {m:?}");
                }
            }
        }
    }
}

#[test]
fn ply_reads_back_the_same() {
    for scene in [hierarchy(), coloured_box(), skinned()] {
        let want = bake(&scene, &Part::Scene, false);
        let file = ply(&want);
        let loaded = load("t.ply", &file).unwrap();
        assert_eq!(loaded.triangle_count(), want.meshes.iter().map(|m| m.triangles.len()).sum::<usize>());
        let back = bake(&loaded, &Part::Scene, false);
        // UVs and colours only when every mesh has them: the box keeps
        // both, the points of `hierarchy` have no UVs.
        let uvs = want.meshes.iter().all(|m| !m.uvs.is_empty());
        let colors = want.meshes.iter().all(|m| !m.colors.is_empty());
        same_corners(&want, &back, 1e-6, uvs, colors);
        assert_eq!(back.meshes[0].colors.is_empty(), !colors);
    }
}

#[test]
fn ply_keeps_points() {
    let want = bake(&hierarchy(), &Part::Nodes(vec![5]), false);
    let file = ply(&want);
    let back = load("t.ply", &file).unwrap();
    let p = &back.meshes[0].primitives[0];
    assert_eq!((p.topology, p.positions.len()), (Topology::Points, 2));
}

#[test]
fn stl_reads_back_the_same() {
    // Not `skinned`, which lies flat in the XY plane: the STL loader takes
    // such a part, standing on its Y = 0 plane, for one modelled Y up.
    for scene in [hierarchy(), coloured_box()] {
        let want = bake(&scene, &Part::Scene, true);
        let file = stl(&want);
        let triangles: usize = want.meshes.iter().map(|m| m.triangles.len()).sum();
        assert_eq!(file.len(), 84 + 50 * triangles);
        let back = bake(&load("t.stl", &file).unwrap(), &Part::Scene, false);
        same_corners(&want, &back, 1e-5, false, false);
    }
    // The first facet's stored normal, turned back to Y up, is the face's.
    let want = bake(&coloured_box(), &Part::Scene, false);
    let file = stl(&want);
    let f = |at: usize| f32::from_le_bytes(file[at..at + 4].try_into().unwrap());
    let stored = Vec3::new(f(84), f(92), -f(88));
    let m = &want.meshes[0];
    assert!(close(stored, m.normals[m.triangles[0][0] as usize], 1e-5), "{stored:?}");
}

#[test]
fn empty_scenes_give_empty_files() {
    let b = bake(&Scene::default(), &Part::Scene, true);
    assert!(b.meshes.is_empty() && b.warnings.is_empty());
    assert_eq!(obj(&b), b"# Written by Slerp\n");
    let s = stl(&b);
    assert_eq!((s.len(), &s[80..]), (84, [0u8; 4].as_slice()));
    let p = ply(&b);
    let text = String::from_utf8(p).unwrap();
    assert!(text.starts_with("ply\nformat binary_little_endian 1.0\n"));
    assert!(text.contains("element vertex 0\n") && text.contains("element face 0\n") && text.ends_with("end_header\n"));
    // Slerp's loaders refuse them as holding nothing, without panicking.
    assert!(load("t.obj", &obj(&b)).is_err());
    assert!(load("t.stl", &stl(&b)).is_err());
    assert!(load("t.ply", &ply(&b)).is_err());
}

/// Real files from the test corpus in `local/assets/` (skipped when it
/// isn't there): each is written in every format and read back with the
/// same number of triangles.
#[test]
fn corpus_files_read_back_with_every_triangle() {
    let assets = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../local/assets");
    let files =
        ["stl/3DBenchy.stl", "ply/stanford-bunny/bun_zipper.ply", "fbx/ufbx/blender_293_suzanne_subsurf_uv.obj"];
    for file in files {
        let path = assets.join(file);
        let Ok(bytes) = std::fs::read(&path) else { continue };
        let scene = load(path.file_name().unwrap().to_str().unwrap(), &bytes).unwrap();
        let start = std::time::Instant::now();
        let baked = bake(&scene, &Part::Scene, true);
        let triangles: usize = baked.meshes.iter().map(|m| m.triangles.len()).sum();
        assert_eq!(triangles, scene.triangle_count(), "{file}");
        for (ext, write) in [("obj", obj as fn(&Baked) -> Vec<u8>), ("stl", stl), ("ply", ply)] {
            let written = write(&baked);
            let back = load(&format!("t.{ext}"), &written).unwrap();
            assert_eq!(back.triangle_count(), triangles, "{file} as {ext}");
        }
        eprintln!("{file}: {triangles} triangles baked, written and read back in {:?}", start.elapsed());
    }
}

//endregion
