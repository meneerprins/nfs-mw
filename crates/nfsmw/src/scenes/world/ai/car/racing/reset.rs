//! A physical opponent uses the same reset trail and tilt test as the player.
//! See `docs/specs/vehicle-reset.md`.

use super::{AiCar, Role, Vec3};
use crate::scenes::world::drive::{
    WorldGround,
    reset_trail::{self, Crumb},
};
use crate::scenes::world::{drive_input::reset_spots, road::Spawn};

impl AiCar {
    pub(in crate::scenes::world::ai::car) fn reset_hidden(&self) -> bool {
        matches!(&self.role, Role::Racer(racer) if racer.reset.blink.hidden())
    }

    pub(in crate::scenes::world::ai::car) fn check_racer_reset(&mut self, ground: &WorldGround<'_>) {
        let Role::Racer(racer) = &mut self.role else { return };
        if racer.human.is_some() || racer.held || self.stand_in.active {
            return;
        }
        let reset = &mut racer.reset;
        reset.blink.update(self.sim.reset_collision_active(), self.step_delta);
        let wheels = self.sim.telemetry().wheels_on_ground;
        let tilted = reset_trail::flip_runs(wheels, self.sim.up(), self.sim.ground_normal(), false);
        if !reset.flip.update(tilted, self.step_delta) {
            if wheels >= 4 {
                let nose = self.current.rotation * Vec3::X;
                reset.trail.record_ground(ground.collision, self.current.position, nose.y.atan2(nose.x), wheels);
            }
            return;
        }
        let Some(oldest) = reset.trail.oldest() else { return };
        let raw = Spawn { position: oldest.position, heading: oldest.heading };
        for mut spot in reset_spots(ground.collision, raw) {
            // The surface gives an axis. Use the direction the car was travelling along that road.
            if (spot.heading - raw.heading).cos() < 0.0 {
                spot.heading += std::f32::consts::PI;
            }
            if !self.sim.place_moving(ground, spot, 0.0) {
                continue;
            }
            self.sim.begin_reset_collision_grace();
            reset.trail.reset_to(Crumb { position: spot.position, heading: spot.heading });
            reset.flip.clear();
            racer.after_reset();
            self.driver.reset();
            self.controls = Default::default();
            self.previous = self.sim.pose();
            self.current = self.previous;
            self.tail_trails.clear();
            self.airborne = 0.0;
            self.idle = 0.0;
            log::info!("race: {} back on the road after a rollover", self.name);
            break;
        }
    }
}
