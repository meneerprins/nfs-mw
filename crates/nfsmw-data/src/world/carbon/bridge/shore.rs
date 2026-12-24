//! What lies under and beside the bridge where neither city has anything: the sea, and the hillside below the park that
//! Palmont ends in there. Its trees hide the open edge from the streets, not from the bridge.

use super::mesh::Mesh;
use crate::world::carbon::model::WATER;

/// The low and high corner of the water.
const SEA: [[f32; 2]; 2] = [[-4400.0, -4000.0], [-300.0, 6000.0]];
const LEVEL: f32 = -0.5;
const TILES: usize = 24;
/// The metres a repeat of the waves takes, and how dark they are from up there.
const WAVES: f32 = 230.0;
const DEEP: [u8; 4] = [24, 18, 13, 255];

/// A dark floor under the sea and all of Palmont. Its water lets light through and there are gaps between its shores: with
/// nothing below, the sky under the horizon shows there, which is bright orange at night.
const BED: [[f32; 2]; 2] = [[-10_500.0, -4000.0], [-300.0, 6000.0]];
const BED_LEVEL: f32 = -12.0;
const BED_LIT: [u8; 4] = [12, 11, 9, 255];
const BED_REPEAT: f32 = 90.0;

/// The edge of the park from south to north and round to the west, and which way the ground falls there.
const EDGE: [[f32; 4]; 9] = [
    [-3395.0, 880.0, 1.0, 0.0],
    [-3418.0, 1060.0, 1.0, 0.1],
    [-3480.0, 1140.0, 0.9, 0.45],
    [-3540.0, 1180.0, 1.0, 0.2],
    [-3552.0, 1290.0, 1.0, 0.0],
    [-3555.0, 1390.0, 1.0, 0.15],
    [-3590.0, 1412.0, 0.5, 0.87],
    [-3650.0, 1412.0, 0.0, 1.0],
    [-3780.0, 1412.0, 0.0, 1.0],
];
/// How the ground falls: metres from the edge, and the height. It starts under the park's own ground.
const FALL: [[f32; 2]; 6] = [[-12.0, 82.5], [0.0, 81.5], [20.0, 77.0], [60.0, 65.0], [100.0, 35.0], [150.0, -6.0]];
const GRASS: &str = "TRN_GRASS_CLEANCUT_01_NG_D";
const GRASS_LIT: [u8; 4] = [70, 74, 70, 255];
const GRASS_REPEAT: f32 = 14.0;
/// The parts a stretch of the edge is cut into.
const PARTS: usize = 4;

pub fn sea() -> Mesh {
    let mut mesh = plane("CARBON_BRIDGE_SEA", SEA, LEVEL, WAVES, DEEP);
    mesh.material(0, [WATER; 2]);
    mesh
}

pub fn bed() -> Mesh {
    let mut mesh = plane("CARBON_BRIDGE_BED", BED, BED_LEVEL, BED_REPEAT, BED_LIT);
    mesh.material(0, [GRASS; 2]);
    mesh
}

fn plane(name: &str, [low, high]: [[f32; 2]; 2], level: f32, repeat: f32, color: [u8; 4]) -> Mesh {
    let at = |i: usize, axis: usize| low[axis] + (high[axis] - low[axis]) * i as f32 / TILES as f32;
    let mut mesh = Mesh::new(name.into(), [at(TILES / 2, 0), at(TILES / 2, 1), level]);
    for (i, j) in (0..TILES).flat_map(|i| (0..TILES).map(move |j| (i, j))) {
        let corners = [[i, j], [i + 1, j], [i, j + 1], [i + 1, j + 1]].map(|[i, j]| [at(i, 0), at(j, 1), level]);
        mesh.quad(corners, corners.map(|[x, y, _]| [x / repeat, y / repeat]), color);
    }
    mesh
}

pub fn bank() -> Mesh {
    let count = (EDGE.len() - 1) * PARTS;
    let edge = |i: usize| {
        let (at, part) = ((i / PARTS).min(EDGE.len() - 2), i);
        let t = (part - at * PARTS) as f32 / PARTS as f32;
        [0, 1, 2, 3].map(|k| EDGE[at][k] + (EDGE[at + 1][k] - EDGE[at][k]) * t)
    };
    let place = |i: usize, [out, height]: [f32; 2]| {
        let [x, y, dx, dy] = edge(i);
        [x + dx * out, y + dy * out, height]
    };
    let mut mesh = Mesh::new("CARBON_BRIDGE_BANK".into(), [-3500.0, 1250.0, 40.0]);
    for (i, fall) in (0..count).flat_map(|i| FALL.windows(2).map(move |fall| (i, fall))) {
        let corners = [place(i, fall[0]), place(i, fall[1]), place(i + 1, fall[0]), place(i + 1, fall[1])];
        mesh.quad(corners, corners.map(|[x, y, z]| [(x + z) / GRASS_REPEAT, y / GRASS_REPEAT]), GRASS_LIT);
    }
    mesh.material(0, [GRASS; 2]);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::carbon::bridge::bridge;

    #[test]
    fn the_bank_stays_under_the_bridge() {
        for step in 0..100 {
            let [x, y, z] = bridge().line.at(bridge().line.length - step as f32 * 3.0).position;
            let out = EDGE[5];
            let away = (x - out[0]) * out[2] + (y - out[1]) * out[3];
            let bank = FALL.windows(2).find(|f| (f[0][0]..f[1][0]).contains(&away));
            let Some([from, to]) = bank else { continue };
            let height = from[1] + (to[1] - from[1]) * (away - from[0]) / (to[0] - from[0]);
            assert!(height < z - 1.8, "{x} {y}: {height} under {z}");
        }
    }
}
