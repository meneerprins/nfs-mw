//! The flame pages of the F6 panel: the nitrous flame and the backfire. Their shape is shared by every car.

use super::Model;
use super::exhaust::ExhaustSelection;
use crate::devtools::kit::{self, Fmt};
use crate::settings::{FlameKind, Settings};

pub(super) fn exhaust(ui: &mut egui::Ui, model: &mut Model, settings: &mut Settings) {
    kit::heading(ui, "Nitrous flame");
    if !settings.enhanced_exhaust {
        kit::toggle(ui, "Enhanced exhaust", &mut settings.enhanced_exhaust, None, "This page needs it.");
    }
    kit::needs(ui, settings.enhanced_exhaust, "Turn on Enhanced exhaust first.", |ui| {
        let help = "Burns at the tailpipes while this page is open. Driving forces do not bend it here.";
        kit::toggle(ui, "Preview", &mut model.exhaust_preview, None, help);
    });
    flame(ui, &mut model.draft.exhaust);
    let style = model.draft.exhaust.style();
    if style != settings.exhaust_style {
        settings.exhaust_style = style;
        model.exhaust_style_dirty = true;
    }
}

fn flame(ui: &mut egui::Ui, value: &mut ExhaustSelection) {
    let d = ExhaustSelection::default();
    let looks = [
        ("Default", d.clone()),
        ("Compact", ExhaustSelection::compact()),
        ("Aggressive", ExhaustSelection::aggressive()),
        ("Street race", ExhaustSelection::street()),
        ("Hot pink", ExhaustSelection::hot_pink()),
        ("Ice blue", ExhaustSelection::ice()),
        ("Inferno", ExhaustSelection::inferno()),
        ("Toxic", ExhaustSelection::toxic()),
    ];
    let name = |look: &ExhaustSelection| {
        looks.iter().find(|(_, known)| known == look).map_or("Custom", |(name, _)| *name).to_owned()
    };
    let all = looks.clone().map(|(_, look)| look);
    kit::pick_named(ui, "Flame look", value, &all, d.clone(), name, "Sets the rows below.");
    let kinds = [FlameKind::Jet, FlameKind::Fireball];
    let kind = |kind: &FlameKind| match kind {
        FlameKind::Jet => "Jet".to_owned(),
        FlameKind::Fireball => "Fireball".to_owned(),
    };
    let help = "A thin, steady jet, or a wild burst of fire that flares and tears apart. The same for every car.";
    kit::pick_named(ui, "Flame type", &mut value.kind, &kinds, d.kind, kind, help);
    let ((mut root, mut tail), d) = match value.kind {
        FlameKind::Jet => ((value.root, value.tail), d),
        FlameKind::Fireball => (value.street_colours(), ExhaustSelection::street()),
    };
    let changed = kit::colour(ui, "Colour at the pipe", &mut root, d.root, "Kept with the car.")
        | kit::colour(ui, "Colour at the tip", &mut tail, d.tail, "Kept with the car.");
    if changed {
        (value.root, value.tail) = (root, tail);
    }
    for (label, field, default) in [
        ("Length", &mut value.length, d.length),
        ("Width", &mut value.width, d.width),
        ("Brightness", &mut value.brightness, d.brightness),
        ("Density", &mut value.density, d.density),
    ] {
        kit::slider(ui, label, field, 0..=200, default, Fmt::PERCENT, "The same for every car.");
    }
    if value.kind == FlameKind::Fireball {
        for (label, field, help) in [
            ("Core heat", &mut value.core, "How white-hot the inside burns. At 0% only your colours are left."),
            ("Light", &mut value.glow, "How much light the flame throws on the car and the road."),
            (
                "Sparks",
                &mut value.sparks,
                "Sparks that fly out as it lights and with the hardest bursts. Seen while driving.",
            ),
            ("Smoke puffs", &mut value.smoke, "Puffs of gas as it lights, bursts and goes out. Seen while driving."),
        ] {
            kit::slider(ui, label, field, 0..=200, 100, Fmt::PERCENT, help);
        }
    }
    kit::group(ui, "Motion", |ui| {
        for (label, field, default) in [
            ("Flow speed", &mut value.flow, d.flow),
            ("Turbulence", &mut value.turbulence, d.turbulence),
            ("Upward curl", &mut value.curl, d.curl),
            ("Follows the car", &mut value.response, d.response),
        ] {
            kit::slider(ui, label, field, 0..=200, default, Fmt::PERCENT, "The same for every car.");
        }
        if value.kind != FlameKind::Fireball {
            return;
        }
        for (label, field, help) in [
            ("Ignition blast", &mut value.blast, "How much the flame flares up as it lights. Seen while driving."),
            ("Sputter", &mut value.pulse, "How unevenly it burns: a steady torch at 0%, wild bursts and gaps at 200%."),
        ] {
            kit::slider(ui, label, field, 0..=200, 100, Fmt::PERCENT, help);
        }
    });
}
