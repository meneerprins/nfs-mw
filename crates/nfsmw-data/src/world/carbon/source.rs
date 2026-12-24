//! Reading Carbon's sections as this world's.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;

use anyhow::{Context, Result};
use blackbox_collision::CollisionPack;
use blackbox_streaming::StreamingSection;

use super::bridge::{self, Bridge};
use super::{model, parked, place, props};
use crate::world::SectionData;
use crate::world::section::{Format, parse_with};

/// The models of Carbon's sky, which would take the place of this game's in the shared sets.
const SKY: &str = "SKY";

/// The sections Carbon adds to the world index, by index.
pub struct CarbonSections {
    /// Index of the first of them in `WorldIndex::sections`.
    first: usize,
    sections: Vec<StreamingSection>,
    collision: HashMap<i16, CollisionPack>,
    stream: PathBuf,
    /// Made here, not read: the last of them.
    bridge: Bridge,
}

impl CarbonSections {
    pub(super) fn new(
        first: usize,
        sections: Vec<StreamingSection>,
        collision: HashMap<i16, CollisionPack>,
        stream: PathBuf,
        bridge: Bridge,
    ) -> Self {
        Self { first, sections, collision, stream, bridge }
    }

    /// Whether section `index` of the world is Carbon's.
    pub fn holds(&self, index: usize) -> bool {
        index >= self.first
    }

    /// Opens the way onto the bridge in the collision of one of Rockport's sections.
    pub fn open_rockport(&self, packs: &mut [CollisionPack]) {
        if packs.iter_mut().map(bridge::open_road).filter(|opened| *opened).count() > 0 {
            log::info!("Carbon: the end of Rockport's closed road is open");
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
        data.solids.retain(|solid| !solid.name.starts_with(SKY));
        data.solids.iter_mut().for_each(model::adapt);
        data.scenery.iter_mut().for_each(place::scenery);
        data.scenery.iter_mut().for_each(parked::scenery);
        data.solids.iter_mut().for_each(parked::solid);
        data.spawners.iter_mut().for_each(place::spawner);
        data.spawners.iter_mut().for_each(props::react);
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
