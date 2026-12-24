//! Opening the end of Rockport's closed road: a wall stands across it there, where the bridge goes on.

use blackbox_collision::CollisionPack;

use super::{HALF_WIDTH, path};
use crate::world::carbon::place::to_map;

/// How near to the line where the road ends a wall across it stands, metres.
const NEAR: f32 = 6.0;
/// The walls along the edges stay: the parapets go on from them.
const EDGE: f32 = 1.5;

/// Takes out the walls across the end of the road in a pack of Rockport's. True when there were any.
pub fn open_road(pack: &mut CollisionPack) -> bool {
    let start = path::at(0.0).position;
    let mut opened = false;
    for at in 0..pack.instances.len() {
        let instance = pack.instances[at].clone();
        let (centre, radius) = (to_map(instance.position()), instance.broad_radius());
        if (0..2).any(|i| (centre[i] - start[i]).abs() > radius + HALF_WIDTH) {
            continue;
        }
        let Some(article) = pack.articles.get(usize::from(instance.article)) else { continue };
        let mut article = article.clone();
        let before = article.barriers.len();
        article.barriers.retain(|b| !is_across(to_map(instance.to_world(b.p0)), to_map(instance.to_world(b.p1))));
        if article.barriers.len() == before {
            continue;
        }
        opened = true;
        // An article of its own: other instances may share the old one.
        pack.instances[at].article = pack.articles.len() as u16;
        pack.articles.push(article);
    }
    opened
}

/// Whether the middle of a wall is on the road, at its end.
fn is_across(a: [f32; 3], b: [f32; 3]) -> bool {
    let start = path::at(0.0);
    let (sin, cos) = start.heading.sin_cos();
    let [x, y] = [0, 1].map(|i| (a[i] + b[i]) / 2.0 - start.position[i]);
    let (onward, right) = (x * cos + y * sin, x * sin - y * cos);
    onward.abs() < NEAR && right.abs() < HALF_WIDTH - EDGE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wall_across_the_end_goes_and_the_ones_along_the_road_stay() {
        let (start, back) = (path::at(0.0), path::at(-5.0));
        let across = |from: f32, to: f32| is_across(start.beside(from, -1.0), start.beside(to, 60.0));
        assert!(across(-HALF_WIDTH, 0.0) && across(0.0, 3.5) && across(3.5, HALF_WIDTH));
        for side in [-HALF_WIDTH, HALF_WIDTH] {
            assert!(!is_across(start.beside(side, 0.0), back.beside(side, 0.0)));
        }
        assert!(!is_across(path::at(-30.0).beside(-HALF_WIDTH, 0.0), path::at(-30.0).beside(HALF_WIDTH, 0.0)));
    }
}
