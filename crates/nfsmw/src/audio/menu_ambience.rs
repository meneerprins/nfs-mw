//! Background loop for the front end. See docs/specs/menu-ambience.md.
use super::{
    Audio,
    radio::{
        feeder,
        stream::{StreamData, StreamHandle},
    },
    volume,
};
use ea_audio::mus::{
    Mpf,
    graph::{Graph, NodeKind},
};
use game_install::GameDir;
use kira::Tween;
use std::time::Duration;

const MENU_EVENT: u32 = 0x0146_eda3;

#[derive(Default)]
pub(super) struct Bed {
    playing: Option<StreamHandle>,
    failed: bool,
    level: Option<f32>,
}

fn open(dir: &GameDir) -> Result<StreamData, String> {
    let bytes = dir.read("SOUND/PFDATA/MW_Music.mpf").map_err(|e| e.to_string())?;
    let graph = Graph::parse(&bytes).map_err(|e| e.to_string())?;
    let map = Mpf::parse(&bytes).map_err(|e| e.to_string())?;
    let node = graph
        .event(MENU_EVENT)
        .and_then(|event| {
            event.actions.iter().filter_map(|a| a.branch_node()).find(|&index| {
                graph.nodes.get(index).is_some_and(|node| node.section == 6 && node.kind == NodeKind::Head)
            })
        })
        .ok_or("front-end ambience is missing")?;
    let chain = map.chain(&graph, node, 64).map_err(|e| e.to_string())?;
    if chain.segments.is_empty() || chain.segments.iter().any(|s| graph.nodes[s.node].part as usize != node) {
        return Err("unrecognized front-end ambience chain".into());
    }
    let file = dir.resolve("SOUND/PFDATA/MW_Music.mus").ok_or("music stream file missing")?;
    let started = feeder::start_mode(file, map.into(), chain.into(), true)?;
    Ok(StreamData { blocks: started.blocks, sample_rate: started.sample_rate })
}

impl Audio {
    pub(super) fn update_menu_ambience(&mut self, menus: bool) {
        if !menus {
            self.menu_bed.playing = None;
            self.menu_bed.level = None;
            return;
        }
        let song = self.volumes.music > 0.001 && self.now_playing().is_some_and(|now| !now.paused);
        let target = self.stream_levels.menu_ambience() * if song { 0.20 } else { 1.0 };
        let Some(out) = self.output.as_mut() else { return };
        let bed = &mut self.menu_bed;
        if bed.failed {
            return;
        }
        if bed.level != Some(target) {
            let duration = if bed.level.is_none() { Duration::ZERO } else { Duration::from_millis(300) };
            out.ambience.set_volume(volume::decibels(target), Tween { duration, ..Default::default() });
            bed.level = Some(target);
        }
        if bed.playing.is_some() {
            return;
        }
        match open(&self.dir).and_then(|data| out.ambience.play(data).map_err(|e| e.to_string())) {
            Ok(voice) => {
                voice.set_fade_out(0.18);
                bed.playing = Some(voice);
                log::info!("menu ambience: playing installed stream at gain {target}");
            }
            Err(error) => {
                bed.failed = true;
                log::warn!("menu ambience unavailable: {error}");
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "requires installed audio"]
    fn installed_menu_ambience_plays_in_the_effects_mix_and_stops_on_exit() {
        let dir = GameDir::open(std::env::var_os("NFSMW_GAME_DIR").unwrap()).unwrap();
        let mut audio = Audio::replay(dir, 48000);
        audio.set_volumes(super::super::Volumes { music: 0.0, ..Default::default() });
        audio.update_stream_levels(true, Default::default(), 1.0 / 60.0);
        audio.update_menu_ambience(true);
        assert!(audio.menu_bed.playing.is_some());
        let mut peak = 0.0_f32;
        for _ in 0..80 {
            std::thread::sleep(Duration::from_millis(1));
            audio.update_menu_ambience(true);
            for s in audio.render_replay(800) {
                peak = peak.max(s.abs());
            }
        }
        eprintln!("menu ambience gain {:?} peak {peak}", audio.menu_bed.level);
        assert!(peak > 0.0001 && peak < 1.0);
        assert!(audio.menu_bed.playing.as_ref().unwrap().position_secs() > 0.5);
        audio.update_menu_ambience(false);
        for _ in 0..24 {
            audio.render_replay(800);
        }
        assert!(audio.render_replay(800).iter().all(|v| v.abs() < 0.00001));
    }
}
