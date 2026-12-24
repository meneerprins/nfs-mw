//! The bridge between the two cities (`docs/specs/carbon-world.md`, "The bridge"). It starts where Rockport's closed road
//! ends in the air, past the broken bridge, and ends on a corner of Palmont's streets. Neither game has it: its models,
//! collision, zone and road are made here.

mod clear;
mod cut;
mod ground;
mod join;
mod model;
mod open;
mod path;
mod shore;

use anyhow::Result;
use blackbox_collision::CollisionPack;
use blackbox_scenery::ScenerySection;
use blackbox_solid::Solid;
use blackbox_streaming::StreamingSection;

pub use clear::{clear, collision as clear_collision};
pub use join::{join, zone_number};
pub use open::open_road;

/// From the middle of the road to the foot of the parapet: three lanes, as wide as the road it continues.
const HALF_WIDTH: f32 = 10.5;
/// A span is a model and a collision instance; it is cut into steps of a straight line.
const SPAN: f32 = 60.0;
const STEP: f32 = 5.0;
/// How far the deck starts inside Rockport's road.
const OVERLAP: f32 = 1.0;

/// The spans with the places their steps begin and end at.
fn spans() -> impl Iterator<Item = (usize, Vec<path::Station>)> {
    let whole = path::LENGTH + OVERLAP;
    let count = (whole / SPAN).round() as usize;
    let steps = (SPAN / STEP).ceil() as usize + 1;
    let step = whole / (count * steps) as f32;
    let along = move |i: usize| match i == count * steps {
        true => path::LENGTH,
        false => i as f32 * step - OVERLAP,
    };
    (0..count).map(move |span| (span, (0..=steps).map(|i| path::at(along(span * steps + i))).collect()))
}

/// Everything the bridge's own section holds.
pub struct Bridge {
    pub section: StreamingSection,
    pub solids: Vec<Solid>,
    pub scenery: ScenerySection,
    pub collision: CollisionPack,
}

impl Bridge {
    /// The bridge as section `number`.
    pub fn build(number: i16) -> Result<Self> {
        let (solids, scenery) = model::build(number as u32);
        let middle = path::at(path::LENGTH / 2.0).position;
        let section = StreamingSection {
            name: "+BRIDGE".into(),
            number,
            file_type: 0,
            file_offset: 0,
            size: 0,
            compressed_size: 0,
            perm_size: 0,
            priority: 0,
            center: [middle[0], middle[1]],
            radius: path::LENGTH / 2.0,
            checksum: 0,
        };
        Ok(Self { section, solids, scenery, collision: ground::build(number as u32)? })
    }
}
