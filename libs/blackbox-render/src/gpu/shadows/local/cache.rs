//! Kept depth of the casters that stand still, for the shadowed lights that stand still themselves.
//!
//! A street lamp's projection never changes, and most of what it lights does not move. Its unmoving casters are drawn
//! once into an image of their own; a frame then copies that image into the lamp's atlas layer and draws only the
//! moving casters over it, or leaves the layer alone when it already holds exactly that image. A light whose
//! projection changed since the previous frame (a headlight) is drawn in full, as before.
use blackbox_gfx::{Instance, InstanceKey};
use std::collections::HashMap;

type FastMap<K, V> = HashMap<K, V, foldhash::fast::FixedState>;

/// A light's projection matrix, bit for bit: the identity of a light that stands still.
pub(super) type Projection = [u32; 16];

#[derive(Default)]
pub(super) struct LampCache {
    entries: FastMap<Projection, Entry>,
    /// Images of lights that left the shadowed set, for the next one that enters it.
    free: Vec<wgpu::TextureView>,
    /// The light and static casters whose kept image an atlas layer holds unchanged; `None` after any other draw.
    layers: Vec<Option<(Projection, u64)>>,
    /// The light and static casters each layer was last drawn for, with whatever moved over them then.
    drawn: Vec<Option<(Projection, u64)>>,
    frame: u64,
    /// The casters asked about in the previous frame and in this one, by key.
    previous: FastMap<InstanceKey, Tracked>,
    current: FastMap<InstanceKey, Tracked>,
    /// This frame's answer per caster: unknown, moving or resting.
    rest: Vec<u8>,
}

/// Where a keyed caster was, and as which mesh.
#[derive(PartialEq, Eq, Clone, Copy)]
struct Stamp {
    mesh: usize,
    transform: [u32; 16],
}

/// A caster of the previous frame: its place, and the frames it still counts as moving after it last moved.
#[derive(Clone, Copy)]
struct Tracked {
    stamp: Stamp,
    unsettled: u8,
}

/// Frames a caster that moved must stand before a kept image takes it in. A swaying sign or a swinging signal pauses
/// at its turning points: each pause would redraw every image it falls in, once to add it and once to drop it.
const SETTLE: u8 = 120;

/// The nearest lights redraw their moving casters every frame, the others once in [`TURNS`] frames.
const EVERY_FRAME: usize = 16;
const TURNS: u64 = 4;

const UNKNOWN: u8 = 0;
const MOVING: u8 = 1;
const RESTING: u8 = 2;

struct Entry {
    image: Option<wgpu::TextureView>,
    fingerprint: u64,
    seen: u64,
}

/// What a frame does with one still light's kept image.
pub(super) struct Kept {
    pub image: wgpu::TextureView,
    /// The image does not hold these static casters yet and must be drawn.
    pub stale: bool,
}

impl LampCache {
    /// Starts a frame with `layers` atlas layers of `resolution` and `casters` casters.
    pub fn begin(&mut self, layers: usize, resolution: u32, casters: usize) {
        self.frame += 1;
        std::mem::swap(&mut self.previous, &mut self.current);
        self.current.clear();
        self.rest.clear();
        self.rest.resize(casters, UNKNOWN);
        self.layers.resize(layers, None);
        self.drawn.resize(layers, None);
        if self.free.first().is_some_and(|image| image.texture().width() != resolution) {
            self.free.clear();
        }
    }

    /// Whether the light with this projection had it in the previous frame too. Notes the light as seen.
    pub fn still(&mut self, projection: Projection) -> bool {
        let frame = self.frame;
        let entry = self.entries.entry(projection).or_insert(Entry { image: None, fingerprint: 0, seen: 0 });
        // Zero is "never": frames count from one.
        let still = entry.seen != 0 && entry.seen + 1 == frame;
        entry.seen = frame;
        still
    }

    /// Whether caster `index` is where a still light's frame found it in the previous frame, as the same mesh. Only
    /// the casters a still light selects are ever asked about, so one is first known to rest in the second frame
    /// that asks, and one that was seen moving after [`SETTLE`] frames. The answer only sorts casters into kept and redrawn; the kept image's fingerprint names what it
    /// holds exactly.
    pub fn resting(&mut self, index: usize, casters: &[Instance]) -> bool {
        if self.rest[index] != UNKNOWN {
            return self.rest[index] == RESTING;
        }
        let caster = &casters[index];
        if caster.key.is_transient() {
            self.rest[index] = MOVING;
            return false;
        }
        let stamp = Stamp { mesh: caster.mesh.raw(), transform: caster.transform.to_cols_array().map(f32::to_bits) };
        let previous = self.previous.get(&caster.key);
        let unsettled = match previous {
            Some(tracked) if tracked.stamp == stamp => tracked.unsettled.saturating_sub(1),
            Some(_) => SETTLE,
            None => 0,
        };
        let resting = previous.is_some() && unsettled == 0;
        self.current.insert(caster.key, Tracked { stamp, unsettled });
        self.rest[index] = match resting {
            true => RESTING,
            false => MOVING,
        };
        resting
    }

    /// The kept image of a still light for the static casters `fingerprint` names.
    pub fn kept(&mut self, device: &wgpu::Device, resolution: u32, projection: Projection, fingerprint: u64) -> Kept {
        let entry = self.entries.get_mut(&projection).expect("a still light was seen this frame");
        let sized = entry.image.as_ref().is_some_and(|image| image.texture().width() == resolution);
        if !sized {
            entry.image = Some(self.free.pop().unwrap_or_else(|| image(device, resolution)));
        }
        let stale = !sized || entry.fingerprint != fingerprint;
        entry.fingerprint = fingerprint;
        Kept { image: entry.image.clone().expect("the image was just kept"), stale }
    }

    /// Whether atlas layer `layer` already holds exactly this light's kept image.
    pub fn holds(&self, layer: usize, projection: Projection, fingerprint: u64) -> bool {
        self.layers[layer] == Some((projection, fingerprint))
    }

    /// Whether a light beyond the nearest [`EVERY_FRAME`] waits with its moving casters: its layer shows the same
    /// light and static casters, and the frame is not its turn.
    pub fn waits(&self, layer: usize, projection: Projection, fingerprint: u64) -> bool {
        layer >= EVERY_FRAME
            && self.drawn[layer] == Some((projection, fingerprint))
            && !(self.frame + layer as u64).is_multiple_of(TURNS)
    }

    /// Records the light and static casters that `layer` was drawn for, moving casters included.
    pub fn set_drawn(&mut self, layer: usize, held: Option<(Projection, u64)>) {
        self.drawn[layer] = held;
    }

    /// Records what `layer` holds after this frame's draw: a kept image alone, or `None`.
    pub fn set_layer(&mut self, layer: usize, held: Option<(Projection, u64)>) {
        self.layers[layer] = held;
    }

    /// Ends a frame: the images of the lights it did not see wait for the next light, at most one per layer.
    pub fn end(&mut self) {
        let frame = self.frame;
        let free = &mut self.free;
        let spare = self.layers.len();
        self.entries.retain(|_, entry| {
            if entry.seen == frame {
                return true;
            }
            if let Some(image) = entry.image.take().filter(|_| free.len() < spare) {
                free.push(image);
            }
            false
        });
    }

    /// Kept depth storage in MiB.
    pub fn mib(&self) -> u32 {
        let kept = self.entries.values().filter_map(|entry| entry.image.as_ref()).chain(&self.free);
        kept.map(|image| image.texture().width().pow(2) * 4 / (1024 * 1024)).sum()
    }
}

fn image(device: &wgpu::Device, resolution: u32) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: Some("kept static lamp depth"),
            size: wgpu::Extent3d { width: resolution, height: resolution, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Depth32Float,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        })
        .create_view(&Default::default())
}

#[cfg(test)]
mod tests {
    use super::*;
    use blackbox_gfx::MeshHandle;
    use glam::{Mat4, Vec3};

    #[test]
    fn a_caster_that_moved_settles_before_it_rests() {
        let mut cache = LampCache::default();
        let mut ask = |x: f32| {
            let placed = Mat4::from_translation(Vec3::X * x);
            let caster = Instance { key: InstanceKey(7), ..Instance::new(MeshHandle::from_raw(1), placed) };
            cache.begin(1, 64, 1);
            cache.resting(0, &[caster])
        };
        assert!(!ask(0.0), "unknown at first");
        assert!(ask(0.0), "never seen moving: rests in the second frame");
        assert!(!ask(1.0), "moved");
        // A pause shorter than the settling time does not count as rest.
        assert!((0..SETTLE - 1).all(|_| !ask(1.0)));
        assert!(ask(1.0), "settled");
    }

    #[test]
    fn only_far_lights_wait_and_only_with_the_same_scene_in_their_layer() {
        let mut cache = LampCache::default();
        let light: Projection = [1; 16];
        let mut drawn = [0; 2];
        for _ in 0..16 {
            cache.begin(EVERY_FRAME + 1, 64, 0);
            for (count, layer) in drawn.iter_mut().zip([0, EVERY_FRAME]) {
                if !cache.waits(layer, light, 5) {
                    cache.set_drawn(layer, Some((light, 5)));
                    *count += 1;
                }
            }
        }
        // The far light is drawn when it is new and then on its turns.
        assert!(drawn[0] == 16 && (4..=5).contains(&drawn[1]), "{drawn:?}");
        assert!((0..8).all(|_| {
            cache.begin(EVERY_FRAME + 1, 64, 0);
            !cache.waits(EVERY_FRAME, light, 6) && !cache.waits(EVERY_FRAME, [2; 16], 5)
        }));
    }
}
