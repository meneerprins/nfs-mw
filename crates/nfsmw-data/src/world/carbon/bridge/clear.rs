//! Making room for the bridge where it comes down through the bank at the edge of Palmont: what stands in its way goes,
//! and the ground is pressed down under the deck.

use std::collections::HashMap;

use blackbox_collision::{CollisionPack, Instance, VERT_SCALE};
use blackbox_solid::Solid;

use super::cut::subdivide;
use super::{HALF_WIDTH, path};
use crate::world::SectionData;
use crate::world::carbon::place::{HIDDEN, to_map};

/// The part of the bridge that is over land, metres from its start.
const LANDING: f32 = 2770.0;
/// The metres beside the deck that are cleared too, and the depth under it the ground is pressed to.
const MARGIN: f32 = 2.5;
const UNDER: f32 = 1.0;
/// Nothing this high above the deck is in the way.
const HEADROOM: f32 = 12.0;
/// The box around the landing (low and high corner), to leave everything elsewhere alone.
const BOX: [[f32; 2]; 2] = [[-3640.0, 1350.0], [-3460.0, 1450.0]];
/// How the names of the ground's models begin: roads, their edges and the land beside them. The rest stands on it.
const GROUND: [&str; 3] = ["RD_", "TD_", "TN_"];
/// The road the bridge comes down on begins here; from here on the deck lies on it.
const ON_ROAD: f32 = 27.0;

/// The height of the deck over a point in the way of the bridge.
pub(super) fn deck(p: [f32; 2]) -> Option<f32> {
    if (0..2).any(|i| p[i] < BOX[0][i] || p[i] > BOX[1][i]) {
        return None;
    }
    let (station, right) = path::nearest(LANDING, p);
    let beside = right.abs() < HALF_WIDTH + MARGIN;
    let within = station.along < path::LENGTH;
    (beside && within).then_some(station.position[2])
}

/// Clears what stands in the way in a section that has been moved into this world. Its collision is [`collision`]'s.
pub fn clear(data: &mut SectionData) {
    scenery(data);
    data.spawners.retain(|s| !stands_in_the_way(to_map(s.position)));
}

fn stands_in_the_way(p: [f32; 3]) -> bool {
    deck([p[0], p[1]]).is_some_and(|z| p[2] < z + HEADROOM)
}

fn scenery(data: &mut SectionData) {
    let mut solids: HashMap<u32, usize> = HashMap::new();
    for (at, solid) in data.solids.iter().enumerate() {
        solids.entry(solid.name_hash).or_insert(at);
    }
    for section in &mut data.scenery {
        for instance in &mut section.instances {
            let apart = (0..2).any(|i| instance.bbox_max[i] < BOX[0][i] || instance.bbox_min[i] > BOX[1][i]);
            if apart {
                continue;
            }
            let Some(info) = section.infos.get(instance.info_index as usize) else { continue };
            if !GROUND.iter().any(|start| info.name.starts_with(start)) {
                if box_in_the_way(instance.bbox_min, instance.bbox_max) {
                    instance.exclude_flags |= HIDDEN;
                }
                continue;
            }
            let columns = instance.matrix_columns();
            for at in info.solid_keys.iter().filter_map(|key| solids.get(key)) {
                press(&mut data.solids[*at], &glam::Mat4::from_cols_array_2d(&columns));
            }
        }
    }
}

/// Whether a box has a corner, the middle of a side or its centre in the way.
fn box_in_the_way(low: [f32; 3], high: [f32; 3]) -> bool {
    let across = |i: usize, step: usize| low[i] + (high[i] - low[i]) * step as f32 / 2.0;
    (0..9).any(|n| {
        let p = [across(0, n % 3), across(1, n / 3)];
        deck(p).is_some_and(|z| low[2] < z + HEADROOM && high[2] > z - UNDER)
    })
}

/// Presses the ground `solid`, cut finely there, down under the deck, and takes out the triangles that still cut through it.
fn press(solid: &mut Solid, to_world: &glam::Mat4) {
    let to_local = to_world.inverse();
    subdivide(solid, |p| to_world.transform_point3(p.into()).to_array());
    let mut points: Vec<_> = solid.vertices.iter().map(|v| to_world.transform_point3(v.position.into())).collect();
    for (point, vertex) in points.iter_mut().zip(&mut solid.vertices) {
        let Some(z) = deck([point.x, point.y]).filter(|z| point.z > z - UNDER) else { continue };
        if on_road(point.x) {
            continue;
        }
        point.z = z - UNDER;
        vertex.position = to_local.transform_point3(*point).to_array();
    }
    for group in &solid.groups {
        let range = group.first_index as usize..(group.first_index + group.num_indices) as usize;
        let Some(indices) = solid.indices.get_mut(range) else { continue };
        for triangle in indices.as_chunks_mut::<3>().0 {
            let corner = |i: usize| points.get(usize::from(triangle[i]) + group.base_vertex as usize).copied();
            let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else { continue };
            if cuts([a, b, c]) {
                triangle[1] = triangle[0];
                triangle[2] = triangle[0];
            }
        }
    }
}

fn on_road(x: f32) -> bool {
    x < path::at(path::LENGTH).position[0] + ON_ROAD
}

/// Whether a triangle rises through the deck between its corners.
fn cuts(corners: [glam::Vec3; 3]) -> bool {
    const PARTS: usize = 12;
    let [a, b, c] = corners;
    (0..=PARTS).flat_map(|i| (0..=PARTS - i).map(move |j| (i, j))).any(|(i, j)| {
        let (u, v) = (i as f32 / PARTS as f32, j as f32 / PARTS as f32);
        let p = a + (b - a) * u + (c - a) * v;
        !on_road(p.x) && deck([p.x, p.y]).is_some_and(|z| (z - 0.1..z + HEADROOM).contains(&p.z))
    })
}

/// Clears the way through what a car touches: the walls across it go, and the ground is pressed down like the one drawn.
pub fn collision(pack: &mut CollisionPack) {
    let mut shared: HashMap<u16, usize> = HashMap::new();
    for instance in &pack.instances {
        *shared.entry(instance.article).or_default() += 1;
    }
    for at in 0..pack.instances.len() {
        let instance = pack.instances[at].clone();
        let (centre, radius) = (to_map(instance.position()), instance.broad_radius());
        if (0..2).any(|i| centre[i] + radius < BOX[0][i] || centre[i] - radius > BOX[1][i]) {
            continue;
        }
        let Some(article) = pack.articles.get(usize::from(instance.article)) else { continue };
        let mut article = article.clone();
        article.barriers.retain(|b| !wall_in_the_way(instance.to_world(b.p0), instance.to_world(b.p1)));
        for strip in &mut article.strips {
            for i in 0..strip.verts.len() {
                let p = to_map(instance.to_world(strip.point(i)));
                let Some(over) = above_floor(&instance, p) else { continue };
                strip.verts[i].y = strip.verts[i].y.saturating_sub((over * VERT_SCALE).ceil().min(32_000.0) as i16);
            }
            strip.radius += HEADROOM;
        }
        if shared.get(&instance.article) == Some(&1) {
            pack.articles[usize::from(instance.article)] = article;
            continue;
        }
        pack.instances[at].article = pack.articles.len() as u16;
        pack.articles.push(article);
    }
}

/// How far a point of upright ground stands above the floor the bridge needs.
fn above_floor(instance: &Instance, p: [f32; 3]) -> Option<f32> {
    if instance.needs_cross() || on_road(p[0]) {
        return None;
    }
    let over = p[2] - (deck([p[0], p[1]])? - UNDER);
    (0.0..HEADROOM).contains(&over).then_some(over)
}

fn wall_in_the_way(a: [f32; 3], b: [f32; 3]) -> bool {
    let (a, b) = (to_map(a), to_map(b));
    (0..=8).any(|i| {
        let t = i as f32 / 8.0;
        let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        // A wall along the very edge stays: the parapet stands there as well.
        let inside = path::nearest(LANDING, p).1.abs() < HALF_WIDTH - 0.3;
        inside && deck(p).is_some_and(|z| a[2].min(b[2]) < z + 2.0 && a[2].max(b[2]) > z - 0.2)
    })
}
