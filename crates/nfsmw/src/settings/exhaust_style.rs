//! Shared cosmetic flame shape; colour overrides remain in the car preset.
use serde::{Deserialize, Serialize};
use toml::{Table, Value};

/// The shape of the nitrous flame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FlameKind {
    /// A thin, straight jet.
    #[default]
    Jet,
    /// A fat, rolling ball of burning gas.
    Fireball,
}

/// The usual value of the fireball's own sliders.
const USUAL: u16 = 100;

/// The fireball's part of the style has its own table in the file. Versions without the fireball refuse a whole
/// `exhaust_style` with a field they do not know, but keep a table they do not know as it is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
struct Fireball {
    kind: FlameKind,
    core: u16,
    blast: u16,
    pulse: u16,
    glow: u16,
    sparks: u16,
    smoke: u16,
}

impl Default for Fireball {
    fn default() -> Self {
        ExhaustStyle::default().fireball()
    }
}

const STYLE: &str = "exhaust_style";
const FIREBALL: &str = "fireball_exhaust";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExhaustStyle {
    #[serde(skip_serializing)]
    pub kind: FlameKind,
    pub length: u16,
    pub width: u16,
    pub brightness: u16,
    pub density: u16,
    pub flow: u16,
    pub turbulence: u16,
    pub curl: u16,
    pub response: u16,
    /// The fireball's own: how white-hot its inside burns,
    #[serde(skip_serializing)]
    pub core: u16,
    /// how much bigger it is as it lights,
    #[serde(skip_serializing)]
    pub blast: u16,
    /// how unevenly it burns,
    #[serde(skip_serializing)]
    pub pulse: u16,
    /// how much light it throws on the car and the road,
    #[serde(skip_serializing)]
    pub glow: u16,
    /// how many sparks fly out of the pipes,
    #[serde(skip_serializing)]
    pub sparks: u16,
    /// and how thick its puffs of smoke are.
    #[serde(skip_serializing)]
    pub smoke: u16,
}

impl Default for ExhaustStyle {
    fn default() -> Self {
        Self {
            kind: FlameKind::Jet,
            length: 130,
            width: 100,
            brightness: 135,
            density: 100,
            flow: 118,
            turbulence: 97,
            curl: 100,
            response: 115,
            core: USUAL,
            blast: USUAL,
            pulse: USUAL,
            glow: USUAL,
            sparks: USUAL,
            smoke: USUAL,
        }
    }
}

impl ExhaustStyle {
    fn fireball(&self) -> Fireball {
        let Self { kind, core, blast, pulse, glow, sparks, smoke, .. } = *self;
        Fireball { kind, core, blast, pulse, glow, sparks, smoke }
    }

    fn with_fireball(self, own: Fireball) -> Self {
        let Fireball { kind, core, blast, pulse, glow, sparks, smoke } = own;
        Self { kind, core, blast, pulse, glow, sparks, smoke, ..self }
    }

    pub(super) fn write(&self, table: &mut Table) -> anyhow::Result<()> {
        self.validate()?;
        table.insert(STYLE.to_owned(), Value::try_from(self)?);
        table.insert(FIREBALL.to_owned(), Value::try_from(self.fireball())?);
        Ok(())
    }

    pub fn validate(&self) -> anyhow::Result<()> {
        for (name, value, min, max) in [
            ("length", self.length, 0, 200),
            ("width", self.width, 0, 200),
            ("brightness", self.brightness, 0, 200),
            ("density", self.density, 0, 200),
            ("flow", self.flow, 0, 200),
            ("turbulence", self.turbulence, 0, 200),
            ("curl", self.curl, 0, 200),
            ("motion response", self.response, 0, 200),
            ("core heat", self.core, 0, 200),
            ("ignition blast", self.blast, 0, 200),
            ("pulsing", self.pulse, 0, 200),
            ("light", self.glow, 0, 200),
            ("sparks", self.sparks, 0, 200),
            ("smoke puffs", self.smoke, 0, 200),
        ] {
            anyhow::ensure!((min..=max).contains(&value), "Exhaust {name} is outside {min}..={max}%");
        }
        Ok(())
    }
}

pub(super) fn parse(table: &Table) -> Option<ExhaustStyle> {
    let stored = table.get(STYLE);
    let style = stored.and_then(|value| read::<ExhaustStyle>(value, STYLE)).filter(|style| usable(style, STYLE));
    // The first version kept these fields in `exhaust_style`. Writing takes them out, so where they are still found they
    // are the latest.
    let old_place = stored.is_some_and(|value| fireball_fields().iter().any(|name| value.get(*name).is_some()));
    if old_place && style.is_some() {
        return style;
    }
    let Some(own) = table.get(FIREBALL).and_then(|value| read::<Fireball>(value, FIREBALL)) else { return style };
    let whole = style.unwrap_or_default().with_fireball(own);
    match usable(&whole, FIREBALL) {
        true => Some(whole),
        false => style,
    }
}

fn fireball_fields() -> [&'static str; 7] {
    ["kind", "core", "blast", "pulse", "glow", "sparks", "smoke"]
}

fn read<T: serde::de::DeserializeOwned>(value: &Value, name: &str) -> Option<T> {
    value.clone().try_into().inspect_err(|error| log::warn!("ignoring {name}: {error}")).ok()
}

fn usable(style: &ExhaustStyle, name: &str) -> bool {
    style.validate().inspect_err(|error| log::warn!("ignoring {name}: {error}")).is_ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    const CUSTOM: ExhaustStyle = ExhaustStyle {
        kind: FlameKind::Fireball,
        length: 90,
        width: 100,
        brightness: 135,
        density: 100,
        flow: 118,
        turbulence: 97,
        curl: 100,
        response: 115,
        core: 100,
        blast: 100,
        pulse: 100,
        glow: 150,
        sparks: 40,
        smoke: 100,
    };

    #[test]
    fn versions_without_the_fireball_keep_the_rest_of_the_style() {
        let mut table = Table::new();
        CUSTOM.write(&mut table).unwrap();
        let shared = table[STYLE].as_table().unwrap();
        assert!(fireball_fields().iter().all(|name| !shared.contains_key(*name)), "they refuse unknown fields");
        assert_eq!(shared.len(), 8);
        assert_eq!(parse(&table), Some(CUSTOM));
        // Such a version writes its own table and leaves the other one alone.
        table[STYLE].as_table_mut().unwrap().insert("length".into(), Value::Integer(70));
        assert_eq!(parse(&table), Some(ExhaustStyle { length: 70, ..CUSTOM }));
        table.remove(STYLE);
        assert_eq!(parse(&table), Some(ExhaustStyle { length: 130, ..CUSTOM }));
    }

    #[test]
    fn the_old_place_is_read_until_the_next_write() {
        let mut table: Table =
            "[exhaust_style]\nkind = \"fireball\"\nlength = 90\nglow = 150\nsparks = 40".parse().unwrap();
        assert_eq!(parse(&table), Some(CUSTOM));
        parse(&table).unwrap().write(&mut table).unwrap();
        assert!(table[STYLE].get("kind").is_none());
        assert_eq!(parse(&table), Some(CUSTOM));
        ExhaustStyle::default().write(&mut table).unwrap();
        assert_eq!(parse(&table), Some(ExhaustStyle::default()), "back to the jet");
        assert_eq!(parse(&Table::new()), None);
    }

    #[test]
    fn a_bad_fireball_table_does_not_take_the_style_with_it() {
        let table = "[exhaust_style]\nlength = 90\n[fireball_exhaust]\nglow = 900".parse().unwrap();
        assert_eq!(parse(&table), Some(ExhaustStyle { length: 90, ..Default::default() }));
    }
}
