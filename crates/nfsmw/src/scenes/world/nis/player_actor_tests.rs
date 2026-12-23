use super::*;

#[test]
fn custom_grid_slots_retain_the_primary_intro_engine_cue() {
    let mut bytes = Vec::new();
    for slot in 0..16 {
        bytes.extend_from_slice(&(2 * u32::from(slot == 0)).to_le_bytes());
        if slot == 0 {
            for time in [0.0_f32, 1.0] {
                bytes.extend_from_slice(&time.to_le_bytes());
                bytes.extend_from_slice(&4200_i32.to_le_bytes());
                bytes.extend_from_slice(&70_i32.to_le_bytes());
            }
        }
    }
    for links in [vec![(3, Target::Player)], Vec::new()] {
        let mut nis = NisPlayer::default();
        nis.start(plan("IntroNis04", NisKind::Intro)).unwrap();
        nis.play.as_mut().unwrap().revs = Some(nfsmw_data::sound::NisRevs::parse(&bytes).unwrap());
        nis.set_links(links);
        assert_eq!(nis.player_rev(), None, "other scenes must not borrow the primary cue");
        nis.keep_player_in_place();
        assert_eq!(nis.player_rev().unwrap().rpm, 4200.0);
    }
}

#[test]
fn the_grid_lights_racers_until_an_explicit_switch_without_forcing_police_lamps() {
    let mut nis = NisPlayer::default();
    nis.start(plan("GenericStart", NisKind::Intro)).unwrap();
    let rival = Target::Traffic(1);
    let police = Target::Spawned(2);
    nis.set_links(vec![(0, Target::Player), (1, rival), (8, police)]);
    assert_eq!(nis.car_motion(Target::Player).unwrap().0.lights, None);
    nis.keep_player_in_place();
    for target in [Target::Player, rival] {
        assert_eq!(nis.car_motion(target).unwrap().0.lights, Some((false, true)));
    }
    assert_eq!(nis.car_motion(police).unwrap().0.lights, None);
    nis.play.as_mut().unwrap().motion[1].lights = Some((false, false));
    assert_eq!(nis.car_motion(rival).unwrap().0.lights, Some((false, false)));
}

#[test]
fn the_encounter_after_rog_keeps_the_players_lamps_and_releases_the_rivals() {
    let mut nis = NisPlayer::default();
    nis.start(plan("EndingNis03", NisKind::Ending)).unwrap();
    let rival = Target::Traffic(1);
    let van = Target::Spawned(2);
    nis.set_links(vec![(0, Target::Player), (1, rival), (8, van)]);
    assert_eq!(nis.car_motion(Target::Player).unwrap().0.lights, Some((false, true)));
    assert_eq!(nis.car_motion(rival).unwrap().0.lights, Some((false, false)));
    assert_eq!(nis.car_motion(van).unwrap().0.lights, None);
    nis.play.as_mut().unwrap().motion[1].lights = Some((false, true));
    assert_eq!(nis.car_motion(rival).unwrap().0.lights, Some((false, true)));
}
