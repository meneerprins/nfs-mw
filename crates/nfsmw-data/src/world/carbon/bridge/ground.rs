//! What a car touches on the bridge: the deck, and a wall along each parapet.

use anyhow::{Context, Result, ensure};
use blackbox_chunk::ChunkWriter;
use blackbox_collision::{
    BARRIER_TWO_SIDED, Barrier, CollisionPack, SoupOptions, SoupTriangle, read_collision_packs, write_soup_pack,
};

use super::path::Station;
use super::{HALF_WIDTH, spans};
use crate::world::carbon::place::to_physics;

/// How far the walls reach above and below the deck.
const WALL: [f32; 2] = [2.5, -1.0];

/// The collision of the whole bridge, as the pack of section `number`: an instance and an article for each span.
pub fn build(number: u32) -> Result<CollisionPack> {
    let mut whole = CollisionPack { section: number, instances: Vec::new(), articles: Vec::new(), objects: Vec::new() };
    for (_, stations) in spans() {
        let mut pack = span(number, &stations)?;
        for instance in &mut pack.instances {
            instance.article = whole.articles.len() as u16;
        }
        whole.instances.append(&mut pack.instances);
        whole.articles.append(&mut pack.articles);
    }
    Ok(whole)
}

fn span(number: u32, stations: &[Station]) -> Result<CollisionPack> {
    let surface = blackbox_attrib::vlt_hash("asphalt");
    let deck: Vec<_> = stations
        .windows(2)
        .flat_map(|pair| {
            let [a, b] = [0, 1].map(|i| to_physics(pair[i].beside(-HALF_WIDTH, 0.0)));
            let [c, d] = [0, 1].map(|i| to_physics(pair[i].beside(HALF_WIDTH, 0.0)));
            [[a, c, b], [c, d, b]].map(|points| SoupTriangle { points, surface })
        })
        .collect();
    let mut out = ChunkWriter::new();
    // One instance: the walls below are added to it.
    let options = SoupOptions { max_extent: f32::INFINITY, ..SoupOptions::default() };
    write_soup_pack(&mut out, number, &deck, &options).context("the deck of the bridge")?;
    let bytes = out.finish().context("the deck of the bridge")?;
    let mut packs = read_collision_packs(&bytes).context("the deck of the bridge")?;
    let mut pack = packs.pop().context("the deck of the bridge has no pack")?;
    ensure!(pack.instances.len() == 1 && pack.articles.len() == 1, "a span of the bridge was split");
    let instance = &mut pack.instances[0];
    for side in [-HALF_WIDTH, HALF_WIDTH] {
        pack.articles[0].barriers.extend(stations.windows(2).map(|pair| {
            let p0 = instance.to_local(to_physics(pair[0].beside(side, WALL[0])));
            let p1 = instance.to_local(to_physics(pair[1].beside(side, WALL[1])));
            let length = (p1[0] - p0[0]).hypot(p1[2] - p0[2]);
            Barrier { p0, p1, surface: 0, flags: BARRIER_TWO_SIDED, inv_xz_len: length.recip() }
        }));
    }
    instance.half_height += WALL[0];
    Ok(pack)
}

#[cfg(test)]
mod tests {
    use blackbox_collision::STRIP_UP_FACING;

    use super::*;

    #[test]
    fn every_span_has_its_deck_and_walls() {
        let pack = build(10_101).unwrap();
        assert_eq!(pack.instances.len(), spans().count());
        for (instance, (_, stations)) in pack.instances.iter().zip(spans()) {
            let article = &pack.articles[usize::from(instance.article)];
            assert_eq!(article.barriers.len(), 2 * (stations.len() - 1));
            assert!(article.strips.iter().all(|s| s.flags & STRIP_UP_FACING != 0));
            let edge = to_physics(stations[0].beside(-HALF_WIDTH, WALL[0]));
            let wall = instance.to_world(article.barriers[0].p0);
            assert!((0..3).all(|i| (edge[i] - wall[i]).abs() < 0.01), "{edge:?} {wall:?}");
        }
    }
}
