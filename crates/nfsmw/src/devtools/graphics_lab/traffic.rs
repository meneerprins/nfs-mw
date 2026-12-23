//! Traffic and police numbers, independent of mesh detail and graphics quality presets.
use super::kit::{self, Fmt};
use crate::settings::pursuit_options::{MAX_ACTIVE_COPS, MAX_WAVE_PERCENT};
use crate::settings::{PopulationPreset, PursuitOptions, Settings, TrafficPreset};

pub(super) fn show(ui: &mut egui::Ui, settings: &mut Settings, status: Option<&str>) {
    let all = super::profiles::defaults(settings);
    let d = all.traffic_policy;
    kit::heading(ui, "Amount");
    let mut preset = settings.population_preset();
    let help = "Higher fills empty places with common cars, and faster. Rare cars stay rare.";
    let name = |preset: &PopulationPreset| preset.label().to_owned();
    if kit::pick_named(ui, "Traffic amount", &mut preset, &PopulationPreset::ALL[..3], None, name, help) {
        settings.select_population_preset(preset);
    }
    let help = "Cars at once, with you, the police and trailers. 0 turns traffic off.";
    kit::slider(ui, "Most cars", &mut settings.traffic, 0..=64, all.traffic, Fmt::NUMBER, help);
    let policy = &mut settings.traffic_policy;
    let help = "Share of the normal number of cars. Lower it and cars leave as you drive on.";
    kit::slider(ui, "Density", &mut policy.density_percent, 0..=100, d.density_percent, Fmt::PERCENT, help);
    kit::group(ui, "Filling", |ui| {
        let help = "Common cars take places that would stay empty.";
        kit::toggle(ui, "Fill with common cars", &mut policy.common_fill, d.common_fill, help);
        let value = &mut policy.common_rate_percent;
        kit::slider(ui, "Fill speed", value, 100..=300, d.common_rate_percent, Fmt::PERCENT, "");
    });
    kit::heading(ui, "Range");
    let mut preset = settings.traffic_preset();
    let help = "How far away cars appear and how long they stay. Reference is the original.";
    let name = |preset: &TrafficPreset| preset.label().to_owned();
    if kit::pick_named(ui, "Traffic range", &mut preset, &TrafficPreset::ALL[..2], None, name, help) {
        settings.select_traffic_preset(preset);
    }
    // What is changed by hand from here on makes the range one of the player's own.
    let before = settings.traffic_policy.range_only();
    let policy = &mut settings.traffic_policy;
    let help = "Stay while they are on the minimap, also out of view.";
    kit::toggle(ui, "Keep minimap cars", &mut policy.keep_on_minimap, d.keep_on_minimap, help);
    kit::group(ui, "Distances", |ui| {
        kit::slider(ui, "Appear from", &mut policy.spawn_min, 150..=1200, d.spawn_min, Fmt::METRES, "");
        let range = (policy.spawn_min + 50)..=1400;
        kit::slider(ui, "Appear up to", &mut policy.spawn_max, range, d.spawn_max, Fmt::METRES, "");
        let range = (policy.spawn_max + 200)..=2400;
        let help = "Beyond this, cars out of view are removed.";
        kit::slider(ui, "Remove beyond", &mut policy.retire_distance, range, d.retire_distance, Fmt::METRES, help);
        let value = &mut policy.offscreen_seconds;
        kit::slider(ui, "Remove after", value, 4..=30, d.offscreen_seconds, Fmt::SECONDS, "Seconds out of view.");
    });
    *policy = policy.sanitized();
    if before != settings.traffic_policy.range_only() {
        settings.traffic_policy.custom = true;
    }
    kit::toggle(ui, "Obey traffic lights", &mut settings.traffic_lights, all.traffic_lights, "Not in the original.");
    police(ui, settings, &all);
    if let Some(status) = status {
        kit::group(ui, "What the traffic does now", |ui| kit::note(ui, status));
    }
}

fn police(ui: &mut egui::Ui, settings: &mut Settings, all: &Settings) {
    kit::heading(ui, "Police");
    let help = "The share of patrol cars in traffic.";
    kit::slider(ui, "Patrols", &mut settings.cop_share.0, 0..=100, all.cop_share.0, Fmt::PERCENT, help);
    let options = &mut settings.pursuit_options;
    let d = PursuitOptions::default();
    let help = "Heat 10 takedowns and helicopters pay, and combos last 10 s. Off keeps the original's bugs.";
    kit::toggle(ui, "Bounty fixes", &mut options.bounty_fixes, d.bounty_fixes, help);
    let help = "Raises the original's limits below. The helicopter also stays with a chase at long range.";
    kit::toggle(ui, "Bigger pursuits", &mut options.enhanced, d.enhanced, help);
    if !options.enhanced {
        return;
    }
    let percent = Fmt::PERCENT.log();
    let help = "Times the original wave of 4 to 10 cars.";
    kit::slider(ui, "Cars per wave", &mut options.wave_percent, 100..=MAX_WAVE_PERCENT, d.wave_percent, percent, help);
    let help = "Only caps the waves: raise those first.";
    let value = &mut options.max_active_cops;
    kit::slider(ui, "Most police cars", value, 8..=MAX_ACTIVE_COPS, d.max_active_cops, Fmt::NUMBER.log(), help);
    let shown = Fmt::shown(|heat| match heat as u32 {
        0 => "By event".into(),
        heat => heat.to_string(),
    });
    kit::slider(
        ui,
        "Highest heat",
        &mut options.heat_cap,
        0..=10,
        d.heat_cap,
        shown,
        "The last pursuit stays at heat 6.",
    );
}
