//! Where the roads made here run through what is there: the space each of them needs.

use std::ops::Range;
use std::sync::LazyLock;

use super::line::Station;
use super::road::Road;
use super::{bridge, exit, tunnel};

/// The metres beside the deck that are cleared too in the open, beside a road that is there, and in a tunnel.
const MARGIN: f32 = 2.5;
const CLOSE: f32 = 0.5;
const BORED: f32 = 0.4;
/// The depth under the deck the ground is pressed to.
pub const UNDER: f32 = 1.0;
/// Nothing this high above an open road is in the way.
const HEADROOM: f32 = 45.0;
/// The first and the last metres of the bridge that are over land, and the last ones that lie on Palmont's road.
const LAUNCH: f32 = 260.0;
const LANDING: f32 = 90.0;
const ON_ROAD: f32 = 27.0;
/// How long the bridge and the exit run beside the roads they leave and meet: the first metres of each, and the last of
/// the exit.
const LEAVING: [f32; 2] = [80.0, 30.0];
const MEETING: f32 = 60.0;
/// The last metres of the exit lie wholly under the canyon road and the cliff beside it.
const UNDER_ROAD: f32 = 20.0;
/// The metres between the places a stretch is known by.
const STEP: f32 = 1.0;

/// How a road meets the ground.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    /// In the open: nothing stays above the deck.
    Open,
    /// The same, but the deck slides under a road that is there, and that road stays as it is.
    Beside,
    /// The deck lies on a road that is there: the ground stays.
    On,
    /// Through the ground: what lies above the tunnel stays.
    Bored,
}

/// The part of a road that runs through what is there.
struct Stretch {
    road: &'static Road,
    stations: Vec<Station>,
    kind: Kind,
    margin: f32,
    /// Low and high corner.
    bounds: [[f32; 2]; 2],
}

/// What a road needs at a place.
#[derive(Debug, Clone, Copy)]
pub struct Way {
    /// The height of the deck.
    pub deck: f32,
    /// Everything under this height is in the way.
    pub top: f32,
    pub kind: Kind,
    /// Whether the place is on the deck, not on the margin beside it.
    pub on_deck: bool,
}

static STRETCHES: LazyLock<Vec<Stretch>> = LazyLock::new(|| {
    let (exit, bridge) = (exit(), bridge());
    let mut all = Vec::new();
    let mut add = |road: &'static Road, range: Range<f32>, kind: Kind, margin: f32| {
        let count = ((range.end - range.start) / STEP).ceil() as usize;
        let stations: Vec<_> = (0..=count)
            .map(|i| road.line.at(range.start + (range.end - range.start) * i as f32 / count as f32))
            .collect();
        let reach = road.halves[0].max(road.halves[1]) + margin;
        let corner = |start: f32, pick: fn(f32, f32) -> f32| {
            [0, 1].map(|i| stations.iter().map(|s| s.position[i]).fold(start, pick))
        };
        let (low, high) = (corner(f32::INFINITY, f32::min), corner(f32::NEG_INFINITY, f32::max));
        let bounds = [low.map(|v| v - reach), high.map(|v| v + reach)];
        all.push(Stretch { road, stations, kind, margin, bounds });
    };
    let (tunnel, end) = (&exit.tunnel, exit.line.length);
    add(exit, 0.0..LEAVING[1], Kind::Beside, 0.0);
    add(exit, LEAVING[1]..tunnel.start, Kind::Beside, MARGIN);
    add(exit, tunnel.clone(), Kind::Bored, BORED);
    add(exit, tunnel.end..end - MEETING, Kind::Beside, MARGIN);
    add(exit, end - MEETING..end - UNDER_ROAD, Kind::Beside, CLOSE);
    add(exit, end - UNDER_ROAD..end, Kind::On, CLOSE);
    add(bridge, 0.0..LEAVING[0], Kind::Beside, CLOSE);
    add(bridge, LEAVING[0]..LAUNCH, Kind::Beside, MARGIN);
    let end = bridge.line.length;
    add(bridge, end - LANDING..end - ON_ROAD, Kind::Open, MARGIN);
    add(bridge, end - ON_ROAD..end, Kind::On, MARGIN);
    all
});

/// What the roads made here need at `p`, if one of them passes there.
pub fn at(p: [f32; 2]) -> Option<Way> {
    STRETCHES.iter().find_map(|stretch| stretch.at(p))
}

/// Whether any of them may pass through a box.
pub fn near(low: [f32; 2], high: [f32; 2]) -> bool {
    STRETCHES.iter().any(|s| (0..2).all(|i| high[i] >= s.bounds[0][i] && low[i] <= s.bounds[1][i]))
}

impl Stretch {
    fn at(&self, p: [f32; 2]) -> Option<Way> {
        if (0..2).any(|i| p[i] < self.bounds[0][i] || p[i] > self.bounds[1][i]) {
            return None;
        }
        let distance = |s: &Station| (s.position[0] - p[0]).powi(2) + (s.position[1] - p[1]).powi(2);
        let nearest = self.stations.iter().min_by(|a, b| distance(a).total_cmp(&distance(b)))?;
        let (sin, cos) = nearest.heading.sin_cos();
        let by = [p[0] - nearest.position[0], p[1] - nearest.position[1]];
        let (right, onward) = (by[0] * sin - by[1] * cos, by[0] * cos + by[1] * sin);
        let half = self.road.half_width(nearest.along);
        if right.abs() >= half + self.margin || onward.abs() > STEP {
            return None;
        }
        let deck = nearest.position[2] + nearest.bank * right;
        let top = deck + if self.kind == Kind::Bored { tunnel::CEILING } else { HEADROOM };
        let on_deck = right.abs() < half - 0.3;
        Some(Way { deck, top, kind: self.kind, on_deck })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_is_as_wide_as_the_road_and_as_high_as_its_tunnel() {
        let road = exit();
        let station = road.line.at((road.tunnel.start + road.tunnel.end) / 2.0);
        let half = road.half_width(station.along);
        let place = |right: f32| {
            let [x, y, _] = station.beside(right, 0.0);
            at([x, y])
        };
        let way = place(0.0).unwrap();
        assert!(way.kind == Kind::Bored && way.on_deck && (way.deck - station.position[2]).abs() < 0.1);
        assert!(!place(half + 0.2).unwrap().on_deck);
        assert!(place(half + 4.0).is_none() && place(-half - 4.0).is_none());
    }

    #[test]
    fn the_bridge_over_the_sea_is_in_nothings_way() {
        let [x, y, _] = bridge().line.at(900.0).position;
        assert!(at([x, y]).is_none());
    }
}
