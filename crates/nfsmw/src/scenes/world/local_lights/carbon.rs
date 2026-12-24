//! The lamps of Carbon's city (`docs/specs/carbon-props.md`), as this game's city fixtures. Carbon marks the head of
//! each street and park lamp with a position marker of its own type and draws lamp glass with a few `OBJ_LIGHT_`
//! textures; its lit windows and signs carry [`GLOWS_AT_NIGHT`]. Rockport's models are not touched here.

use blackbox_hash::bstring_hash;
use blackbox_solid::Solid;
use glam::Vec3;
use nfsmw_data::world::carbon::GLOWS_AT_NIGHT;

use super::Fixture;
use super::city::{self, Style};
use super::fixtures::group_indices;

/// The marker type Carbon gives the head of a lamp; this game's types end at 5.
const LAMP: i32 = 6;
/// The textures of Carbon's lamp glass.
const GLASS: [&str; 6] = [
    "OBJ_LIGHT_TALLSPOTS_01_D",
    "OBJ_LIGHT_CIRCULAR_01_D",
    "OBJ_LIGHT_MULTI_01_D",
    "OBJ_LIGHT_TUNNEL_01_D",
    "OBJ_LIGHTSTREET_01_D",
    "OBJ_LIGHT_RECTANGLE_01_D",
];
/// A lamp head this high lights the road; a lower one is a park or path lamp.
const STREET: f32 = 6.0;
/// Glass this low is a bollard or a wall lamp: a short pool.
const LOW: f32 = 2.5;
/// How far a lamp's glass may lie from its marker.
const NEAR: f32 = 1.5;
/// How far a marker may lie outside its model; one of Carbon's lies 4.6 km away.
const STRAY: f32 = 10.0;

/// Carbon's models have a lower-case letter after the kind (`XOs_`, `XOu_`, `XBu_`); Rockport's have none (`XO_`).
pub(super) fn is_carbons(name: &str) -> bool {
    let bytes = name.as_bytes();
    bytes.len() > 4 && bytes[0] == b'X' && matches!(bytes[2], b'S' | b'U' | b's' | b'u') && bytes[3] == b'_'
}

/// The fixtures of Carbon's model `solid`, named `name` in upper case; `None` for a model of Rockport's.
pub(super) fn fixtures(name: &str, solid: &Solid) -> Option<Vec<Fixture>> {
    if !is_carbons(name) {
        return None;
    }
    let mut lights = lights(&lamps(solid), &glass(solid));
    if solid.groups.iter().any(|g| g.flags & GLOWS_AT_NIGHT != 0) {
        lights.extend(glow(solid));
    }
    Some(lights)
}

/// The heads of the lamps, in model space without the pivot.
fn lamps(solid: &Solid) -> Vec<Vec3> {
    let pivot = Vec3::from_slice(&solid.transform[12..15]);
    let low = Vec3::from_array(solid.bounds_min) - Vec3::splat(STRAY);
    let high = Vec3::from_array(solid.bounds_max) + Vec3::splat(STRAY);
    let near = |p: &Vec3| p.is_finite() && p.cmpge(low).all() && p.cmple(high).all();
    solid
        .markers
        .iter()
        .filter(|m| m.int_param == LAMP)
        .map(|m| Vec3::from_array(m.translation()) - pivot)
        .filter(near)
        .collect()
}

/// The corners of the triangles of each group of lamp glass.
fn glass(solid: &Solid) -> Vec<Vec<Vec3>> {
    let textures: Vec<u32> = GLASS.iter().map(|name| bstring_hash(name)).collect();
    let mut panes = Vec::new();
    for group in &solid.groups {
        if !group.diffuse_texture(solid).is_some_and(|t| textures.contains(&t)) {
            continue;
        }
        let Some(indices) = group_indices(solid, group) else { continue };
        let base = group.base_vertex as usize;
        let points: Option<Vec<Vec3>> = indices
            .iter()
            .map(|&i| solid.vertices.get(base + usize::from(i)).map(|v| Vec3::from_array(v.position)))
            .collect();
        if let Some(points) = points.filter(|p| !p.is_empty() && p.len() % 3 == 0) {
            panes.push(points);
        }
    }
    panes
}

fn centre(points: &[Vec3]) -> Vec3 {
    let low = points.iter().copied().fold(Vec3::INFINITY, Vec3::min);
    let high = points.iter().copied().fold(Vec3::NEG_INFINITY, Vec3::max);
    (low + high) * 0.5
}

/// A light for each lamp head, shaped by the glass beside it; without heads, one for each piece of glass.
fn lights(lamps: &[Vec3], glass: &[Vec<Vec3>]) -> Vec<Fixture> {
    if lamps.is_empty() {
        return glass.iter().filter_map(|pane| low_lamp(pane.clone())).collect();
    }
    lamps
        .iter()
        .filter_map(|&at| {
            let style = match at.z >= STREET {
                true => Style::Road,
                false => Style::Globe,
            };
            match glass.iter().find(|pane| centre(pane).distance(at) < NEAR) {
                Some(pane) => city::source(style, pane.clone()),
                None => bare(style, at),
            }
        })
        .collect()
}

/// A lamp whose glass this game cannot pick out: the light hangs just under the marker.
fn bare(style: Style, at: Vec3) -> Option<Fixture> {
    let mut lamp = city::source(style, vec![at - Vec3::splat(0.15), at + Vec3::splat(0.15)])?;
    lamp.lens = None;
    Some(lamp)
}

fn low_lamp(pane: Vec<Vec3>) -> Option<Fixture> {
    let top = pane.iter().map(|p| p.z).fold(f32::NEG_INFINITY, f32::max);
    let style = match top < LOW {
        true => Style::Shelter,
        false => Style::Globe,
    };
    city::source(style, pane)
}

/// No light, only what makes the placement's lit windows and signs glow at night.
fn glow(solid: &Solid) -> Option<Fixture> {
    let middle = (Vec3::from_array(solid.bounds_min) + Vec3::from_array(solid.bounds_max)) * 0.5;
    city::source(Style::Sign, vec![middle])
}

/// Whether a group of Carbon's model `name` glows at night.
pub(in crate::scenes::world) fn glows(name: &str, group: &blackbox_solid::ShadingGroup) -> bool {
    is_carbons(name) && group.flags & GLOWS_AT_NIGHT != 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pane(centre: Vec3) -> Vec<Vec3> {
        vec![
            centre + Vec3::new(-0.2, -0.2, 0.0),
            centre + Vec3::new(0.2, -0.2, 0.0),
            centre + Vec3::new(0.0, 0.2, 0.05),
        ]
    }

    #[test]
    fn only_carbons_models_are_read_here() {
        assert!(is_carbons("XOS_STREETLIGHTD_1B_00") && is_carbons("XBU_SKYLIGHTA_1B_00"));
        assert!(!is_carbons("XO_STREETLIGHTD_1B_00") && !is_carbons("XS_SPEED35_1B_00") && !is_carbons("TRN_X"));
    }

    #[test]
    fn a_tall_lamp_lights_the_road_from_its_glass() {
        let head = Vec3::new(0.0, -6.05, 12.9);
        let lights = lights(&[head], &[pane(Vec3::new(0.0, -6.0, 13.0)), pane(Vec3::new(0.0, 0.0, 1.0))]);
        assert_eq!(lights.len(), 1);
        let lamp = &lights[0];
        assert_eq!(lamp.style, Style::Road);
        assert!(lamp.street && lamp.lens.is_some() && lamp.direction == Vec3::NEG_Z);
        assert!(lamp.position.distance(head) < 0.5, "{:?}", lamp.position);
    }

    #[test]
    fn a_park_lamp_without_glass_hangs_under_its_marker() {
        let lights = lights(&[Vec3::new(0.0, 0.0, 4.5)], &[]);
        assert_eq!(lights.len(), 1);
        assert_eq!(lights[0].style, Style::Globe);
        assert!(lights[0].lens.is_none() && lights[0].position.z < 4.5);
    }

    #[test]
    fn glass_without_a_marker_is_a_low_lamp() {
        let lights = lights(&[], &[pane(Vec3::new(0.0, 0.0, 0.9)), pane(Vec3::new(0.0, 0.0, 4.0))]);
        assert_eq!(lights.iter().map(|l| l.style).collect::<Vec<_>>(), [Style::Shelter, Style::Globe]);
    }
}
