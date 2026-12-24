//! What of Carbon's distant hills stands where the joined world has something else. The canyon's go round the whole canyon at
//! up to 8 km, so their western part would stand in the sea between the canyon and Palmont, and in Palmont itself; Palmont's
//! eastern ones stand across the bridge.

use blackbox_solid::Solid;

use super::part::Part;

/// How the names of the canyon's begin, and the shore the canyon road comes down to: what lies west of it goes.
const CANYON_HILLS: &str = "PAN_CTDRIFTE_TRN";
const WEST: f32 = -1900.0;
/// Palmont's, and the place (low and high corner) of the two ridges between it and the canyon.
const CITY_HILLS: &str = "PAN_MNTS_EAST";
const BETWEEN: [[f32; 2]; 2] = [[-2700.0, -1225.0], [-1500.0, 4000.0]];

/// Takes those hills out of a model of `part`. Another section than the one with the model may place it, so the names tell.
pub fn cut(solid: &mut Solid, part: Part) {
    match part {
        Part::Canyon if solid.name.starts_with(CANYON_HILLS) => {
            remove(solid, part, |corners| corners.iter().any(|p| p[0] < WEST));
        }
        Part::City if solid.name.starts_with(CITY_HILLS) => {
            let within = |p: &[f32; 2]| (0..2).all(|axis| (BETWEEN[0][axis]..=BETWEEN[1][axis]).contains(&p[axis]));
            remove(solid, part, |corners| corners.iter().all(within));
        }
        _ => {}
    }
}

/// Removes the triangles whose corners, in the joined world's (x, y), are `unwanted`. Such a model stands at its pivot in
/// Carbon's own map.
fn remove(solid: &mut Solid, part: Part, unwanted: impl Fn([[f32; 2]; 3]) -> bool) {
    let by = part.offset();
    let origin = [solid.transform[12] + by[0], solid.transform[13] + by[1]];
    for group in &solid.groups {
        let range = group.first_index as usize..(group.first_index + group.num_indices) as usize;
        let Some(indices) = solid.indices.get_mut(range) else { continue };
        for triangle in indices.as_chunks_mut::<3>().0 {
            let corners = triangle.map(|i| {
                let vertex = solid.vertices.get(usize::from(i) + group.base_vertex as usize);
                vertex.map_or([f32::NAN; 2], |v| [v.position[0] + origin[0], v.position[1] + origin[1]])
            });
            if unwanted(corners) {
                *triangle = [triangle[0]; 3];
            }
        }
    }
}
