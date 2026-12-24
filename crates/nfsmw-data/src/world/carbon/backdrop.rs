//! The canyon's distant hills and the plain between them. They go round the whole canyon at up to 8 km, so here their western
//! part would stand in the sea between the canyon and Palmont, and in Palmont itself.

use blackbox_solid::Solid;

use super::part::Part;

/// How the names of those models begin.
const HILLS: &str = "PAN_CTDRIFTE_TRN";
/// What lies west of this goes: the shore the canyon road comes down to.
const WEST: f32 = -1900.0;

/// Takes the western part out of the model if it is one of the hills. They are modelled where they stand in the canyon's own
/// map, and a different section than the one that has the model places them.
pub fn cut(solid: &mut Solid) {
    if !solid.name.starts_with(HILLS) {
        return;
    }
    // They stand at their pivots in the canyon's own map.
    let origin = solid.transform[12] + Part::Canyon.offset()[0];
    let west: Vec<bool> = solid.vertices.iter().map(|v| v.position[0] + origin < WEST).collect();
    for group in &solid.groups {
        let range = group.first_index as usize..(group.first_index + group.num_indices) as usize;
        let Some(indices) = solid.indices.get_mut(range) else { continue };
        for triangle in indices.as_chunks_mut::<3>().0 {
            let is_west = |i: &u16| west.get(usize::from(*i) + group.base_vertex as usize) == Some(&true);
            if triangle.iter().any(is_west) {
                triangle[1] = triangle[0];
                triangle[2] = triangle[0];
            }
        }
    }
}
