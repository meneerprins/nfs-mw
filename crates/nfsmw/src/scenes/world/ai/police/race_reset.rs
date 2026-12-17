//! A race retry discards the old pursuit without treating it as an escape or a bust.
use super::super::TrafficWorld;

impl TrafficWorld {
    pub(in crate::scenes::world) fn reset_race_police(&mut self, challenge: bool) {
        self.stop_pursuit();
        self.cops.requests = Default::default();
        self.cops.roam.restart();
        self.cops.unlock();
        if !challenge {
            self.cops.start_session();
        }
        self.police.reset_chase();
        self.police.seen = false;
        self.police.heli = None;
        self.roadblocks.begin_chase();
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::{sensed, view};
    use super::*;
    use blackbox_pursuit::{CooldownStatus, EndReason};

    #[test]
    fn a_heat_one_free_roam_escape_has_thirteen_seconds_of_visible_cooldown() {
        let mut police = super::super::Police::default();
        police.begin(1);
        police.update(super::super::observation::DECISION_PERIOD, true, &view(10.0), sensed(true));
        for _ in 0..275 {
            police.update(0.05, true, &view(10.0), sensed(false));
        }
        assert_eq!(police.cooldown_status(), CooldownStatus::CoolDown);
        assert!((police.cooldown_bar() - 0.5).abs() < 0.01, "bar {}", police.cooldown_bar());
        for _ in 0..132 {
            police.update(0.05, true, &view(10.0), sensed(false));
        }
        assert_eq!(police.cooldown_status(), CooldownStatus::Evaded);
    }

    #[test]
    fn restart_clears_the_escape_timer_and_respects_the_challenge_exception() {
        let mut world = TrafficWorld::new(blackbox_roads::RoadNetwork {
            nodes: vec![],
            segments: vec![],
            profiles: vec![],
            roads: vec![],
        });
        for challenge in [false, true] {
            world.police.begin(1);
            world.police.update(1.0, true, &view(10.0), sensed(true));
            for _ in 0..240 {
                world.police.update(0.05, true, &view(10.0), sensed(false));
            }
            assert_eq!(world.cooldown_status(), CooldownStatus::CoolDown);
            assert!(world.cooldown_bar() > 0.0);
            world.reset_race_police(challenge);
            assert_eq!(world.cooldown_bar(), 0.0);
            assert_eq!(world.cooldown_status(), CooldownStatus::InitialChase);
            assert_eq!(world.end_reason(), EndReason::None);
            assert_eq!(world.police.level(), None);
            assert_eq!(world.cop_lockout_left(), if challenge { 0.0 } else { 60.0 });
        }
    }
}
