//! Making room for the roads made here: what stands in their way goes, the ground is pressed down under a deck in the open,
//! and it is opened where a tunnel runs through it.

use std::collections::HashMap;

use blackbox_collision::{CollisionPack, Instance, VERT_SCALE};
use blackbox_solid::Solid;

use super::cut::subdivide;
use super::way::{self, Kind, UNDER};
use crate::world::SectionData;
use crate::world::carbon::place::{HIDDEN, to_map};

/// How the names of the ground's models begin: roads, their edges and the land beside them. The rest stands on it.
const GROUND: [&str; 6] = ["RD_", "TD_", "TN_", "TRN_", "SHD_", "PAN_"];
/// What is named like the ground but stands on it, many times over from one model.
const STANDING: &str = "TN_HighwayBarrier";
/// The roads of both games among the ground, with the shadows and the lines drawn on them.
const ROAD: [&str; 5] = ["RD_", "TRN_CT_Road", "SHD_CT_Road", "TN_CTDriftE_Skidmark", "TRN_CT_Skid"];
/// How far a road that is there may lie from the deck that slides under it, metres.
const SAME: f32 = 0.6;

/// Clears what stands in the way in a section, in this world's places. Its collision is [`collision`]'s.
pub fn clear(data: &mut SectionData) {
    scenery(data);
    data.spawners.retain(|s| !stands_in_the_way(to_map(s.position)));
}

fn stands_in_the_way(p: [f32; 3]) -> bool {
    way::at([p[0], p[1]]).is_some_and(|way| p[2] < way.top && (way.kind != Kind::Bored || p[2] > way.deck - UNDER))
}

fn scenery(data: &mut SectionData) {
    let mut solids: HashMap<u32, usize> = HashMap::new();
    for (at, solid) in data.solids.iter().enumerate() {
        solids.entry(solid.name_hash).or_insert(at);
    }
    for section in &mut data.scenery {
        for instance in &mut section.instances {
            let flat = |p: [f32; 3]| [p[0], p[1]];
            if !way::near(flat(instance.bbox_min), flat(instance.bbox_max)) {
                continue;
            }
            let Some(info) = section.infos.get(instance.info_index as usize) else { continue };
            let ground = GROUND.iter().any(|start| info.name.starts_with(start));
            if !ground || info.name.starts_with(STANDING) {
                if box_in_the_way(instance.bbox_min, instance.bbox_max) {
                    instance.exclude_flags |= HIDDEN;
                }
                continue;
            }
            let columns = instance.matrix_columns();
            let road = ROAD.iter().any(|start| info.name.starts_with(start));
            for at in info.solid_keys.iter().filter_map(|key| solids.get(key)) {
                open(&mut data.solids[*at], &glam::Mat4::from_cols_array_2d(&columns), road);
            }
        }
    }
}

/// Whether a box has a corner, the middle of a side or its centre in the way.
fn box_in_the_way(low: [f32; 3], high: [f32; 3]) -> bool {
    let across = |i: usize, step: usize| low[i] + (high[i] - low[i]) * step as f32 / 2.0;
    (0..9).any(|n| {
        let p = [across(0, n % 3), across(1, n / 3)];
        way::at(p).is_some_and(|way| low[2] < way.top && high[2] > way.deck - UNDER)
    })
}

/// Presses the ground `solid`, cut finely there, down under the deck, and takes out the triangles that still cut through the
/// way.
fn open(solid: &mut Solid, to_world: &glam::Mat4, road: bool) {
    let to_local = to_world.inverse();
    subdivide(solid, |p| to_world.transform_point3(p.into()).to_array());
    let mut points: Vec<_> = solid.vertices.iter().map(|v| to_world.transform_point3(v.position.into())).collect();
    for (point, vertex) in points.iter_mut().zip(&mut solid.vertices) {
        let Some(way) = way::at([point.x, point.y]).filter(|way| way.kind != Kind::Bored) else { continue };
        if stays(way, *point, road) || !(way.deck - UNDER..way.top).contains(&point.z) {
            continue;
        }
        point.z = way.deck - UNDER;
        vertex.position = to_local.transform_point3(*point).to_array();
    }
    for group in &solid.groups {
        let range = group.first_index as usize..(group.first_index + group.num_indices) as usize;
        let Some(indices) = solid.indices.get_mut(range) else { continue };
        for triangle in indices.as_chunks_mut::<3>().0 {
            let corner = |i: usize| points.get(usize::from(triangle[i]) + group.base_vertex as usize).copied();
            let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else { continue };
            if cuts([a, b, c], road) {
                triangle[1] = triangle[0];
                triangle[2] = triangle[0];
            }
        }
    }
}

/// Whether a point of the ground is on a road that is there, which the deck lies on or slides under.
fn stays(way: way::Way, p: glam::Vec3, road: bool) -> bool {
    way.kind == Kind::On || road && way.kind == Kind::Beside && (p.z - way.deck).abs() < SAME
}

/// Whether a triangle rises through the deck between its corners.
fn cuts(corners: [glam::Vec3; 3], road: bool) -> bool {
    const PARTS: usize = 12;
    let [a, b, c] = corners;
    (0..=PARTS).flat_map(|i| (0..=PARTS - i).map(move |j| (i, j))).any(|(i, j)| {
        let (u, v) = (i as f32 / PARTS as f32, j as f32 / PARTS as f32);
        let p = a + (b - a) * u + (c - a) * v;
        // On the margin the ground may rise: that is the slope of the cutting.
        way::at([p.x, p.y])
            .is_some_and(|way| way.on_deck && (way.deck - 0.1..way.top).contains(&p.z) && !stays(way, p, road))
    })
}

/// Clears the way through what a car touches: the walls across it go, and the ground is pressed down like the one drawn.
/// True when anything was in the way.
pub fn collision(pack: &mut CollisionPack) -> bool {
    let mut any = false;
    for at in 0..pack.instances.len() {
        let instance = pack.instances[at].clone();
        let (centre, radius) = (to_map(instance.position()), instance.broad_radius());
        if !way::near([0, 1].map(|i| centre[i] - radius), [0, 1].map(|i| centre[i] + radius)) {
            continue;
        }
        let Some(old) = pack.articles.get(usize::from(instance.article)) else { continue };
        let mut article = old.clone();
        article.barriers.retain(|b| !wall_in_the_way(instance.to_world(b.p0), instance.to_world(b.p1)));
        let mut moved = article.barriers.len() != old.barriers.len();
        for strip in &mut article.strips {
            let mut deepest = 0.0f32;
            for i in 0..strip.verts.len() {
                let p = to_map(instance.to_world(strip.point(i)));
                let Some(over) = above_floor(&instance, p) else { continue };
                strip.verts[i].y = strip.verts[i].y.saturating_sub((over * VERT_SCALE).ceil().min(32_000.0) as i16);
                deepest = deepest.max(over);
            }
            strip.radius += deepest;
            moved |= deepest > 0.0;
        }
        if !moved {
            continue;
        }
        any = true;
        // An article of its own: other instances may share the old one.
        pack.instances[at].article = pack.articles.len() as u16;
        pack.articles.push(article);
    }
    any
}

/// How far a point of upright ground stands above the floor a road in the open needs.
fn above_floor(instance: &Instance, p: [f32; 3]) -> Option<f32> {
    let way = way::at([p[0], p[1]])?;
    let over = p[2] - (way.deck - UNDER);
    // A road the deck slides under is driven on: it stays.
    let pressed = match way.kind {
        Kind::Open => true,
        Kind::Beside => over > UNDER + SAME,
        Kind::On | Kind::Bored => false,
    };
    let in_the_way = !instance.needs_cross() && pressed && (0.0..way.top - way.deck).contains(&over);
    in_the_way.then_some(over)
}

fn wall_in_the_way(a: [f32; 3], b: [f32; 3]) -> bool {
    let (a, b) = (to_map(a), to_map(b));
    (0..=8).any(|i| {
        let t = i as f32 / 8.0;
        let p = [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
        // A wall along the very edge stays: the parapet stands there as well.
        way::at(p).is_some_and(|w| w.on_deck && a[2].min(b[2]) < w.deck + 2.0 && a[2].max(b[2]) > w.deck - 0.2)
    })
}
