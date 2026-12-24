//! The line of the bridge: from the end of Rockport's closed road, round to the west and down to the corner of Palmont that
//! lies nearest. Map space (x, y, height), metres; headings anticlockwise from +x.

use std::f32::consts::PI;

/// Where Rockport's road ends in the air, and which way it points there.
const START: [f32; 2] = [-1438.75, 2722.4];
const START_HEADING: f32 = 48.3 * PI / 180.0;
/// Where the deck runs out on Palmont's road, which leads on due west.
const END: [f32; 2] = [-3620.0, 1381.0];
const HEIGHTS: [f32; 2] = [210.76, 81.83];
/// The slope at each end: over the start it eases from that of the road there.
const SLOPES: [f32; 2] = [-0.05, -0.065];
const ROAD_SLOPE: f32 = -0.12;
const EASE: f32 = 60.0;
/// The left-hand bend at the start and the right-hand one at the end.
const RADII: [f32; 2] = [120.0, 500.0];
/// The straight between the bends touches both circles: its heading and length follow from the numbers above.
const STRAIGHT_HEADING: f32 = 219.51007 * PI / 180.0;
const STRAIGHT: f32 = 2199.835;

/// A place on the line.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Station {
    /// Metres from the start.
    pub along: f32,
    pub position: [f32; 3],
    pub heading: f32,
}

impl Station {
    /// The place `right` metres to the right and `up` metres above.
    pub fn beside(&self, right: f32, up: f32) -> [f32; 3] {
        let (sin, cos) = self.heading.sin_cos();
        let [x, y, z] = self.position;
        [x + sin * right, y - cos * right, z + up]
    }
}

const BENDS: [f32; 2] = [RADII[0] * (STRAIGHT_HEADING - START_HEADING), RADII[1] * (STRAIGHT_HEADING - PI)];
pub const LENGTH: f32 = BENDS[0] + STRAIGHT + BENDS[1];

pub fn at(along: f32) -> Station {
    let (flat, heading) = flat(along);
    Station { along, position: [flat[0], flat[1], height(along)], heading }
}

fn flat(along: f32) -> ([f32; 2], f32) {
    let left = |heading: f32, by: f32| [-heading.sin() * by, heading.cos() * by];
    let add = |a: [f32; 2], b: [f32; 2]| [a[0] + b[0], a[1] + b[1]];
    let take = |a: [f32; 2], b: [f32; 2]| [a[0] - b[0], a[1] - b[1]];
    if along < 0.0 {
        return (add(START, [START_HEADING.cos() * along, START_HEADING.sin() * along]), START_HEADING);
    }
    if along < BENDS[0] {
        let heading = START_HEADING + along / RADII[0];
        let centre = add(START, left(START_HEADING, RADII[0]));
        return (take(centre, left(heading, RADII[0])), heading);
    }
    let rest = LENGTH - along;
    if rest < 0.0 {
        return ([END[0] + rest, END[1]], PI);
    }
    let bend = |heading: f32| add(take(END, left(PI, RADII[1])), left(heading, RADII[1]));
    if rest < BENDS[1] {
        let heading = PI + rest / RADII[1];
        return (bend(heading), heading);
    }
    let back = rest - BENDS[1];
    let end = bend(STRAIGHT_HEADING);
    ([end[0] - STRAIGHT_HEADING.cos() * back, end[1] - STRAIGHT_HEADING.sin() * back], STRAIGHT_HEADING)
}

/// A cubic between the ends, with the first metres eased from the slope of the road it continues.
fn height(along: f32) -> f32 {
    if along < 0.0 {
        return HEIGHTS[0] + eased(0.0) + ROAD_SLOPE * along;
    }
    if along > LENGTH {
        return HEIGHTS[1] + SLOPES[1] * (along - LENGTH);
    }
    let t = along / LENGTH;
    let (t2, t3) = (t * t, t * t * t);
    (2.0 * t3 - 3.0 * t2 + 1.0) * (HEIGHTS[0])
        + (t3 - 2.0 * t2 + t) * LENGTH * SLOPES[0]
        + (3.0 * t2 - 2.0 * t3) * HEIGHTS[1]
        + (t3 - t2) * LENGTH * SLOPES[1]
        + eased(along)
        - eased(EASE) * (3.0 * t2 - 2.0 * t3)
}

/// How far the steeper start has taken the deck below the cubic after `along` metres.
fn eased(along: f32) -> f32 {
    let along = along.min(EASE);
    (ROAD_SLOPE - SLOPES[0]) * (along - along * along / (2.0 * EASE))
}

/// The nearest place on the line to a point, looked for every metre from `from` on, and how far to the right of it the
/// point lies.
pub fn nearest(from: f32, p: [f32; 2]) -> (Station, f32) {
    let steps = (LENGTH - from).ceil() as usize;
    let distance = |s: &Station| (s.position[0] - p[0]).powi(2) + (s.position[1] - p[1]).powi(2);
    let best = (0..=steps)
        .map(|i| at((from + i as f32).min(LENGTH)))
        .min_by(|a, b| distance(a).total_cmp(&distance(b)))
        .unwrap_or_else(|| at(LENGTH));
    let (sin, cos) = best.heading.sin_cos();
    let right = (p[0] - best.position[0]) * sin - (p[1] - best.position[1]) * cos;
    (best, right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_line_has_no_breaks() {
        let mut last = at(-2.0);
        for step in -19..(LENGTH as i32 * 10 + 20) {
            let next = at(step as f32 / 10.0);
            let gap: f32 = (0..3).map(|i| (next.position[i] - last.position[i]).powi(2)).sum::<f32>().sqrt();
            assert!((0.05..0.15).contains(&gap), "{last:?} {next:?}");
            assert!((next.heading - last.heading).abs() < 0.002, "{last:?} {next:?}");
            last = next;
        }
    }

    #[test]
    fn the_line_runs_from_one_road_to_the_other() {
        let (start, end) = (at(0.0), at(LENGTH));
        assert!((start.position[0] - START[0]).abs() < 0.01 && (start.position[2] - HEIGHTS[0]).abs() < 0.01);
        assert!((end.position[1] - END[1]).abs() < 0.01 && (end.position[2] - HEIGHTS[1]).abs() < 0.05, "{end:?}");
        assert!((end.position[2] - at(LENGTH - 1.0).position[2] - SLOPES[1]).abs() < 0.01);
    }

    #[test]
    fn a_point_beside_the_line_is_found_again() {
        let station = at(700.0);
        let p = station.beside(7.0, 0.0);
        let (found, right) = nearest(0.0, [p[0], p[1]]);
        assert!((found.along - 700.0).abs() < 1.0 && (right - 7.0).abs() < 0.1, "{found:?} {right}");
    }
}
