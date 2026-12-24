//! What a press does: file dialogs, saving, copying, the mods, the update check and the start of the game.

use std::path::{Path, PathBuf};
use std::process::Command;

use eframe::egui::{Context, ViewportCommand};
use nfsmw_config::modding::other_games::{self, KNOWN};
use nfsmw_config::settings::basics::{Choice, Setting};

use crate::app::{App, Done, Pick};
use crate::choices;
use crate::game_files;
use crate::job::{Job, take};
use crate::ui::dialog::Dialog;
use crate::ui::widgets::Mark;
use crate::updates::{self, Source};
use crate::{import, library, mod_files, play};

impl App {
    /// Tell the player how something went.
    fn say<T, E: std::fmt::Display>(&mut self, result: Result<T, E>, good: &str) -> Option<T> {
        match result {
            Ok(value) => {
                self.message = (!good.is_empty()).then(|| (Mark::Good, good.to_owned()));
                Some(value)
            }
            Err(error) => {
                self.message = Some((Mark::Bad, format!("{error:#}")));
                None
            }
        }
    }

    /// Open the system's own dialog, on a thread, since it waits for the player.
    pub fn pick(&mut self, ctx: &Context, pick: Pick) {
        if self.picking.is_some() {
            return;
        }
        let start = match pick {
            Pick::Game | Pick::Other(_) => self.game_dir().and_then(Path::parent).map(Path::to_path_buf),
            Pick::ModsFolder => Some(self.paths.mods(self.own.mods_dir.as_deref())),
            _ => None,
        };
        let job = Job::start(ctx, move |_| {
            let title = match pick {
                Pick::Game => "The folder of Need for Speed: Most Wanted (2005)",
                Pick::Discs => "The images of your PC discs (pick all of them)",
                Pick::CopyTo => "The folder to copy the game to",
                Pick::Other(at) => KNOWN[at].name,
                Pick::ModsFolder => "The folder with your mods",
                Pick::ModFolder => "The folder of the mod",
                Pick::ModArchive => "The mod's zip archive",
            };
            let mut dialog = rfd::FileDialog::new().set_title(title);
            if let Some(start) = start.filter(|start| start.is_dir()) {
                dialog = dialog.set_directory(start);
            }
            let one = |path: Option<PathBuf>| path.into_iter().collect::<Vec<_>>();
            match pick {
                Pick::Discs => dialog.add_filter("Disc images", &["iso"]).pick_files().unwrap_or_default(),
                Pick::ModArchive => one(dialog.add_filter("Zip archives", &["zip"]).pick_file()),
                _ => one(dialog.pick_folder()),
            }
        });
        self.picking = Some((pick, job));
    }

    /// Take the results of what the player started.
    pub fn collect_actions(&mut self, ctx: &Context) {
        let mut picked = None;
        if let Some((pick, job)) = self.picking.take() {
            let mut slot = Some(job);
            picked = take(&mut slot).map(|paths| (pick, paths));
            self.picking = slot.map(|job| (pick, job));
        }
        if let Some((pick, paths)) = picked.filter(|(_, paths)| !paths.is_empty()) {
            self.picked(ctx, pick, paths);
        }
        if let Some(result) = take(&mut self.importing)
            && let Some(dir) = self.say(result, "The game is copied and ready.")
        {
            self.use_game(ctx, &dir);
        }
        if let Some(result) = take(&mut self.looking)
            && let Some(found) = self.say(result, "")
        {
            self.dialog = Some(Dialog::Add(found));
        }
        if let Some(result) = take(&mut self.adding) {
            if let Some(done) = self.say(result, "") {
                self.message = Some((Mark::Good, done.told().to_owned()));
                if let Done::Added(id) = done {
                    self.mods.chosen = Some(id);
                }
            }
            self.read_library(ctx);
        }
    }

    fn picked(&mut self, ctx: &Context, pick: Pick, mut paths: Vec<PathBuf>) {
        let path = paths[0].clone();
        match pick {
            Pick::Game => self.use_game(ctx, &path),
            Pick::Discs => {
                paths.sort();
                self.discs = paths;
                self.pick(ctx, Pick::CopyTo);
            }
            Pick::CopyTo => self.dialog = Some(Dialog::Copy(path)),
            Pick::Other(at) => {
                let folder = path.display().to_string();
                let saved = other_games::save(&self.paths.config, &KNOWN[at], &folder);
                if let Some(place) = self.say(saved, "")
                    && place.found().is_some()
                    && KNOWN[at].id == "nfsc"
                {
                    self.join_carbon(true);
                }
                self.reload(ctx);
            }
            Pick::ModsFolder => {
                self.own.mods_dir = Some(path);
                self.save_own(ctx);
            }
            Pick::ModFolder | Pick::ModArchive => self.look_at_mod(ctx, path),
        }
    }

    /// Make the game in `picked` the one to play.
    pub fn use_game(&mut self, ctx: &Context, picked: &Path) {
        let install = game_files::assess_picked(picked);
        if !install.is_ready() {
            self.message = Some((Mark::Bad, format!("{}: {}", install.dir.display(), install.told())));
            return;
        }
        let saved = choices::save_game_dir(&self.paths.config, &install.dir);
        self.say(saved, "");
        self.reload(ctx);
    }

    pub fn copy_discs(&mut self, ctx: &Context, into: PathBuf) {
        let discs = self.discs.clone();
        self.message = None;
        self.importing = Some(Job::start(ctx, move |progress| {
            import::run(&discs, &into, progress).map_err(|error| format!("The game is not copied: {error:#}"))
        }));
    }

    /// Put Carbon's city on the map, or take it off.
    pub fn join_carbon(&mut self, on: bool) {
        let place = other_games::find(
            &crate::config::read(&self.paths.config).unwrap_or_default(),
            &|name| std::env::var(name).ok(),
            self.game_dir().unwrap_or(Path::new("")),
        );
        let folder =
            place.iter().find(|place| place.game.id == "nfsc").and_then(|place| place.found()).map(Path::to_path_buf);
        let Some(folder) = folder else { return };
        let saved = choices::save_carbon(&self.paths.config, on, &folder);
        self.say(saved, "");
    }

    pub fn set(&mut self, ctx: &Context, setting: &Setting, choice: &Choice) {
        let saved = choices::save(&self.paths.config, setting, choice);
        self.say(saved, "");
        self.reload(ctx);
    }

    pub fn save_own(&mut self, ctx: &Context) {
        let saved = self.own.save(&self.paths.launcher, &self.build);
        self.say(saved, "");
        self.read_library(ctx);
    }

    pub fn toggle_mod(&mut self, ctx: &Context, id: &str) {
        let library = std::rc::Rc::clone(&self.library);
        self.say(library.toggle(id), "");
        self.read_library(ctx);
    }

    pub fn move_mod(&mut self, ctx: &Context, from: usize, to: usize) {
        let library = std::rc::Rc::clone(&self.library);
        self.say(library.shift(&self.paths.config, from, to), "");
        self.read_library(ctx);
    }

    /// Give every mod its own place back.
    pub fn forget_order(&mut self, ctx: &Context) {
        let saved = nfsmw_config::modding::priority::save(&self.paths.config, &Default::default());
        self.say(saved, "The mods are in their own order again.");
        self.read_library(ctx);
    }

    pub fn set_mod(&mut self, ctx: &Context, id: &str, setting: &blackbox_modding::host::Setting, value: f32) {
        let saved = library::save_setting(&self.paths.config, id, setting, value);
        self.say(saved, "");
        self.read_library(ctx);
    }

    fn look_at_mod(&mut self, ctx: &Context, path: PathBuf) {
        self.looking = Some(Job::start(ctx, move |_| mod_files::look(&path).map_err(|error| format!("{error:#}"))));
    }

    pub fn add_mod(&mut self, ctx: &Context, found: mod_files::Found) {
        let mods = self.paths.mods(self.own.mods_dir.as_deref());
        self.adding = Some(Job::start(ctx, move |progress| {
            let added = mod_files::add(&found, &mods, progress).map(|_| Done::Added(found.id.clone()));
            added.map_err(|error| format!("{} is not added: {error:#}", found.name))
        }));
    }

    pub fn remove_mod(&mut self, ctx: &Context, dir: PathBuf) {
        self.mods.chosen = None;
        // The recycle bin can take a while.
        self.adding = Some(Job::start(ctx, move |_| {
            mod_files::remove(&dir)
                .map(|()| Done::Removed)
                .map_err(|error| format!("The mod is not removed: {error:#}"))
        }));
    }

    /// Files dropped on the window: a mod, or the game's folder.
    pub fn take_dropped(&mut self, ctx: &Context) {
        let dropped = ctx.input(|input| input.raw.dropped_files.first().map(|file| file.path().to_path_buf()));
        let Some(path) = dropped.filter(|_| self.dialog.is_none()) else { return };
        if path.is_dir() && game_files::assess_picked(&path).is_ready() {
            return self.use_game(ctx, &path);
        }
        if path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("iso")) {
            return self.picked(ctx, Pick::Discs, vec![path]);
        }
        self.page = crate::app::Page::Mods;
        self.look_at_mod(ctx, path);
    }

    pub fn check_updates(&mut self, ctx: &Context) {
        let build = self.build.clone();
        let source = Source { repository: self.repository.trim().to_owned(), follow: self.follow.trim().to_owned() };
        self.checking =
            Some(Job::start(ctx, move |_| updates::check(&source, &build).map_err(|error| format!("{error:#}"))));
    }

    pub fn play(&mut self, ctx: &Context) {
        self.failure = None;
        let started = play::start(&self.paths, &self.own, self.is_shot());
        if let Some(running) = self.say(started, "") {
            self.running = Some(running);
            self.setup = None;
            ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
        }
    }
}

/// Show a folder, or a page of the project's site, in the system's own program.
pub fn open(target: &str) {
    let is_page = target.starts_with("https://github.com/");
    if !is_page && !Path::new(target).is_dir() {
        return;
    }
    let program = if cfg!(windows) { "explorer.exe" } else { "xdg-open" };
    if let Err(error) = Command::new(program).arg(target).spawn() {
        log::warn!("cannot open {target}: {error}");
    }
}
