//! Installed-package reproduction for UI-032: a bio must bind its own rival media.

use blackbox_feng::{NodeKind, fe_hash_upper};

use super::*;
use crate::frontend::career_screens::rep_sheets::playtest::Harness;
use crate::input::InputDevice;

#[test]
#[ignore = "needs the game (set NFSMW_GAME_DIR)"]
fn career_playtest_bio_uses_the_requested_rival_background_and_graffiti() {
    let mut h = Harness::installed();
    for bin in [1, 7, 15] {
        h.open(screen::SAFE_HOUSE_RIVAL_BIO, Box::new(BioLogic::new(Args { rival: bin, ..Args::default() })));
        for (hash, suffix) in [(0x2CBE_1DD0, "_BG"), (0xF5A2_A087, "_GRAF")] {
            let node = h.node(hash);
            assert!(node.visible, "rival {bin} {suffix} remains hidden");
            let texture = fe_hash_upper(&format!("RIVAL_{bin:02}{suffix}"));
            assert!(
                matches!(node.kind, NodeKind::Image { texture: key, .. } if key == texture),
                "rival {bin} {suffix}: {:?}",
                node.kind
            );
        }
        assert!(
            h.tree().nodes.iter().any(|n| n.visible && n.text.as_ref().is_some_and(|text| text.len() > 100)),
            "bio body"
        );
    }
}

#[test]
#[ignore = "needs the game (set NFSMW_GAME_DIR)"]
fn installed_sonny_intro_presents_one_authored_continue_per_device() {
    let _career = crate::career::SHARED_CAREER_TEST.lock().unwrap_or_else(|err| err.into_inner());
    let mut h = Harness::installed();
    let args = Args { sequence: true, rival: 15, ..Args::default() };
    h.open(screen::SAFE_HOUSE_RIVAL_BIO, Box::new(BioLogic::new(args)));
    h.run(0, 620);
    for (device, caption, icon, texture) in [
        (InputDevice::Keyboard, 0x0011_6318, 0x0011_631B, 0xD7B6_EDB7),
        (InputDevice::Xbox, 0x0010_449D, 0x0010_449E, crate::ui::input_icons::ATLAS),
    ] {
        let tree = h.presented(device);
        let drawn: Vec<_> = tree.draw_order.iter().map(|&i| &tree.nodes[i]).collect();
        let label = crate::i18n::game_or_error(0x8098_A54C);
        let captions: Vec<_> =
            drawn.iter().filter(|node| node.text.as_deref() == Some(label.as_str())).map(|node| node.guid).collect();
        assert_eq!(
            captions,
            [caption],
            "{device:?} draws its authored Continue caption once: {:?}",
            tree.nodes.iter().find(|node| node.guid == caption).map(|node| (
                &node.text,
                node.visible,
                node.world_colour
            ))
        );
        assert!(drawn.iter().any(|node| node.guid == icon
            && matches!(node.kind, NodeKind::Image { texture: rendered, .. } if rendered == texture)));
    }
}

#[test]
#[ignore = "requires installed career and rival challenge package"]
fn installed_challenge_launches_the_unlocked_rival_once() {
    use crate::career::{Career, CareerData};
    use blackbox_feng::runtime::pad;
    let _guard = crate::career::SHARED_CAREER_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let dir = game_install::GameDir::open(std::env::var_os("NFSMW_GAME_DIR").unwrap()).unwrap();
    let mut career = Career::new("rival", CareerData::cached(&dir).unwrap(), &Default::default()).unwrap();
    career.blacklist.enter_bin(14);
    career.blacklist.apply_to_settings(&mut career.settings);
    let def = career.blacklist.bin(14).unwrap().def.clone();
    for race in &def.races {
        career.blacklist.race_finished(race, true, &mut career.settings.flags);
    }
    for i in 0..def.challenges_needed {
        career.blacklist.challenge_passed(14, &i.to_string());
    }
    career.blacklist.bounty_changed(def.bounty_needed);
    let shared = CareerHandle::shared();
    shared.set(career);
    let mut h = Harness::installed();
    let args = Args { overview: true, safehouse: true, rival: 14, ..Args::default() };
    use crate::ui::input_icons::{ATLAS, Glyph};
    let overview = screen::SAFE_HOUSE_REPUTATION_OVERVIEW;
    h.open(overview, super::super::reputation_overview::make(overview, args).unwrap());
    for device in [InputDevice::Keyboard, InputDevice::Xbox, InputDevice::Keyboard] {
        let tree = h.presented(device);
        let drawn = || tree.draw_order.iter().map(|&i| &tree.nodes[i]).filter(|n| n.visible);
        assert!(!drawn().any(|n| n.text.as_ref().is_some_and(|s| s.contains("Default string error"))));
        let button = tree.nodes.iter().find(|n| n.visible && n.name_hash == 0x55f6_aa1a).unwrap();
        let key = drawn()
            .find(|n| {
                n.guid == 0
                    && (n.text.as_deref() == Some("2")
                        || matches!(n.kind, NodeKind::Image {texture: ATLAS, uv, ..} if uv == Glyph::X.uv()))
            })
            .unwrap();
        assert_eq!(key.parent, Some(button.index));
        assert_eq!(drawn().any(|n| n.guid == 0 && n.text.as_deref() == Some("2")), device == InputDevice::Keyboard);
        assert_eq!(
            drawn().any(|n| matches!(n.kind, NodeKind::Image {texture: ATLAS, uv, ..} if uv == Glyph::X.uv())),
            device == InputDevice::Xbox
        );
    }
    h.press(pad::BUTTON0 << 4);
    assert_eq!(h.screens.top(), Some(screen::SAFE_HOUSE_RIVAL_CHALLENGE));
    h.run(0, 100);
    let challenge = h.presented(InputDevice::Xbox);
    assert!(challenge.nodes.iter().any(
        |node| node.visible && matches!(node.kind, NodeKind::Image{texture: ATLAS, uv, ..} if uv == Glyph::A.uv())
    ));
    h.press(pad::ACCEPT);
    assert_eq!(h.commands, [Command::ChallengeRival { bin: 14 }]);
    shared.clear();
}

#[test]
#[ignore = "requires installed career and rival packages"]
fn installed_challenge_draws_each_rank_in_race_order() {
    use crate::career::{Career, CareerData};
    let _guard = crate::career::SHARED_CAREER_TEST.lock().unwrap_or_else(|e| e.into_inner());
    let dir = game_install::GameDir::open(std::env::var_os("NFSMW_GAME_DIR").unwrap()).unwrap();
    let data = CareerData::cached(&dir).unwrap();
    let mut career = Career::new("rows", data.clone(), &Default::default()).unwrap();
    for rank in (1..=15).rev() {
        career.blacklist.enter_bin(rank);
    }
    let shared = CareerHandle::shared();
    shared.set(career);
    shared.begin_play();
    let mut h = Harness::installed();
    for bin in &data.bins {
        let args = Args { overview: true, safehouse: true, rival: bin.number, ..Default::default() };
        h.open(screen::SAFE_HOUSE_RIVAL_CHALLENGE, Box::new(ChallengeLogic::new(args)));
        h.run(0, 90);
        let tree = h.presented(InputDevice::Keyboard);
        let drawn = || tree.draw_order.iter().map(|&i| &tree.nodes[i]).filter(|n| n.visible && n.world_colour[3] > 0);
        let mut tracks: Vec<_> = drawn().filter(|n| (0x566b_f789..=0x566b_f78d).contains(&n.name_hash)).collect();
        tracks.sort_by_key(|n| n.name_hash);
        let legs: Vec<_> =
            bin.rival_events.iter().filter(|id| id.as_str() != nfsmw_career::blacklist::FINAL_RACE_EVENT).collect();
        assert_eq!(tracks.len(), legs.len(), "rank {}", bin.number);
        for (row, event) in tracks.iter().zip(legs) {
            let key = crate::frontend::quick_play::text::track_label_key(event).to_ascii_uppercase();
            let title = crate::i18n::game(label_hash(&key)).unwrap_or_else(|| event.clone());
            assert_eq!(row.text.as_ref(), Some(&title), "{event}");
            assert!(row.position.y.abs() < 240.0, "{event} is off the screen");
        }
        assert!(!drawn().any(|n| n.text.as_deref() == Some("TRACK_NAME_HERE")));
    }
    shared.clear();
}
