//! Listing the bridge in the tables of the joined world: its zone, the zones that see it, and the road over it.

use anyhow::{Context, Result};
use blackbox_roads::{RoadNetwork, RoadNode, RoadSegment, flags};
use blackbox_streaming::VisibleSections;
use blackbox_streaming::visible::{Boundary, DrivableSection, JOINED, Numbering};
use glam::Vec3;

use super::path;
use crate::world::carbon::place::to_physics;

/// How far to each side of the bridge its zone reaches, metres.
const ZONE_REACH: f32 = 120.0;
/// Zones of Rockport with a border this near to the bridge draw it. Palmont's all do, for the floor under them.
const SEEN_FROM: f32 = 1500.0;
/// The zones of Palmont this near to the end of the bridge add what they see to what the bridge's zone does.
const SEEN_BEYOND: f32 = 450.0;
/// The metres between the nodes of its road.
const NODES: f32 = 100.0;
/// How near a road's node has to be to an end of the bridge.
const ROAD_NEAR: [f32; 2] = [250.0, 80.0];

/// A zone number of the joined city's that nothing uses, nor its far section's: the bridge's zone. Its section has the far
/// number, as a tile does.
pub fn zone_number(visible: &VisibleSections, taken: impl Fn(i16) -> bool) -> Option<i16> {
    let numbering = visible.numbering();
    let used = |n: i16| taken(n) || visible.boundary(n).is_some() || visible.drivable(n).is_some();
    (JOINED + 101..JOINED + 2100)
        .rev()
        .filter(|&n| numbering.is_drivable(n) && Numbering::is_regular(n))
        .find(|&n| !used(n) && !used(numbering.far_of(n)))
}

/// Adds the bridge's zone `zone`, whose section is its far one, and the road over it.
pub fn join(visible: &mut VisibleSections, roads: Option<&mut RoadNetwork>, zone: i16) -> Result<()> {
    let section = visible.numbering().far_of(zone);
    let boundary = strip(zone);
    let ends = [0.0, path::LENGTH].map(|along| {
        let [x, y, _] = path::at(along).position;
        visible.closest_drivable([x, y], |_| true).map(|(d, _)| d.section)
    });
    let near: Vec<i16> = visible
        .drivable
        .iter()
        .map(|d| d.section)
        .filter(|&s| s >= JOINED || visible.boundary(s).is_some_and(|b| distance(b) < SEEN_FROM))
        .collect();
    // From the bridge both shores are in view, and Palmont's behind the first streets.
    let beyond = visible.drivable.iter().filter(|d| d.section >= JOINED).filter(|d| {
        let [x, y, _] = path::at(path::LENGTH).position;
        visible.boundary(d.section).is_some_and(|b| b.distance_outside([x, y]) < SEEN_BEYOND)
    });
    let mut seen: Vec<i16> = ends
        .iter()
        .flatten()
        .filter_map(|&s| visible.drivable(s))
        .chain(beyond)
        .flat_map(|d| d.visible.iter().copied())
        .collect();
    seen.push(section);
    seen.sort_unstable();
    seen.dedup();
    for drivable in visible.drivable.iter_mut().filter(|d| near.contains(&d.section)) {
        drivable.visible.push(section);
        drivable.visible.sort_unstable();
    }
    log::info!("Carbon: the bridge joins the zones {ends:?}; {} zones see it", near.len());
    visible.region.push(zone);
    // Last, so that a zone of either city that holds a place keeps it.
    visible.boundaries.push(boundary);
    visible.drivable.push(DrivableSection { section: zone, visible: seen });
    match roads {
        Some(net) => road(net),
        None => Ok(()),
    }
}

/// The strip of land and water the bridge crosses.
fn strip(zone: i16) -> Boundary {
    let count = 40;
    let side = |right: f32| {
        (0..=count).map(move |i| {
            let [x, y, _] = path::at(path::LENGTH * i as f32 / count as f32).beside(right, 0.0);
            [x, y]
        })
    };
    // Inside the first bend the border may not cross itself.
    let points: Vec<[f32; 2]> = side(-ZONE_REACH * 0.8).chain(side(ZONE_REACH).rev()).collect();
    let corner = |start: f32, pick: fn(f32, f32) -> f32| [0, 1].map(|i| points.iter().map(|p| p[i]).fold(start, pick));
    let [x, y, _] = path::at(path::LENGTH / 2.0).position;
    Boundary {
        section: zone,
        panorama: false,
        bbox_min: corner(f32::INFINITY, f32::min),
        bbox_max: corner(f32::NEG_INFINITY, f32::max),
        centre: [x, y],
        points,
    }
}

fn distance(boundary: &Boundary) -> f32 {
    (0..=30)
        .map(|i| {
            let [x, y, _] = path::at(path::LENGTH * i as f32 / 30.0).position;
            boundary.distance_outside([x, y])
        })
        .fold(f32::INFINITY, f32::min)
}

/// Links the road that ends at Rockport's side with the nearest one in Palmont. Its lanes are those of Rockport's.
fn road(net: &mut RoadNetwork) -> Result<()> {
    let start = nearest_node(net, 0.0, ROAD_NEAR[0]).context("no road ends where the bridge begins")?;
    let end = nearest_node(net, path::LENGTH + 20.0, ROAD_NEAR[1]).context("no road passes where the bridge ends")?;
    let profile = net.node(start).profile;
    let last =
        net.node(start).segments.first().map(|&s| net.segment(s).clone()).context("the road there has no end")?;
    // On along the road: out of its last segment, whichever way that is stored.
    let onward = if last.nodes[1] == start { -last.end_handle } else { -last.start_handle }.normalize_or_zero();
    let mirrored =
        [is_mirrored(net, start, onward), is_mirrored(net, end, Vec3::from_array(to_physics([-1.0, 0.0, 0.0])))];
    // Traffic as on the road it continues; cops always, so a chase finds room for its cops on the way across.
    let kept = match last.flags & flags::NO_TRAFFIC {
        0 => 0,
        _ => flags::NO_TRAFFIC | flags::COPS_XOR_TRAFFIC,
    };
    let count = (path::LENGTH / NODES).round() as usize;
    let first = u16::try_from(net.nodes.len()).context("too many road nodes")?;
    let direction = |along: f32| {
        let (a, b) = (path::at(along - 0.5).position, path::at(along + 0.5).position);
        (Vec3::from_array(to_physics(b)) - Vec3::from_array(to_physics(a))).normalize_or_zero()
    };
    let mut places = vec![(start, net.node(start).position, Some(onward))];
    for i in 0..count {
        // Palmont's node takes the place of the last one.
        let along = path::LENGTH * i as f32 / count as f32;
        let position = Vec3::from_array(to_physics(path::at(along).position));
        net.nodes.push(RoadNode { position, profile, segments: Vec::new() });
        places.push((first + i as u16, position, Some(direction(along))));
    }
    places.push((end, net.node(end).position, None));
    let segments = places.len() - 1;
    for (at, pair) in places.windows(2).enumerate() {
        let [(from, a, leaving), (to, b, arriving)] = [pair[0], pair[1]];
        let chord = b - a;
        let handle = |way: Option<Vec3>| way.map_or(chord / 3.0, |w| w * chord.length() / 3.0);
        let turned = |mirrored: bool, flag: u16| if mirrored { flag } else { 0 };
        let sides = turned(mirrored[0], flags::START_INVERTED)
            | turned(mirrored[usize::from(at + 1 == segments)], flags::END_INVERTED);
        let segment = RoadSegment {
            nodes: [from, to],
            length: chord.length(),
            road: None,
            flags: kept | flags::CURVED | sides,
            start_handle: handle(leaving),
            end_handle: -handle(arriving),
        };
        let index = u16::try_from(net.segments.len()).context("too many road segments")?;
        net.segments.push(segment);
        for node in [from, to] {
            net.nodes[usize::from(node)].segments.push(index);
        }
    }
    Ok(())
}

/// Whether the profile of `node` is stored for the way opposite to `way`: segments flag the ends where theirs is.
fn is_mirrored(net: &RoadNetwork, node: u16, way: Vec3) -> bool {
    let Some(segment) = net.node(node).segments.first().map(|&s| net.segment(s)) else { return false };
    let [a, b] = segment.nodes.map(|n| net.node(n).position);
    let flag = if segment.nodes[1] == node { flags::END_INVERTED } else { flags::START_INVERTED };
    let with_it = (b - a).dot(way) >= 0.0;
    segment.has(flag) == with_it
}

fn nearest_node(net: &RoadNetwork, along: f32, within: f32) -> Option<u16> {
    let place = Vec3::from_array(to_physics(path::at(along).position));
    let (index, distance) = net
        .nodes
        .iter()
        .enumerate()
        .map(|(i, node)| (i, node.position.distance(place)))
        .min_by(|a, b| a.1.total_cmp(&b.1))?;
    (distance < within).then_some(index as u16)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_zone_holds_the_whole_bridge() {
        let zone = strip(12_039);
        for i in 1..200 {
            let [x, y, _] = path::at(path::LENGTH * i as f32 / 200.0).position;
            assert!(zone.contains([x, y]), "{i}: {x} {y}");
        }
        assert!(!zone.contains([-6000.0, 900.0]) && !zone.contains([-1000.0, 2500.0]));
    }

    #[test]
    fn a_free_number_leaves_the_far_one_free_too() {
        let visible = VisibleSections {
            lod_offset: 40,
            region: Vec::new(),
            boundaries: Vec::new(),
            drivable: vec![DrivableSection { section: JOINED + 2039, visible: Vec::new() }],
            loading: Vec::new(),
        };
        assert_eq!(zone_number(&visible, |n| n == JOINED + 2078), Some(JOINED + 2037));
    }
}
