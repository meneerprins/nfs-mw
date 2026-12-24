//! NFS: Carbon's city: joining it to Rockport, and going there (`docs/specs/carbon-world.md`).
use super::kit;
use crate::carbon_city::{self, CarbonCity};
use crate::extra_options::Action;

/// Where the jumps go: the closed road the bridge starts from, and the middle of Palmont.
const JUMPS: [(&str, [f32; 2], f32); 2] = [("Bridge", [-1444.0, 2716.0], 48.0), ("Palmont", [-6000.0, 900.0], 0.0)];

pub(super) fn show(ui: &mut egui::Ui, actions: &mut Vec<Action>) {
    kit::heading(ui, "NFS Carbon's city");
    let id = egui::Id::new("carbon-city");
    let mut choice = ui.data(|d| d.get_temp::<CarbonCity>(id)).unwrap_or_else(CarbonCity::load);
    let before = choice.clone();
    kit::text(
        ui,
        "Carbon folder",
        &mut choice.folder,
        "Where NFS Carbon is installed",
        "The folder with TRACKS in it.",
    );
    kit::needs(ui, !choice.folder.trim().is_empty(), "Fill in the Carbon folder first.", |ui| {
        let help =
            "Palmont lies west of Rockport, over a bridge from the end of the closed road. From the next world load.";
        kit::toggle(ui, "Join Palmont to Rockport", &mut choice.enabled, false, help);
    });
    if choice != before
        && let Err(e) = choice.save()
    {
        log::error!("{e:#}");
    }
    ui.data_mut(|d| d.insert_temp(id, choice));
    kit::needs(ui, carbon_city::joined(), "Palmont is not in this world.", |ui| {
        if let Some(at) = kit::buttons(ui, "Jump to", &JUMPS.map(|(name, ..)| name), "Not during a race.") {
            let (_, place, heading) = JUMPS[at];
            actions.push(Action::Teleport(place, Some(heading.to_radians())));
        }
    });
}
