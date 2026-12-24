//! What the bridge looks like: spans of a six-lane deck between two parapets, on piers. Made from Carbon's own road and
//! barrier textures, which the city's shared sets keep loaded.

use blackbox_scenery::ScenerySection;
use blackbox_scenery::build::{Placement, section};
use blackbox_solid::{ShadingGroup, Solid, Vertex, VertexBuffer};

use super::path::{self, Station};
use super::{HALF_WIDTH, SPAN, shore, spans};

/// Lane textures from the middle of the road outwards: diffuse and normal map. Their line is on the middle side.
const LANES: [[&str; 2]; 3] = [
    ["TRN_PAVA_YL_01_D", "TRN_PAVA_YL_01_N"],
    ["TRN_PAVA_WD_01_D", "TRN_PAVA_WD_01_N"],
    ["TRN_PAVA_WD_01_D", "TRN_PAVA_WD_01_N"],
];
const CONCRETE: [&str; 2] = ["ARC_CONCRETE_FWYBARRIER_05_D", "ARC_CONCRETE_FWYBARRIER_05_N"];
/// The metres one repeat of a texture takes along the road.
const REPEAT: f32 = 30.0;
/// The grey of the road at the end of Rockport's, and that of the parts that face down.
const LIT: [u8; 4] = [86, 86, 86, 127];
const SHADED: [u8; 4] = [48, 48, 50, 127];

const PARAPET: [f32; 2] = [0.35, 1.0];
const DEPTH: f32 = 1.8;
/// Half the width and half the length of a pier's column, and how far below the sea it ends.
const COLUMN: [f32; 2] = [2.2, 1.3];
const COLUMN_AT: f32 = 6.0;
const SEA_BED: f32 = -20.0;
/// Bytes of a vertex with a tangent and the effect of a surface with a normal map and no reflection.
const STRIDE: usize = 60;
const NORMAL_MAPPED: u32 = 3;
/// The flags of placements that cast no shadow map of their own and show in every view.
const FLAGS: u32 = 0x60;

pub(super) struct Mesh {
    name: String,
    origin: [f32; 3],
    vertices: Vec<Vertex>,
    tangents: Vec<[f32; 4]>,
    indices: Vec<u16>,
    groups: Vec<ShadingGroup>,
    textures: Vec<u32>,
}

/// A strip of the deck's cross-section, from left to right as seen from the side it shows.
struct Face {
    /// `[right, up]` of its two edges.
    from: [f32; 2],
    to: [f32; 2],
    u: [f32; 2],
    color: [u8; 4],
}

impl Mesh {
    pub(super) fn new(name: String, origin: [f32; 3]) -> Self {
        let (vertices, tangents) = (Vec::new(), Vec::new());
        Self { name, origin, vertices, tangents, indices: Vec::new(), groups: Vec::new(), textures: Vec::new() }
    }

    /// Adds a quad of the corners `a b` (one end) and `c d` (the other), which shows the side they go round anticlockwise
    /// as `a b d c`.
    pub(super) fn quad(&mut self, corners: [[f32; 3]; 4], uv: [[f32; 2]; 4], color: [u8; 4]) {
        let [a, b, c, _] = corners.map(glam::Vec3::from_array);
        let normal = (b - a).cross(c - a).normalize_or_zero();
        let along_u = (b - a).normalize_or_zero() * (uv[1][0] - uv[0][0]).signum();
        let along_v = (c - a) * (uv[2][1] - uv[0][1]).signum();
        let hand = normal.cross(along_u).dot(along_v).signum();
        let first = self.vertices.len() as u16;
        for (p, uv) in corners.into_iter().zip(uv) {
            let position = [0, 1, 2].map(|i| p[i] - self.origin[i]);
            self.vertices.push(Vertex { position, normal: normal.to_array(), color_bgra: color, uv });
            self.tangents.push([along_u.x, along_u.y, along_u.z, hand]);
        }
        self.indices.extend([0, 1, 2, 1, 3, 2].map(|i| first + i));
    }

    /// Ends the material of everything added since the last one: its diffuse and normal map.
    pub(super) fn material(&mut self, effect_id: u32, textures: [&str; 2]) {
        let first_index = self.groups.last().map_or(0, |g| g.first_index + g.num_indices);
        let num_indices = self.indices.len() as u32 - first_index;
        let slots = textures.map(|name| self.texture(name));
        let (bounds_min, bounds_max) = bounds(&self.vertices);
        self.groups.push(ShadingGroup {
            bounds_min,
            bounds_max,
            texture_slots: [slots[0], slots[1], slots[0], slots[0], slots[0]],
            light_material: 0xFF,
            effect_id,
            flags: 0,
            num_vertices: num_indices / 6 * 4,
            num_triangles: num_indices / 3,
            first_index,
            num_indices,
            base_vertex: 0,
            vertex_buffer: 0,
            bone_table: None,
        });
    }

    fn texture(&mut self, name: &str) -> u8 {
        let hash = blackbox_hash::bstring_hash(name);
        let at = self.textures.iter().position(|t| *t == hash).unwrap_or_else(|| {
            self.textures.push(hash);
            self.textures.len() - 1
        });
        at as u8
    }

    fn finish(self) -> (Solid, Placement) {
        let name_hash = blackbox_hash::bstring_hash(&self.name);
        let (bounds_min, bounds_max) = bounds(&self.vertices);
        let radius = self.vertices.iter().map(|v| glam::Vec3::from_array(v.position).length()).fold(0.0, f32::max);
        let placement = Placement {
            name: self.name.clone(),
            solids: [name_hash, name_hash, name_hash, 0],
            local_min: bounds_min,
            local_max: bounds_max,
            radius,
            position: self.origin,
            rows: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            exclude_flags: FLAGS,
        };
        let solid = Solid {
            name: self.name,
            name_hash,
            version: 0,
            flags: 0,
            bounds_min,
            bounds_max,
            transform: glam::Mat4::IDENTITY.to_cols_array(),
            num_polys: (self.indices.len() / 3) as u16,
            density: 0.0,
            texture_hashes: self.textures,
            light_material_hashes: Vec::new(),
            markers: Vec::new(),
            vertex_buffers: vec![VertexBuffer {
                stride: STRIDE,
                first_vertex: 0,
                vertex_count: self.vertices.len() as u32,
            }],
            vertices: self.vertices,
            skin: None,
            secondary_uvs: None,
            tangents: Some(self.tangents),
            indices: self.indices,
            groups: self.groups,
        };
        (solid, placement)
    }
}

fn bounds(vertices: &[Vertex]) -> ([f32; 3], [f32; 3]) {
    let fold = |start: f32, pick: fn(f32, f32) -> f32| {
        [0, 1, 2].map(|i| vertices.iter().map(|v| v.position[i]).fold(start, pick))
    };
    (fold(f32::INFINITY, f32::min), fold(f32::NEG_INFINITY, f32::max))
}

/// The models of the bridge and where they stand, as section `number`.
pub fn build(number: u32) -> (Vec<Solid>, ScenerySection) {
    let (solids, placements): (Vec<_>, Vec<_>) =
        spans().map(span).chain([shore::sea(), shore::bed(), shore::bank()]).map(Mesh::finish).unzip();
    let scenery = section(number, &placements).unwrap_or_else(|e| {
        log::error!("Carbon: the bridge is not drawn: {e:?}");
        ScenerySection { section_number: number, infos: Vec::new(), instances: Vec::new(), override_hooks: Vec::new() }
    });
    (solids, scenery)
}

fn span((index, stations): (usize, Vec<Station>)) -> Mesh {
    let middle = stations[stations.len() / 2];
    let mut mesh = Mesh::new(format!("CARBON_BRIDGE_{index:02}"), middle.position);
    let lane = HALF_WIDTH / LANES.len() as f32;
    for (at, textures) in LANES.iter().enumerate() {
        let (near, far) = (at as f32 * lane, (at + 1) as f32 * lane);
        let right = Face { from: [near, 0.0], to: [far, 0.0], u: [0.0, 1.0], color: LIT };
        let left = Face { from: [-far, 0.0], to: [-near, 0.0], u: [1.0, 0.0], color: LIT };
        extrude(&mut mesh, &stations, &[left, right]);
        mesh.material(NORMAL_MAPPED, *textures);
    }
    extrude(&mut mesh, &stations, &concrete());
    // The first span ends in the ground of Rockport's road and the last on Palmont's.
    if stations.first().is_some_and(|s| s.along > SPAN / 2.0)
        && stations.last().is_some_and(|s| s.along < path::LENGTH - SPAN)
    {
        pier(&mut mesh, middle);
    }
    mesh.material(NORMAL_MAPPED, CONCRETE);
    mesh
}

/// The parapets, the sides and the underside.
fn concrete() -> Vec<Face> {
    let (inner, outer, top) = (HALF_WIDTH, HALF_WIDTH + PARAPET[0], PARAPET[1]);
    let face = |from, to, u, color| Face { from, to, u, color };
    vec![
        face([-outer, top], [-inner, top], [0.1, 0.2], LIT),
        face([-inner, top], [-inner, 0.0], [0.2, 0.7], LIT),
        face([inner, 0.0], [inner, top], [0.7, 0.2], LIT),
        face([inner, top], [outer, top], [0.2, 0.1], LIT),
        face([outer, top], [outer, -DEPTH], [0.1, 0.9], LIT),
        face([outer, -DEPTH], [-outer, -DEPTH], [0.2, 0.9], SHADED),
        face([-outer, -DEPTH], [-outer, top], [0.9, 0.1], LIT),
    ]
}

fn extrude(mesh: &mut Mesh, stations: &[Station], faces: &[Face]) {
    for face in faces {
        for pair in stations.windows(2) {
            let corner = |s: &Station, edge: [f32; 2]| s.beside(edge[0], edge[1]);
            let corners = [
                corner(&pair[0], face.from),
                corner(&pair[0], face.to),
                corner(&pair[1], face.from),
                corner(&pair[1], face.to),
            ];
            let v = [0, 1].map(|i| pair[i].along / REPEAT);
            let uv = [[face.u[0], v[0]], [face.u[1], v[0]], [face.u[0], v[1]], [face.u[1], v[1]]];
            mesh.quad(corners, uv, face.color);
        }
    }
}

/// Two columns down to the bed of the sea.
fn pier(mesh: &mut Mesh, station: Station) {
    let (sin, cos) = station.heading.sin_cos();
    let top = station.position[2] - DEPTH;
    for side in [-COLUMN_AT, COLUMN_AT] {
        let corner = |right: f32, ahead: f32, z: f32| {
            let [x, y, _] = station.beside(side + right, 0.0);
            [x + cos * ahead, y + sin * ahead, z]
        };
        let [w, l] = COLUMN;
        let ring = [[w, -l], [w, l], [-w, l], [-w, -l]];
        for i in 0..ring.len() {
            let (a, b) = (ring[i], ring[(i + 1) % ring.len()]);
            let corners = [
                corner(a[0], a[1], SEA_BED),
                corner(b[0], b[1], SEA_BED),
                corner(a[0], a[1], top),
                corner(b[0], b[1], top),
            ];
            let v = (top - SEA_BED) / REPEAT;
            mesh.quad(corners, [[0.2, 0.0], [0.7, 0.0], [0.2, v], [0.7, v]], LIT);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::STEP;
    use super::*;

    #[test]
    fn the_deck_faces_up_and_every_index_has_its_vertex() {
        let (solids, scenery) = build(1);
        assert_eq!(solids.len(), scenery.instances.len());
        for solid in &solids[..super::spans().count()] {
            assert!(solid.indices.iter().all(|i| usize::from(*i) < solid.vertices.len()));
            for t in solid.indices[..solid.groups[2].first_index as usize].as_chunks::<3>().0 {
                let [a, b, c] =
                    [t[0], t[1], t[2]].map(|i| glam::Vec3::from_array(solid.vertices[usize::from(i)].position));
                assert!((b - a).cross(c - a).z > 0.0, "{}", solid.name);
                assert!(solid.vertices[usize::from(t[0])].normal[2] > 0.9);
            }
        }
    }

    #[test]
    fn neighbouring_spans_meet() {
        let ends: Vec<_> = spans().map(|(_, s)| (s[0].along, s[s.len() - 1].along)).collect();
        assert!(ends.windows(2).all(|w| w[0].1 == w[1].0));
        assert!(ends[0].0 <= 0.0 && (ends[ends.len() - 1].1 - path::LENGTH).abs() < 1e-3);
        assert!(spans().all(|(_, s)| s.windows(2).all(|w| w[1].along - w[0].along <= STEP + 0.01)));
    }
}
