//! Reading Carbon's sections as this world's.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use anyhow::{Context, Result};
use blackbox_collision::CollisionPack;
use blackbox_streaming::StreamingSection;

use super::bridge::{self, Bridge};
use super::part::Part;
use super::{backdrop, backs, breakers, model, parked, place, props};
use crate::world::SectionData;
use crate::world::section::{Format, parse_with};

/// The models of Carbon's sky, which would take the place of this game's in the shared sets, and those of the elevated
/// railway, which are not.
const SKY: &str = "SKY";
const RAILWAY: &str = "SKYTRAIN";

/// The sections Carbon adds to the world index, by index.
pub struct CarbonSections {
    /// Index of the first of them in `WorldIndex::sections`.
    first: usize,
    sections: Vec<StreamingSection>,
    /// The numbers of those that belong to the canyon.
    canyon: HashSet<i16>,
    collision: HashMap<i16, CollisionPack>,
    stream: PathBuf,
    /// Made here, not read: the last of them.
    bridge: Bridge,
    /// The keys of the collections the placements of the breakers take (`breakers/`).
    breakers: HashSet<u32>,
}

impl CarbonSections {
    pub(super) fn new(
        first: usize,
        sections: Vec<StreamingSection>,
        canyon: HashSet<i16>,
        collision: HashMap<i16, CollisionPack>,
        stream: PathBuf,
        bridge: Bridge,
    ) -> Self {
        Self { first, sections, canyon, collision, stream, bridge, breakers: HashSet::new() }
    }

    /// The same, with the placements of the breakers taking `adopted`, the keys of Carbon's own collections.
    pub(super) fn with_breakers(self, adopted: HashSet<u32>) -> Self {
        Self { breakers: adopted, ..self }
    }

    /// Whether section `index` of the world is Carbon's.
    pub fn holds(&self, index: usize) -> bool {
        index >= self.first
    }

    /// Makes room for the exit to Palmont in one of Rockport's sections.
    pub fn clear_rockport(&self, data: &mut SectionData) {
        bridge::clear(data);
        self.clear_collision(&mut data.collision);
    }

    /// The same for the collision of one of them alone.
    pub fn clear_collision(&self, packs: &mut [CollisionPack]) {
        for pack in packs {
            bridge::clear_collision(pack);
        }
    }

    fn section(&self, index: usize) -> Result<&StreamingSection> {
        index.checked_sub(self.first).and_then(|i| self.sections.get(i)).context("no such section of Carbon's")
    }

    fn is_bridge(&self, index: usize) -> bool {
        index == self.first + self.sections.len()
    }

    /// The static collision of section `index`.
    pub fn collision(&self, index: usize) -> Result<Vec<CollisionPack>> {
        if self.is_bridge(index) {
            return Ok(vec![self.bridge.collision.clone()]);
        }
        Ok(self.collision.get(&self.section(index)?.number).cloned().into_iter().collect())
    }

    /// Reads and parses section `index`, moved into this world.
    pub fn load(&self, index: usize) -> Result<SectionData> {
        if self.is_bridge(index) {
            return Ok(self.bridge(index));
        }
        let section = self.section(index)?;
        let mut bytes = vec![0; section.size as usize];
        let mut file = File::open(&self.stream).with_context(|| format!("opening {}", self.stream.display()))?;
        file.seek(SeekFrom::Start(u64::from(section.file_offset)))?;
        file.read_exact(&mut bytes).with_context(|| format!("reading section {}", section.name))?;
        let format = Format {
            solids: &blackbox_solid::layout::CARBON,
            scenery: &blackbox_scenery::layout::CARBON,
            emitters: false,
        };
        let mut data =
            parse_with(index, &bytes, &format).with_context(|| format!("parsing section {}", section.name))?;
        data.solids.retain(|solid| !solid.name.starts_with(SKY) || solid.name.starts_with(RAILWAY));
        let part = Part::of(section.number, &self.canyon);
        data.solids.iter_mut().for_each(|s| model::adapt(s, part));
        data.scenery.iter_mut().for_each(|s| place::scenery(s, part));
        data.scenery.iter_mut().for_each(parked::scenery);
        data.solids.iter_mut().for_each(parked::solid);
        data.spawners.iter_mut().for_each(|s| place::spawner(s, part));
        for spawner in &mut data.spawners {
            if !breakers::adopt(&self.breakers, spawner) {
                props::react(spawner);
            }
        }
        data.solids.iter_mut().for_each(|s| backdrop::cut(s, part));
        data.solids.iter_mut().for_each(backs::close);
        bridge::clear(&mut data);
        data.collision = self.collision(index)?;
        Ok(data)
    }

    fn bridge(&self, index: usize) -> SectionData {
        SectionData {
            index,
            solids: self.bridge.solids.clone(),
            textures: Vec::new(),
            decoded: Vec::new(),
            anims: Vec::new(),
            scrolls: Vec::new(),
            scenery: vec![self.bridge.scenery.clone()],
            spawners: Vec::new(),
            emitters: Vec::new(),
            collision: vec![self.bridge.collision.clone()],
            prepared: None,
        }
    }
}
