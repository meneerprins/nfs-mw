//! Moving Carbon's data into this world: its sections take the numbers from [`JOINED`] on, and everything with a place in
//! the world moves by [`OFFSET`]. Map space is (x, y, height); physics space is (-y, height, x).

use blackbox_collision::CollisionPack;
use blackbox_scenery::{ObjectSpawner, ScenerySection};
use blackbox_streaming::visible::{Boundary, DrivableSection, JOINED, LoadingSection};
use blackbox_streaming::{StreamingSection, VisibleSections};

use super::OFFSET;

/// [`OFFSET`] in physics space.
pub const PHYSICS_OFFSET: [f32; 3] = [-OFFSET[1], OFFSET[2], OFFSET[0]];

/// Keeps Carbon's scenery overrides apart from this game's: both number them from 0 in 16 bits.
const OVERRIDES: u16 = 0x8000;
/// A scenery group nothing switches on, for the collision of Carbon's race barriers.
const NO_GROUP: u16 = 0x7FFF;

pub fn moved(p: [f32; 3]) -> [f32; 3] {
    [p[0] + OFFSET[0], p[1] + OFFSET[1], p[2] + OFFSET[2]]
}

/// A point of map space in physics space.
pub fn to_physics([x, y, height]: [f32; 3]) -> [f32; 3] {
    [-y, height, x]
}

/// A point of physics space in map space.
pub fn to_map([x, y, z]: [f32; 3]) -> [f32; 3] {
    [z, -x, y]
}

fn moved_flat(p: [f32; 2]) -> [f32; 2] {
    [p[0] + OFFSET[0], p[1] + OFFSET[1]]
}

pub fn number(own: i16) -> i16 {
    own + JOINED
}

pub fn section(mut section: StreamingSection) -> StreamingSection {
    section.number = number(section.number);
    section.name = format!("+{}", section.name);
    if section.is_spatial() {
        section.center = moved_flat(section.center);
    }
    section
}

pub fn boundary(boundary: Boundary) -> Boundary {
    Boundary {
        section: number(boundary.section),
        panorama: boundary.panorama,
        bbox_min: moved_flat(boundary.bbox_min),
        bbox_max: moved_flat(boundary.bbox_max),
        centre: moved_flat(boundary.centre),
        points: boundary.points.into_iter().map(moved_flat).collect(),
    }
}

fn numbers(own: Vec<i16>) -> Vec<i16> {
    own.into_iter().map(number).collect()
}

/// `visible` with this world's numbers and places.
pub fn zones(visible: VisibleSections) -> VisibleSections {
    VisibleSections {
        lod_offset: visible.lod_offset,
        region: numbers(visible.region),
        boundaries: visible.boundaries.into_iter().map(boundary).collect(),
        drivable: visible
            .drivable
            .into_iter()
            .map(|d| DrivableSection { section: number(d.section), visible: numbers(d.visible) })
            .collect(),
        loading: visible
            .loading
            .into_iter()
            .map(|l| LoadingSection { drivable: numbers(l.drivable), extra: numbers(l.extra), ..l })
            .collect(),
    }
}

/// Carbon's race barriers carry both flags. This game hides its own with the scenery group of the race, and none of
/// Carbon's groups is ever on.
const RACE_BARRIER: u32 = 0x0280_0000;
/// The flag that keeps a placement out of every view (`docs/specs/scenery-visibility.md`).
pub const HIDDEN: u32 = 0x10;

pub fn scenery(section: &mut ScenerySection) {
    section.section_number += JOINED as u32;
    for instance in &mut section.instances {
        instance.position = moved(instance.position);
        instance.bbox_min = moved(instance.bbox_min);
        instance.bbox_max = moved(instance.bbox_max);
        if instance.exclude_flags & RACE_BARRIER == RACE_BARRIER {
            instance.exclude_flags |= HIDDEN;
        }
    }
    for hook in &mut section.override_hooks {
        hook.override_index |= OVERRIDES;
    }
}

pub fn spawner(spawner: &mut ObjectSpawner) {
    for (value, by) in spawner.position.iter_mut().zip(PHYSICS_OFFSET) {
        *value += by;
    }
    spawner.override_index |= u32::from(OVERRIDES);
}

pub fn collision(pack: &mut CollisionPack) {
    pack.section += JOINED as u32;
    for instance in &mut pack.instances {
        // World to local: the moved world point is taken back before the transform.
        instance.translation = instance.to_local(PHYSICS_OFFSET.map(|v| -v));
        if instance.group != 0 {
            instance.group = NO_GROUP;
        }
    }
}

#[cfg(test)]
mod tests {
    use blackbox_collision::Instance;

    use super::*;

    #[test]
    fn a_moved_collision_instance_stands_at_its_offset() {
        let instance = Instance {
            row_x: [0.0, 0.0, 1.0],
            half_width: 1.0,
            row_z: [-1.0, 0.0, 0.0],
            half_length: 1.0,
            translation: [4.0, -2.0, 7.0],
            radius: 1.0,
            half_height: 1.0,
            iter_stamp: 0,
            flags: 0,
            group: 3,
            article: 0,
        };
        let before = instance.position();
        let mut pack = CollisionPack { section: 101, instances: vec![instance], articles: Vec::new(), objects: vec![] };
        collision(&mut pack);
        let after = pack.instances[0].position();
        for axis in 0..3 {
            assert!((after[axis] - before[axis] - PHYSICS_OFFSET[axis]).abs() < 1e-2, "{before:?} {after:?}");
        }
        assert_eq!((pack.section, pack.instances[0].group), (10_101, NO_GROUP));
    }
}
