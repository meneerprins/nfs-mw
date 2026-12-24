//! What lies under and beside the bridge where neither city has anything: the sea, the hillside below the park that Palmont
//! ends in there, and the west side of the canyon's last hill. The streets and the canyon road show neither open edge, the
//! bridge shows both.

use super::mesh::Mesh;
use super::model::NORMAL_MAPPED;

/// The water of Carbon's own distant ocean. Its nearer water lets light through and needs a shore below it.
const WATER: &str = "PAN_OCEANWATER_04_D";

/// The low and high corner of the water.
const SEA: [[f32; 2]; 2] = [[-4400.0, -4000.0], [-300.0, 6000.0]];
const LEVEL: f32 = -0.5;
const TILES: usize = 24;
/// The metres a repeat of the waves takes, and their light, as Carbon's ocean has it here.
const WAVES: f32 = 230.0;
const SEA_LIT: [u8; 4] = [64, 58, 52, 255];

/// A dark floor under the sea and all of Palmont. Its water lets light through and there are gaps between its shores: with
/// nothing below, the sky under the horizon shows there, which is bright orange at night.
const BED: [[f32; 2]; 2] = [[-10_500.0, -4000.0], [-300.0, 6000.0]];
const BED_LEVEL: f32 = -12.0;
const BED_LIT: [u8; 4] = [30, 26, 22, 255];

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

/// The open west edge of the canyon's hill from north to south with its height, and which way the ground falls there.
const HILL: [[f32; 5]; 15] = [
    [-2060.0, 1960.0, 392.0, 0.35, 0.94],
    [-2069.6, 1904.5, 380.6, 0.7, 0.7],
    [-2069.4, 1853.3, 371.3, 0.9, 0.4],
    [-2069.3, 1802.2, 366.4, 1.0, 0.2],
    [-2069.1, 1751.0, 360.3, 1.0, 0.1],
    [-2068.9, 1699.8, 343.5, 1.0, 0.0],
    [-2068.7, 1648.6, 304.0, 1.0, 0.0],
    [-2068.6, 1597.5, 242.1, 1.0, 0.0],
    [-2069.1, 1547.2, 176.0, 1.0, 0.0],
    [-2070.0, 1497.3, 122.1, 1.0, 0.0],
    [-2070.5, 1447.0, 79.8, 1.0, -0.1],
    [-2063.0, 1421.9, 62.7, 0.9, -0.3],
    [-2060.5, 1410.8, 51.9, 0.7, -0.7],
    [-2036.0, 1406.0, 51.0, 0.2, -1.0],
    [-2012.8, 1404.1, 50.0, 0.0, -1.0],
];
/// How the hill falls: the way out and the height, both as parts of the edge's height, and how much the way out differs
/// from one stretch to the next.
const SIDE: [[f32; 3]; 6] =
    [[0.0, 1.0, 0.0], [0.07, 0.84, 0.03], [0.2, 0.6, 0.07], [0.3, 0.36, 0.08], [0.46, 0.14, 0.1], [0.62, -0.05, 0.08]];
const ROCK: [&str; 2] = ["TRN_CLIFFA_DESERT_01_D", "TRN_CLIFFA_DESERT_01_N"];
const ROCK_LIT: [u8; 4] = [46, 46, 46, 255];
const ROCK_REPEAT: f32 = 75.0;

pub fn sea() -> Mesh {
    let mut mesh = plane("CARBON_BRIDGE_SEA", SEA, LEVEL, SEA_LIT);
    mesh.material(0, [WATER; 2]);
    mesh
}

pub fn bed() -> Mesh {
    let mut mesh = plane("CARBON_BRIDGE_BED", BED, BED_LEVEL, BED_LIT);
    mesh.material(0, [WATER; 2]);
    mesh
}

fn plane(name: &str, [low, high]: [[f32; 2]; 2], level: f32, color: [u8; 4]) -> Mesh {
    let at = |i: usize, axis: usize| low[axis] + (high[axis] - low[axis]) * i as f32 / TILES as f32;
    let mut mesh = Mesh::new(name.into(), [at(TILES / 2, 0), at(TILES / 2, 1), level]);
    for (i, j) in (0..TILES).flat_map(|i| (0..TILES).map(move |j| (i, j))) {
        let corners = [[i, j], [i + 1, j], [i, j + 1], [i + 1, j + 1]].map(|[i, j]| [at(i, 0), at(j, 1), level]);
        mesh.quad(corners, corners.map(|[x, y, _]| [x / WAVES, y / WAVES]), color);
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

pub fn flank() -> Mesh {
    let place = |i: usize, [out, height, differs]: [f32; 3]| {
        let [x, y, top, west, north] = HILL[i];
        let out = (out + differs * (i as f32 * 2.4).sin()) * top;
        [x - west * out, y + north * out, top * height]
    };
    let mut mesh = Mesh::new("CARBON_BRIDGE_FLANK".into(), [-2120.0, 1650.0, 150.0]);
    for (i, side) in (1..HILL.len()).flat_map(|i| SIDE.windows(2).map(move |side| (i, side))) {
        let corners = [place(i - 1, side[0]), place(i - 1, side[1]), place(i, side[0]), place(i, side[1])];
        let uv = |[x, y, z]: [f32; 3]| [(y + 0.3 * x) / ROCK_REPEAT, -z / ROCK_REPEAT];
        mesh.quad(corners, corners.map(uv), ROCK_LIT);
    }
    mesh.material(NORMAL_MAPPED, ROCK);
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
