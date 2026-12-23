//! Traffic on or off, and putting a car of choice on the road.
use super::Ask;
use super::kit::{self, Asked, Entry, Fmt};
use crate::devtools::car_list::{Kind, kind_of};
use crate::extra_options::State;

/// Whether a folder holds parts that cars share: it has a model of its own but is no car.
fn is_part(folder: &str) -> bool {
    ["WHEELS", "BRAKES", "PLATES", "ROOF"].contains(&folder) || folder.starts_with("SPOILER")
}

/// Which cars the list shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Group {
    #[default]
    Traffic,
    Police,
    Player,
}

impl Group {
    const ALL: [Self; 3] = [Self::Traffic, Self::Police, Self::Player];

    fn name(self) -> &'static str {
        match self {
            Self::Traffic => "Traffic",
            Self::Police => "Police",
            Self::Player => "Racing",
        }
    }

    fn of(kind: &Kind) -> Self {
        match kind {
            Kind::Police | Kind::ModPolice(_) => Self::Police,
            Kind::Racing | Kind::ModPlayer | Kind::ModBoth(_) => Self::Player,
            Kind::Other | Kind::ModTraffic(_) => Self::Traffic,
        }
    }
}

/// A car of the list.
struct Listed {
    group: Group,
    folder: String,
    entry: Entry,
}

/// How the list places a car, and the cars of the install, read once.
pub(in crate::devtools) struct Spawner {
    group: Group,
    oncoming: bool,
    metres: f32,
    cars: Option<Vec<Listed>>,
}

impl Default for Spawner {
    fn default() -> Self {
        Self { group: Group::default(), oncoming: false, metres: 40.0, cars: None }
    }
}

impl Spawner {
    pub(in crate::devtools) fn loaded(&self) -> bool {
        self.cars.is_some()
    }

    /// Read the cars of the install, the first time the panel is up. `names`: folders and what the game calls the car.
    pub(in crate::devtools) fn load(&mut self, dir: Option<&game_install::GameDir>, names: &[(String, String)]) {
        let Some(dir) = dir.filter(|_| self.cars.is_none()) else { return };
        let tables = nfsmw_data::car::CarTables::load(dir).ok();
        let cars = nfsmw_data::car::list(dir).into_iter().filter(|folder| !is_part(folder));
        let mut cars: Vec<Listed> = cars
            .map(|folder| {
                let named = names.iter().find(|(of, _)| *of == folder).map(|(_, name)| name.as_str());
                let entry = match named.or_else(|| nfsmw_data::car::mods::display_name(&folder)) {
                    Some(name) => Entry { name: name.to_owned(), detail: folder.clone(), ..Default::default() },
                    None => Entry { name: folder.clone(), ..Default::default() },
                };
                Listed { group: Group::of(&kind_of(&folder, tables.as_ref())), folder, entry }
            })
            .collect();
        cars.sort_by_cached_key(|car| car.entry.name.to_lowercase());
        self.cars = Some(cars);
    }

    /// The console line that puts `car` on the road.
    fn command(&self, car: &str) -> String {
        if self.group == Group::Police {
            return format!("pursuit cop {car}");
        }
        let way = match self.oncoming {
            true => " oncoming",
            false => "",
        };
        format!("traffic spawn {car} {:.0}{way}", self.metres)
    }
}

pub(super) fn show(ui: &mut egui::Ui, state: &mut State, spawner: &mut Spawner, asks: &mut Vec<Ask>) {
    kit::heading(ui, "Traffic");
    let mut traffic = !state.testing.traffic_off;
    let help = "Off empties the roads at once. How busy they are is set in Graphics, Traffic.";
    if kit::toggle(ui, "Traffic", &mut traffic, true, help) {
        state.testing.traffic_off = !traffic;
    }
    kit::heading(ui, "Put a car on the road");
    kit::pick_named(ui, "Cars", &mut spawner.group, &Group::ALL, None, |group| group.name().to_owned(), "");
    let police = spawner.group == Group::Police;
    let why = "Police cars come 40 m ahead of you, and join a running pursuit.";
    kit::needs(ui, !police, why, |ui| {
        let name = |oncoming: &bool| match oncoming {
            true => "Towards me".to_owned(),
            false => "Same way".to_owned(),
        };
        kit::pick_named(ui, "Drives", &mut spawner.oncoming, &[false, true], false, name, "");
        kit::slider(ui, "Ahead of me", &mut spawner.metres, 10.0..=250.0, 40.0, Fmt::unit(" m"), "");
    });
    let Some(cars) = &spawner.cars else {
        kit::note(ui, "The cars of the install are not read yet.");
        return;
    };
    let cars: Vec<&Listed> = cars.iter().filter(|car| car.group == spawner.group).collect();
    let entries: Vec<Entry> = cars.iter().map(|car| car.entry.clone()).collect();
    let help = "It comes on the nearest lane as soon as it is loaded: a few seconds the first time.";
    if let Some(Asked::Take(at)) = kit::list(ui, "spawn", &entries, help) {
        asks.push(Ask::Command(spawner.command(&cars[at].folder)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_police_car_is_asked_of_the_pursuit_and_the_others_of_the_traffic() {
        let mut spawner = Spawner { metres: 80.4, oncoming: true, ..Default::default() };
        assert_eq!(spawner.command("VAN"), "traffic spawn VAN 80 oncoming");
        spawner.oncoming = false;
        assert_eq!(spawner.command("VAN"), "traffic spawn VAN 80");
        spawner.group = Group::Police;
        assert_eq!(spawner.command("COPSUV"), "pursuit cop COPSUV");
    }

    #[test]
    fn cars_stand_under_what_they_do() {
        assert_eq!(Group::of(&Kind::ModPolice(String::new())), Group::Police);
        assert_eq!(Group::of(&Kind::ModBoth(String::new())), Group::Player);
        assert_eq!(Group::of(&Kind::Other), Group::Traffic);
    }
}
