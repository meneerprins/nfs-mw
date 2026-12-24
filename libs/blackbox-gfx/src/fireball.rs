//! A rolling ball of burning gas on a curved path, as opposed to a thin straight jet.
use glam::{Mat4, Vec3};

/// The path is a quadratic curve in world metres from the nozzle, so gas leaving a side pipe can be swept back along
/// the car. The volume's `to_world` must be [`Fireball::bounds`]; its contact plane, if any, is relative to the nozzle.
#[derive(Debug, Clone, Copy)]
pub struct Fireball {
    pub nozzle: Vec3,
    /// Middle control point of the curve, from the nozzle. It lies along the pipe.
    pub control: Vec3,
    /// End of the curve, from the nozzle.
    pub tip: Vec3,
    pub nozzle_radius: f32,
    /// Radius of the gas where it is widest.
    pub radius: f32,
    /// How far along the path the gas has come since ignition; 1 and up is all the way.
    pub front: f32,
    /// How far the last gas has left the nozzle behind; 0 or less while the pipe still burns.
    pub back: f32,
    /// How white-hot the inside burns: 0 keeps the flame's own colours, 1 is the usual heat.
    pub core: f32,
    /// Strength of the light it throws on its surroundings.
    pub glow: f32,
}

impl Fireball {
    /// Turbulence throws wisps this far beyond the nominal radius.
    const REACH: f32 = 1.7;

    /// The point at `at` (0 to 1) along the path, from the nozzle.
    pub fn along(&self, at: f32) -> Vec3 {
        self.control * (2.0 * at * (1.0 - at)) + self.tip * (at * at)
    }

    /// Approximate length of the path in metres.
    pub fn length(&self) -> f32 {
        (0.5 * self.tip.length() + 0.5 * (self.control.length() + self.tip.distance(self.control))).max(1e-3)
    }

    /// The world-axis box that holds the gas, as a transform of the unit cube.
    pub fn bounds(&self) -> Mat4 {
        let mut low = Vec3::ZERO;
        let mut high = Vec3::ZERO;
        for step in 1..=8 {
            let point = self.along(step as f32 / 8.0);
            low = low.min(point);
            high = high.max(point);
        }
        let reach = Vec3::splat(self.radius * Self::REACH);
        let (low, high) = (low - reach, high + reach);
        Mat4::from_translation(self.nozzle + (low + high) * 0.5) * Mat4::from_scale(high - low)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bounds_hold_a_side_plume_that_is_swept_back() {
        let ball = Fireball {
            nozzle: Vec3::new(100.0, 50.0, 1.0),
            control: Vec3::Y * 0.4,
            tip: Vec3::new(-0.8, 0.4, 0.1),
            nozzle_radius: 0.04,
            radius: 0.2,
            front: 1.0,
            back: 0.0,
            core: 1.0,
            glow: 1.0,
        };
        let inverse = ball.bounds().inverse();
        for step in 0..=10 {
            for side in [Vec3::X, Vec3::Y, Vec3::Z, Vec3::NEG_X, Vec3::NEG_Y, Vec3::NEG_Z] {
                let point = ball.nozzle + ball.along(step as f32 / 10.0) + side * ball.radius;
                assert!(inverse.transform_point3(point).abs().max_element() < 0.5);
            }
        }
        assert!(ball.length() > ball.tip.length() && ball.length() < 1.3);
    }
}
