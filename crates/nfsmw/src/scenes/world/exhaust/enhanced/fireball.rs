//! The street-race flame: a fat, rolling ball of burning gas at each pipe, instead of the thin jet.
//!
//! A rear pipe throws it straight back. A side pipe throws it out sideways, and the air that passes the car then sweeps
//! it back along the flank: one curved path covers both.
use blackbox_gfx::{Fireball, FlameAppearance, FlameVolume, TextureHandle};
use glam::{Mat4, Vec3};

use super::Enhanced;
use crate::garage::ExhaustSelection;

/// Seconds the first gas needs to reach the end of the flame.
const REACH_SECONDS: f32 = 0.075;
/// Seconds the last gas needs to burn out after the nitrous stops.
const RELEASE_SECONDS: f32 = 0.17;
/// The extent of `front` and `back` at which nothing of the plume is missing or left (torn edges included).
const CLEAR: f32 = 1.5;
/// Pipes closer together than this share one supply of gas.
const NEIGHBOUR: f32 = 0.24;

/// When the pipes lit and when they went out, on the clock of the picture.
#[derive(Default)]
pub(super) struct Burn {
    burning: bool,
    age: f32,
    front: f32,
    /// How far the end of the gas has travelled since release.
    back: f32,
}

impl Burn {
    pub fn advance(&mut self, dt: f32, burning: bool) {
        if burning && !self.burning {
            // A quick second tap feeds what is still burning; later it starts over.
            if self.back > 0.35 || self.front == 0.0 {
                self.front = 0.0;
                self.age = 0.0;
            }
            self.back = 0.0;
        }
        self.burning = burning;
        self.age += dt;
        if self.front > 0.0 || burning {
            self.front = (self.front + dt / REACH_SECONDS).min(CLEAR);
        }
        if !burning && self.front > 0.0 {
            self.back += dt / RELEASE_SECONDS;
        }
        if self.back > CLEAR {
            *self = Self::default();
        }
    }

    fn lit(&self) -> bool {
        self.front > 0.0
    }

    /// 1 at ignition, gone after a third of a second: unburnt mixture in the pipe goes up at once.
    fn blast(&self) -> f32 {
        (-self.age / 0.11).exp()
    }
}

/// Uneven combustion: a smooth, aperiodic signal around 0, reaching about 1 at times.
fn gust(time: f32, seed: f32) -> f32 {
    let wave = |rate: f32, phase: f32| (time * rate + seed * phase).sin();
    0.45 * wave(17.0, 2.37) + 0.35 * wave(29.3, 5.1) + 0.30 * wave(47.9, 3.3) * wave(6.1, 1.7)
}

/// Size of one pipe's ball when `count` pipes sit together: the pair burns as one bigger flame, not as two whole ones.
fn share(count: usize) -> f32 {
    (count as f32).powf(-0.26)
}

/// The path of the gas for a pipe that points along `jet`. `wind` is the air's velocity past the car.
fn path(jet: Vec3, wind: Vec3, length: f32, lift: f32) -> (Vec3, Vec3) {
    let speed = wind.length();
    let sweep = speed / (speed + 16.0);
    let air = wind.normalize_or_zero();
    // Air across the jet stops it sooner; air along it draws it out.
    let across = (air - jet * air.dot(jet)).length();
    let control = jet * length * (0.52 - 0.20 * sweep * across);
    let tip = jet * length * (1.0 - 0.52 * sweep * across)
        + air * length * sweep * (0.22 + 0.80 * across)
        + Vec3::Z * length * lift * (1.0 - 0.75 * sweep);
    (control, tip)
}

impl Enhanced {
    /// Adds the fireballs. The caller has checked that the look is selected and the texture is loaded.
    pub(super) fn fireballs(&self, pipes: &[Mat4], texture: TextureHandle, out: &mut Vec<FlameVolume>) {
        let preview = self.preview.is_some();
        if !preview && !self.burn.lit() {
            return;
        }
        let settings = &self.appearance;
        let of = |value: u16, standard: u16| f32::from(value) / f32::from(standard);
        let standard = ExhaustSelection::street();
        let strength = match preview {
            true => 1.0,
            false => self.burn_strength,
        };
        let blast = match preview {
            true => 0.0,
            false => self.burn.blast() * f32::from(settings.blast) / 100.0,
        };
        let flow = of(settings.flow, standard.flow);
        let time = self.preview.map_or(self.visual_time.unwrap_or(self.time) / 2.4, |start| {
            // The preview stands still, so it also shows the flame at an unhurried pace.
            start.elapsed().as_secs_f32() * 1.4 * flow
        });
        let motion = self.visual_motion.as_ref().unwrap_or(&self.motion);
        let follow = of(settings.response, standard.response);
        let (wind, turning) = match preview {
            true => (Vec3::ZERO, Vec3::ZERO),
            false => (-motion.velocity, motion.angular_velocity),
        };
        let brightness = of(settings.brightness, standard.brightness);
        let density = of(settings.density, standard.density);
        let turbulence = of(settings.turbulence, standard.turbulence);
        let size = |value: u16, standard: u16| of(value, standard) * (0.55 + 0.45 * strength);
        let (length, width) = (size(settings.length, standard.length), size(settings.width, standard.width));
        if brightness * density * of(settings.length, 1) * of(settings.width, 1) == 0.0 {
            return;
        }
        let (root, tail) = settings.street_colours();
        let colour = |rgb: [u8; 3]| [rgb[0], rgb[1], rgb[2], 255].map(|v| f32::from(v) / 255.0);
        for (index, pipe) in pipes.iter().enumerate() {
            let at = pipe.transform_point3(Vec3::ZERO);
            let together = pipes.iter().filter(|p| p.transform_point3(Vec3::ZERO).distance(at) < NEIGHBOUR).count();
            let share = share(together);
            let seed = self.seed + index as f32 * 7.17;
            let gust = gust(time, seed) * f32::from(settings.pulse) / 100.0;
            let to_world = self.pose * *pipe;
            let jet = to_world.transform_vector3(Vec3::Z).normalize_or(Vec3::NEG_X);
            let length = 0.92 * length * share * (1.0 + 0.16 * gust + 0.22 * blast);
            let lift = 0.34 * of(settings.curl, standard.curl);
            let (control, mut tip) = path(jet, wind * follow, length, lift);
            // Older gas keeps the direction the pipe had, so a hard turn bends the flame outwards.
            tip += (-turning.cross(jet) * 0.10 * follow * length).clamp_length_max(0.4 * length);
            let ball = Fireball {
                nozzle: to_world.transform_point3(Vec3::ZERO),
                control,
                tip,
                nozzle_radius: 0.042,
                core: f32::from(settings.core) / 100.0,
                glow: f32::from(settings.glow) / 100.0,
                radius: 0.185 * width * share * (1.0 + 0.10 * gust + 0.42 * blast),
                front: match preview {
                    true => CLEAR,
                    false => self.burn.front,
                },
                back: match preview {
                    true => -1.0,
                    false => match self.burn.back > 0.0 {
                        true => self.burn.back - 0.25,
                        false => -1.0,
                    },
                },
            };
            out.push(FlameVolume {
                texture,
                to_world: ball.bounds(),
                time,
                seed,
                blue: true,
                intensity: brightness * (0.62 + 0.38 * strength) * (1.0 + 0.12 * gust + 0.5 * blast),
                appearance: FlameAppearance {
                    density,
                    turbulence,
                    root_color: colour(root),
                    tail_color: colour(tail),
                    fireball: Some(ball),
                    ..Default::default()
                },
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_side_pipe_is_swept_back_and_a_rear_pipe_is_drawn_out() {
        let wind = Vec3::NEG_X * 50.0;
        let (still_control, still) = path(Vec3::Y, Vec3::ZERO, 1.0, 0.0);
        assert!(still.normalize().dot(Vec3::Y) > 0.999 && still_control.normalize().dot(Vec3::Y) > 0.999);
        let (control, side) = path(Vec3::Y, wind, 1.0, 0.0);
        assert!(control.normalize().dot(Vec3::Y) > 0.999, "the gas leaves along the pipe");
        assert!(side.x < -0.6 && side.y > 0.3, "then goes back along the car: {side}");
        let (_, rear) = path(Vec3::NEG_X, wind, 1.0, 0.0);
        assert!(rear.x < -1.05 && rear.y == 0.0);
    }

    #[test]
    fn the_flame_grows_out_of_the_pipe_and_leaves_it_at_any_frame_rate() {
        for hz in [30, 240] {
            let mut burn = Burn::default();
            let dt = 1.0 / hz as f32;
            burn.advance(dt, false);
            assert!(!burn.lit());
            for _ in 0..hz / 2 {
                burn.advance(dt, true);
            }
            assert!(burn.front == CLEAR && burn.back == 0.0 && burn.blast() < 0.02);
            for _ in 0..hz / 15 {
                burn.advance(dt, false);
            }
            assert!(burn.lit() && burn.back > 0.3, "the last gas is still burning");
            for _ in 0..hz / 3 {
                burn.advance(dt, false);
            }
            assert!(!burn.lit());
        }
    }
}
