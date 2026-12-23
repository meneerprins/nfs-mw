//! The home page of the developer tools: what is wanted most often, one press away, and the way to every panel.

use super::kit::{self, Dock, Shell};
use super::metrics::ShowMetrics;
use super::panels::Panel;

/// What a row of the page asks for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum MenuAction {
    Open(Panel),
    Metrics(ShowMetrics),
    /// The shot line on or off.
    Shot(bool),
    CopyShot,
    /// A picture without the panels.
    Picture,
    /// A performance trace: start it, or stop the one that runs.
    ToggleTrace,
    FreeCamera,
    Pause(bool),
    Repair,
    Refill,
    /// An hour of the day.
    Hour(f32),
}

/// What the page shows.
pub(crate) struct MenuView {
    /// The scene has a garage to open.
    pub garage: bool,
    pub metrics: ShowMetrics,
    pub shot: bool,
    pub recording: bool,
    /// The free camera is on and the world is paused; `None` without a world to do that in.
    pub world: Option<(bool, bool)>,
    /// The name of a `--hud-scenario` run.
    pub scenario: Option<&'static str>,
    pub status: String,
    pub message: Option<String>,
}

/// The panels, with what is in them.
const PANELS: [(Panel, &str); 5] = [
    (Panel::ExtraOptions, "weather, camera, places, police, traffic"),
    (Panel::Garage, "cars to drive, exhaust flames"),
    (Panel::GraphicsLab, "quality, light, materials, effects"),
    (Panel::Vehicle, "parts, paint, tuning, setups"),
    (Panel::Console, "every command"),
];

const HOURS: [(&str, f32); 4] = [("Dawn", 6.0), ("Noon", 12.0), ("Dusk", 18.0), ("Night", 22.0)];

pub(crate) fn show(ctx: &egui::Context, view: &MenuView) -> Vec<MenuAction> {
    let mut actions = Vec::new();
    let shell = Shell {
        panel: Panel::Menu,
        sections: &["Home"],
        status: view.status.clone(),
        message: view.message.as_deref(),
        dock: Dock::Left,
    };
    shell.show(
        ctx,
        &mut 0,
        |_| {},
        |ui, _| {
            overlays(ui, view, &mut actions);
            world(ui, view, &mut actions);
            kit::heading(ui, "Panels");
            for (panel, what) in PANELS {
                let open = panel != Panel::Garage || view.garage;
                kit::needs(ui, open, "Needs a car to change: start driving first.", |ui| {
                    let label = format!("{}  {}", panel.label(), panel.key());
                    if kit::link(ui, &label, what, "") {
                        actions.push(MenuAction::Open(panel));
                    }
                });
            }
            if let Some(name) = view.scenario {
                kit::note(ui, &format!("HUD scenario running: {name}"));
            }
        },
    );
    actions
}

fn overlays(ui: &mut egui::Ui, view: &MenuView, actions: &mut Vec<MenuAction>) {
    kit::heading(ui, "On screen");
    let mut level = view.metrics;
    if metrics_row(ui, &mut level) {
        actions.push(MenuAction::Metrics(level));
    }
    let mut shot = view.shot;
    if kit::toggle(ui, "Shot info", &mut shot, None, SHOT_HELP) {
        actions.push(MenuAction::Shot(shot));
    }
    let help = "Picture: saved without the panels. Copy: the shot line, to paste in the console later.";
    match kit::buttons(ui, "This view", &["Picture", "Copy"], help) {
        Some(0) => actions.push(MenuAction::Picture),
        Some(_) => actions.push(MenuAction::CopyShot),
        None => {}
    }
    let verb = match view.recording {
        true => "Stop",
        false => "Record",
    };
    if kit::action(ui, "Performance trace", verb, "F9 does the same while playing.") {
        actions.push(MenuAction::ToggleTrace);
    }
}

pub(super) const SHOT_HELP: &str =
    "The camera, car, place and weather as one line. With it in a screenshot, the same picture can be taken again.";

/// The row that sets how much the performance overlay shows.
pub(super) fn metrics_row(ui: &mut egui::Ui, level: &mut ShowMetrics) -> bool {
    let all = [ShowMetrics::Off, ShowMetrics::Basic, ShowMetrics::Advanced];
    let name = |level: &ShowMetrics| match level {
        ShowMetrics::Off => "Off".to_owned(),
        ShowMetrics::Basic => "Small".to_owned(),
        ShowMetrics::Advanced => "Detailed".to_owned(),
    };
    kit::pick_named(ui, "Performance", level, &all, None, name, "Frame rate; Detailed adds the graph, CPU and GPU.")
}

fn world(ui: &mut egui::Ui, view: &MenuView, actions: &mut Vec<MenuAction>) {
    kit::heading(ui, "World");
    kit::needs(ui, view.world.is_some(), "Start driving first.", |ui| {
        let (mut free, mut paused) = view.world.unwrap_or_default();
        let help = "WASD to fly, Shift faster, mouse to look, wheel for speed.";
        if kit::toggle(ui, "Free camera", &mut free, None, help) {
            actions.push(MenuAction::FreeCamera);
        }
        if kit::toggle(ui, "Pause the world", &mut paused, None, "The camera still moves.") {
            actions.push(MenuAction::Pause(paused));
        }
        if let Some(at) = kit::buttons(ui, "Time of day", &HOURS.map(|(name, _)| name), "") {
            actions.push(MenuAction::Hour(HOURS[at].1));
        }
        match kit::buttons(ui, "Car", &["Repair", "Refill"], "Refill fills nitrous and Speedbreaker.") {
            Some(0) => actions.push(MenuAction::Repair),
            Some(_) => actions.push(MenuAction::Refill),
            None => {}
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_panel_has_a_word_and_a_key_and_the_word_finds_it_again() {
        for panel in Panel::ALL {
            assert_eq!(Panel::of_word(panel.word()), Some(panel));
            assert!(!panel.key().is_empty() && !panel.label().is_empty());
        }
        assert_eq!(Panel::of_word("nothing"), None);
    }

    #[test]
    fn the_page_leads_to_every_other_panel() {
        for panel in Panel::ALL.into_iter().filter(|panel| *panel != Panel::Menu) {
            assert!(PANELS.iter().any(|(listed, _)| *listed == panel), "{panel:?}");
        }
    }
}
