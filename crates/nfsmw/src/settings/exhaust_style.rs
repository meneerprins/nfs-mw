//! Shared cosmetic flame shape; colour overrides remain in the car preset.
use serde::{Deserialize, Serialize};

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

impl FlameKind {
    fn is_jet(&self) -> bool {
        *self == Self::Jet
    }
}

/// The usual value of the fireball's own sliders. It is left out of the file like the jet is.
const USUAL: u16 = 100;

fn is_usual(value: &u16) -> bool {
    *value == USUAL
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ExhaustStyle {
    /// Left out of the file for the jet, so that versions without the fireball keep reading it.
    #[serde(skip_serializing_if = "FlameKind::is_jet")]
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
    #[serde(skip_serializing_if = "is_usual")]
    pub core: u16,
    /// how much bigger it is as it lights,
    #[serde(skip_serializing_if = "is_usual")]
    pub blast: u16,
    /// how unevenly it burns,
    #[serde(skip_serializing_if = "is_usual")]
    pub pulse: u16,
    /// and how much light it throws on the car and the road.
    #[serde(skip_serializing_if = "is_usual")]
    pub glow: u16,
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
        }
    }
}

impl ExhaustStyle {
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
        ] {
            anyhow::ensure!((min..=max).contains(&value), "Exhaust {name} is outside {min}..={max}%");
        }
        Ok(())
    }
}

pub(super) fn parse(value: &toml::Value) -> Option<ExhaustStyle> {
    let result = value.clone().try_into::<ExhaustStyle>().map_err(anyhow::Error::from).and_then(|style| {
        style.validate()?;
        Ok(style)
    });
    match result {
        Ok(style) => Some(style),
        Err(error) => {
            log::warn!("ignoring exhaust_style: {error}");
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_flame_kind_is_stored_for_the_fireball_only() {
        let jet = toml::Value::try_from(ExhaustStyle::default()).unwrap();
        for field in ["kind", "core", "blast", "pulse", "glow"] {
            assert!(jet.get(field).is_none(), "versions without the fireball refuse unknown fields: {field}");
        }
        assert_eq!(parse(&jet), Some(ExhaustStyle::default()));
        let fireball = ExhaustStyle { kind: FlameKind::Fireball, glow: 150, ..Default::default() };
        let stored = toml::Value::try_from(fireball).unwrap();
        assert_eq!(stored.get("kind").and_then(toml::Value::as_str), Some("fireball"));
        assert_eq!(parse(&stored), Some(fireball));
    }
}
