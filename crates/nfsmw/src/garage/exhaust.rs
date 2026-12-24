//! Local enhanced-exhaust appearance, stored with an F6 car preset.
use crate::settings::FlameKind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExhaustSelection {
    pub root: [u8; 3],
    pub tail: [u8; 3],
    #[serde(skip_serializing)]
    pub kind: FlameKind,
    #[serde(skip_serializing)]
    pub length: u16,
    #[serde(skip_serializing)]
    pub width: u16,
    #[serde(skip_serializing)]
    pub brightness: u16,
    #[serde(skip_serializing)]
    pub density: u16,
    #[serde(skip_serializing)]
    pub flow: u16,
    #[serde(skip_serializing)]
    pub turbulence: u16,
    #[serde(skip_serializing)]
    pub curl: u16,
    #[serde(skip_serializing)]
    pub response: u16,
    #[serde(skip_serializing)]
    pub core: u16,
    #[serde(skip_serializing)]
    pub blast: u16,
    #[serde(skip_serializing)]
    pub pulse: u16,
    #[serde(skip_serializing)]
    pub glow: u16,
    #[serde(skip_serializing)]
    pub sparks: u16,
    #[serde(skip_serializing)]
    pub smoke: u16,
}

impl Default for ExhaustSelection {
    fn default() -> Self {
        let style = crate::settings::ExhaustStyle::default();
        Self {
            root: [90, 200, 255],
            tail: [247, 228, 172],
            kind: style.kind,
            length: style.length,
            width: style.width,
            brightness: style.brightness,
            density: style.density,
            flow: style.flow,
            turbulence: style.turbulence,
            curl: style.curl,
            response: style.response,
            core: style.core,
            blast: style.blast,
            pulse: style.pulse,
            glow: style.glow,
            sparks: style.sparks,
            smoke: style.smoke,
        }
    }
}

impl ExhaustSelection {
    /// Resolve release-relative percentages to the flame's original authoring units.
    /// A value of 100 reproduces the approved release appearance for each control.
    pub fn authored(&self) -> Self {
        let scale = |value: u16, baseline: u16| (f32::from(value) * f32::from(baseline) / 100.0).round() as u16;
        Self {
            length: scale(self.length, 64),
            width: scale(self.width, 62),
            brightness: scale(self.brightness, 150),
            density: scale(self.density, 137),
            flow: scale(self.flow, 155),
            turbulence: scale(self.turbulence, 45),
            curl: scale(self.curl, 27),
            response: scale(self.response, 200),
            ..self.clone()
        }
    }

    pub fn style(&self) -> crate::settings::ExhaustStyle {
        crate::settings::ExhaustStyle {
            kind: self.kind,
            length: self.length,
            width: self.width,
            brightness: self.brightness,
            density: self.density,
            flow: self.flow,
            turbulence: self.turbulence,
            curl: self.curl,
            response: self.response,
            core: self.core,
            blast: self.blast,
            pulse: self.pulse,
            glow: self.glow,
            sparks: self.sparks,
            smoke: self.smoke,
        }
    }

    pub fn set_style(&mut self, style: crate::settings::ExhaustStyle) {
        self.kind = style.kind;
        self.length = style.length;
        self.width = style.width;
        self.brightness = style.brightness;
        self.density = style.density;
        self.flow = style.flow;
        self.turbulence = style.turbulence;
        self.curl = style.curl;
        self.response = style.response;
        self.core = style.core;
        self.blast = style.blast;
        self.pulse = style.pulse;
        self.glow = style.glow;
        self.sparks = style.sparks;
        self.smoke = style.smoke;
    }
    pub fn validate(&self) -> anyhow::Result<()> {
        self.style().validate()
    }

    pub fn compact() -> Self {
        Self { length: 86, width: 97, brightness: 93, ..Self::default() }
    }

    pub fn aggressive() -> Self {
        Self { length: 156, width: 137, brightness: 117, density: 102, flow: 103, turbulence: 111, ..Self::default() }
    }

    /// A film street race: a blue heart in the pipe, violet and pink gas rolling off it.
    pub fn street() -> Self {
        Self { root: [70, 120, 255], tail: [255, 88, 190], kind: FlameKind::Fireball, ..Self::default() }
    }

    /// The same flame burning pink all through.
    pub fn hot_pink() -> Self {
        Self { root: [255, 120, 215], tail: [255, 42, 112], ..Self::street() }
    }

    /// Cold blue with a white heart, the closest to the game's own nitrous.
    pub fn ice() -> Self {
        Self { root: [70, 150, 255], tail: [60, 90, 255], ..Self::street() }
    }

    /// Orange fire with a blue root, like an over-rich engine.
    pub fn inferno() -> Self {
        Self { root: [90, 130, 255], tail: [255, 104, 22], ..Self::street() }
    }

    /// Violet and green, straight from a show car.
    pub fn toxic() -> Self {
        Self { root: [150, 80, 255], tail: [70, 255, 90], ..Self::street() }
    }

    /// The colours a fireball burns in. The kind of flame is shared by all cars and the colours are not, so a car that
    /// still has the colours of the plain jet takes the fireball's own.
    pub fn street_colours(&self) -> ([u8; 3], [u8; 3]) {
        let plain = Self::default();
        let street = Self::street();
        match (self.root, self.tail) == (plain.root, plain.tail) {
            true => (street.root, street.tail),
            false => (self.root, self.tail),
        }
    }
}
