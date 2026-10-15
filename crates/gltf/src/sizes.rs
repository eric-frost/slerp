//! How many bytes of the file each mesh and clip takes, worked out from the
//! JSON alone, for the viewer's Contents panel.
//!
//! A piece's size is the sum of the accessors it reads (each counted once,
//! as its elements are stored, without the gaps an interleaved view leaves
//! between them), plus the Draco views of compressed primitives.  Where a
//! buffer view is meshopt-compressed, an accessor counts its share of the
//! compressed bytes.  Accessors two pieces share count in both.

use crate::accessor::element_bytes;
use crate::json::{AnimationJ, MeshJ, Root};
use std::collections::BTreeSet;

/// Bytes the mesh's primitives read: every attribute, the indices, the
/// morph targets, and Draco's compressed geometry.
pub fn mesh_bytes(root: &Root, mesh: &MeshJ) -> u64 {
    let mut accessors = BTreeSet::new();
    let mut draco_views = BTreeSet::new();
    for p in &mesh.primitives {
        accessors.extend(p.attributes.values().copied());
        accessors.extend(p.indices);
        accessors.extend(p.targets.iter().flat_map(|t| t.values().copied()));
        draco_views.extend(p.extensions.draco.as_ref().map(|d| d.buffer_view));
    }
    let views = draco_views.into_iter().filter_map(|v| root.buffer_views.get(v)).map(|v| v.byte_length);
    accessors.into_iter().map(|a| accessor_bytes(root, a)).chain(views).fold(0, u64::saturating_add)
}

/// Bytes the clip's samplers read: their keyframe times and values.
pub fn clip_bytes(root: &Root, clip: &AnimationJ) -> u64 {
    let accessors: BTreeSet<usize> = clip.samplers.iter().flat_map(|s| [s.input, s.output]).collect();
    accessors.into_iter().map(|a| accessor_bytes(root, a)).fold(0, u64::saturating_add)
}

/// Bytes one accessor takes: its elements, and a sparse accessor's indices
/// and values.  An accessor without a buffer view is all zeros and takes
/// none, apart from its sparse part.
fn accessor_bytes(root: &Root, index: usize) -> u64 {
    let Some(acc) = root.accessors.get(index) else { return 0 };
    let Some(element) = element_bytes(acc) else { return 0 };
    let dense = acc.buffer_view.map_or(0, |v| stored(root, v, acc.count.saturating_mul(element)));
    let sparse = acc.sparse.as_ref().map_or(0, |s| {
        let index_size = match s.indices.component_type {
            5121 => 1,
            5123 => 2,
            _ => 4,
        };
        stored(root, s.indices.buffer_view, s.count.saturating_mul(index_size)).saturating_add(stored(
            root,
            s.values.buffer_view,
            s.count.saturating_mul(element),
        ))
    });
    dense.saturating_add(sparse)
}

/// What `bytes` of a buffer view's data take in the file: no more than the
/// view holds (a damaged count can't make an accessor larger than its
/// view), and their share of the compressed bytes where meshopt
/// compressed the view.
fn stored(root: &Root, view: usize, bytes: u64) -> u64 {
    let Some(v) = root.buffer_views.get(view) else { return 0 };
    let bytes = bytes.min(v.byte_length);
    match v.extensions.meshopt_ext.as_ref().or(v.extensions.meshopt_khr.as_ref()) {
        Some(m) if v.byte_length > 0 => {
            (u128::from(bytes) * u128::from(m.byte_length) / u128::from(v.byte_length)).try_into().unwrap_or(u64::MAX)
        }
        _ => bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn root(json: &str) -> Root {
        serde_json::from_str(json).unwrap()
    }

    #[test]
    fn meshes_count_each_accessor_once() {
        // Two primitives share their positions (12 VEC3 floats, 144 bytes)
        // and have 36 and 6 u16 indices of their own.
        let r = root(
            r#"{
            "bufferViews": [{"buffer": 0, "byteLength": 144}, {"buffer": 0, "byteLength": 84}],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": 12, "type": "VEC3"},
                {"bufferView": 1, "componentType": 5123, "count": 36, "type": "SCALAR"},
                {"bufferView": 1, "byteOffset": 72, "componentType": 5123, "count": 6, "type": "SCALAR"}
            ],
            "meshes": [{"primitives": [
                {"attributes": {"POSITION": 0}, "indices": 1},
                {"attributes": {"POSITION": 0}, "indices": 2}
            ]}]
        }"#,
        );
        assert_eq!(mesh_bytes(&r, &r.meshes[0]), 144 + 72 + 12);
    }

    #[test]
    fn compressed_views_count_their_share() {
        // A meshopt view of 1,000 bytes that compressed to 250, and a Draco
        // primitive whose accessors have no view of their own.
        let r = root(
            r#"{
            "bufferViews": [
                {"buffer": 1, "byteLength": 1000, "extensions": {"EXT_meshopt_compression":
                    {"buffer": 0, "byteLength": 250, "byteStride": 4, "count": 250, "mode": "ATTRIBUTES"}}},
                {"buffer": 0, "byteLength": 300}
            ],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": 125, "type": "SCALAR"},
                {"componentType": 5126, "count": 50, "type": "VEC3"}
            ],
            "meshes": [
                {"primitives": [{"attributes": {"POSITION": 0}}]},
                {"primitives": [{"attributes": {"POSITION": 1},
                    "extensions": {"KHR_draco_mesh_compression": {"bufferView": 1, "attributes": {"POSITION": 0}}}}]}
            ]
        }"#,
        );
        assert_eq!(mesh_bytes(&r, &r.meshes[0]), 125);
        assert_eq!(mesh_bytes(&r, &r.meshes[1]), 300);
    }

    #[test]
    fn damaged_counts_stay_within_their_view() {
        let r = root(
            r#"{
            "bufferViews": [{"buffer": 0, "byteLength": 64}],
            "accessors": [
                {"bufferView": 0, "componentType": 5126, "count": 18446744073709551615, "type": "MAT4"},
                {"bufferView": 7, "componentType": 5126, "count": 3, "type": "VEC3"},
                {"bufferView": 0, "componentType": 1, "count": 3, "type": "VEC3"}
            ],
            "animations": [{"samplers": [{"input": 0, "output": 1}, {"input": 0, "output": 2}, {"input": 9, "output": 0}]}]
        }"#,
        );
        assert_eq!(clip_bytes(&r, &r.animations[0]), 64);
    }
}
