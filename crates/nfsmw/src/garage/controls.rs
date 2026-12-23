//! The flame pages of the F6 panel: the nitrous flame and the backfire. Their shape is shared by every car.

use super::Model;
use super::exhaust::ExhaustSelection;
use crate::devtools::kit::{self, Fmt};
use crate::settings::Settings;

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
    ];
    let name = |look: &ExhaustSelection| {
        looks.iter().find(|(_, known)| known == look).map_or("Custom", |(name, _)| *name).to_owned()
    };
    let all = looks.clone().map(|(_, look)| look);
    kit::pick_named(ui, "Flame look", value, &all, d.clone(), name, "Sets the rows below.");
    kit::colour(ui, "Colour at the pipe", &mut value.root, d.root, "Kept with the car.");
    kit::colour(ui, "Colour at the tip", &mut value.tail, d.tail, "Kept with the car.");
    for (label, field, default) in [
        ("Length", &mut value.length, d.length),
        ("Width", &mut value.width, d.width),
        ("Brightness", &mut value.brightness, d.brightness),
        ("Density", &mut value.density, d.density),
    ] {
        kit::slider(ui, label, field, 0..=200, default, Fmt::PERCENT, "The same for every car.");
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
    });
}
