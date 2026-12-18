//! Light from the current player jets, including F6 previews. Only spend free
//! slots after the regular light scan. Never retain a flash between submissions.
use super::Scratch;
use blackbox_gfx::{FlameVolume, LocalLight, RenderBackend};
use glam::Vec3;

impl Scratch {
    pub(in crate::scenes::world) fn submit(
        &mut self,
        renderer: &mut dyn RenderBackend,
        jets: &[FlameVolume],
        contact: Option<[LocalLight; 2]>,
    ) {
        let count = self.lights.len();
        let spare = super::selection::remaining_slots(renderer.render_experiments().local_light_limit, count);
        if spare > 0
            && let Some(first) = jets.iter().find_map(spill)
        {
            let other = (spare > 1).then(|| opposite(jets, first)).flatten();
            let sources = [Some(first), other];
            self.lights.extend(sources.into_iter().flatten().take(spare));
            // Prioritize both road reflections before spending spare slots
            // on the small specular glints on the lip and lower bumper.
            let room = spare - (self.lights.len() - count);
            self.lights.extend(sources.into_iter().flatten().take(room).map(collar));
        }
        let room = spare - (self.lights.len() - count);
        self.lights.extend(contact.into_iter().flatten().take(room));
        renderer.set_local_lights(&self.lights);
        self.lights.truncate(count);
    }
}

// Quad tips are usually ordered in pairs. Avoid lighting just one side of the car.
fn opposite(jets: &[FlameVolume], first: LocalLight) -> Option<LocalLight> {
    let source = Vec3::from_array(first.position);
    let distance = |light: &LocalLight| source.distance_squared(Vec3::from_array(light.position));
    jets.iter()
        .filter_map(spill)
        .filter(|light| distance(light) > 0.15 * 0.15)
        .max_by(|a, b| distance(a).total_cmp(&distance(b)))
}

fn collar(light: LocalLight) -> LocalLight {
    // Project the cone onto the road plane. Keep this much shorter
    // reflection source near the mouth even on a steeply tilted pipe.
    let toward_pipe = Vec3::from_array(light.direction).with_z(0.0).normalize_or_zero();
    LocalLight {
        position: (Vec3::from_array(light.position) + toward_pipe * 0.07).to_array(),
        direction: (toward_pipe + Vec3::Z * 0.22).normalize_or_zero().to_array(),
        range: 0.46,
        outer_cos: 0.15,
        inner_cos: 0.75,
        color: (Vec3::from_array(light.color) * Vec3::new(0.33, 0.42, 0.56)).to_array(),
        ..light
    }
}

fn spill(jet: &FlameVolume) -> Option<LocalLight> {
    let a = &jet.appearance;
    // A jet against a wall already produces a surface-clipped patch.
    if a.billow.is_some() || a.contact_plane != glam::Vec4::ZERO {
        return None;
    }
    let axis = jet.to_world.y_axis.truncate();
    let length = axis.length();
    let power = jet.intensity * a.density.min(1.5) * length.min(1.0);
    if power < 0.02 {
        return None;
    }
    let root = glam::Vec4::from_array(a.root_color).truncate();
    let tail = glam::Vec4::from_array(a.tail_color).truncate();
    let (colour, gain) = match jet.blue {
        true => (root.lerp(tail, 0.28), 0.32),
        false => (root.lerp(tail, 0.76), 2.6),
    };
    let direction = (Vec3::NEG_Z - 0.45 * axis.normalize_or_zero()).normalize();
    Some(LocalLight {
        position: jet.to_world.transform_point3(Vec3::NEG_Y * 0.21).to_array(),
        direction: direction.to_array(),
        casts_shadow: false,
        shadow_exclude: None,
        upper_plane: None,
        range: 0.68 + 0.61 * length.min(1.0),
        outer_cos: 0.09,
        inner_cos: 0.72,
        color: (colour * (gain * power).min(1.65)).to_array(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use blackbox_gfx::{FlameAppearance, TextureHandle};
    use glam::{Mat4, Vec4};

    #[test]
    fn spill_tracks_colour_and_pressure_and_leaves_contact_to_the_surface_patch() {
        let mut jet = FlameVolume {
            texture: TextureHandle::from_raw(1),
            to_world: Mat4::IDENTITY,
            time: 0.0,
            seed: 0.0,
            blue: true,
            intensity: 1.0,
            appearance: FlameAppearance {
                root_color: [0.0, 0.0, 1.0, 1.0],
                tail_color: [1.0, 0.0, 0.0, 1.0],
                ..Default::default()
            },
        };
        let light = spill(&jet).unwrap();
        assert!(light.valid() && !light.casts_shadow);
        let glint = collar(light);
        assert!(glint.valid() && !glint.casts_shadow && glint.range < light.range);
        assert!(glint.direction[1] < -0.8 && glint.position[1] < light.position[1]);
        assert!(light.color[2] > light.color[0]);
        assert_eq!(light.color[1], 0.0);
        let mut neighbour = jet.clone();
        neighbour.to_world = Mat4::from_translation(Vec3::X * 0.09);
        assert!(opposite(&[neighbour.clone()], light).is_none());
        let mut far = jet.clone();
        far.to_world = Mat4::from_translation(Vec3::X * 1.2);
        let mut cloud = jet.clone();
        cloud.to_world = Mat4::from_translation(Vec3::X * 2.0);
        cloud.appearance.billow = Some(blackbox_gfx::FlameBillow { origin: Vec3::ZERO, phase: 0.4 });
        let second = opposite(&[neighbour, far, cloud], light).unwrap();
        assert_eq!(second.position[0], 1.2);
        jet.intensity = 0.25;
        assert!(spill(&jet).unwrap().color[2] < light.color[2]);
        jet.blue = false;
        let pop = spill(&jet).unwrap();
        assert!(pop.color[0] > pop.color[2]);
        jet.appearance.contact_plane = Vec4::Z;
        assert!(spill(&jet).is_none());
        jet.appearance.contact_plane = Vec4::ZERO;
        jet.intensity = 0.0;
        assert!(spill(&jet).is_none());
    }
}
