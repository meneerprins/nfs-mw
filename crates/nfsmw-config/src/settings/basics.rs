//! The settings that matter before the first start. Each is one key of the config file with the few values that make sense to someone who
//! has not seen the game run yet; everything else stays in the game's own menus. The launcher shows them, and a test of the game reads
//! every value back.

use toml::{Table, Value};

use super::PRESET_KEYS;

/// One value of a setting: what the file says and what the player reads.
pub struct Choice {
    pub value: &'static str,
    pub label: &'static str,
}

/// One setting with its choices. The first is what the game does when the file says nothing.
pub struct Setting {
    pub key: &'static str,
    pub label: &'static str,
    pub help: &'static str,
    pub choices: &'static [Choice],
    /// The file keeps it as true or false.
    pub switch: bool,
}

const fn choice(value: &'static str, label: &'static str) -> Choice {
    Choice { value, label }
}

/// What the launcher shows, in this order.
pub const SETTINGS: [Setting; 6] = [
    Setting {
        key: "window_mode",
        label: "Window",
        help: "Borderless fills the screen and lets you switch to other programs at once.",
        choices: &[
            choice("windowed", "In a window"),
            choice("borderless", "Borderless"),
            choice("exclusive", "Full screen"),
        ],
        switch: false,
    },
    Setting {
        key: "resolution",
        label: "Resolution",
        help: "Native is the size of your screen.",
        choices: &[
            choice("native", "Native"),
            choice("1280x720", "720p"),
            choice("1920x1080", "1080p"),
            choice("2560x1440", "1440p"),
            choice("3840x2160", "4K"),
        ],
        switch: false,
    },
    Setting {
        key: "graphics_preset",
        label: "Graphics",
        help: "Low is for laptops and older cards. Fine-tune it later in the game: F8, or Options.",
        choices: &[
            choice("custom", "As set in the game"),
            choice("low", "Low"),
            choice("medium", "Medium"),
            choice("high", "High"),
        ],
        switch: false,
    },
    Setting {
        key: "max_fps",
        label: "Frame limit",
        help: "A limit keeps the graphics card cooler and quieter.",
        choices: &[
            choice("unlocked", "None"),
            choice("60", "60"),
            choice("120", "120"),
            choice("144", "144"),
            choice("240", "240"),
        ],
        switch: false,
    },
    Setting {
        key: "vsync",
        label: "Vertical sync",
        help: "On stops the picture from tearing. Off answers the controls a little faster.",
        choices: &[choice("true", "On"), choice("false", "Off")],
        switch: true,
    },
    Setting {
        key: "boot_to_menu",
        label: "Start with",
        help: "The films and title screen the game opens with, or the main menu at once.",
        choices: &[choice("false", "The intro"), choice("true", "The main menu")],
        switch: true,
    },
];

impl Setting {
    /// What the file says now, as text. `None` when it says nothing.
    pub fn read(&self, table: &Table) -> Option<String> {
        match table.get(self.key)? {
            Value::String(text) => Some(text.trim().to_ascii_lowercase()),
            Value::Boolean(on) => Some(on.to_string()),
            Value::Integer(number) => Some(number.to_string()),
            _ => None,
        }
    }

    /// The choice that is on, if the file's value is one of them.
    pub fn chosen(&self, table: &Table) -> Option<usize> {
        let Some(value) = self.read(table) else { return Some(0) };
        self.choices.iter().position(|choice| choice.value == value)
    }

    /// Put `choice` in the file's table. A graphics preset takes the place of the single settings it stands for, as in the game's menu.
    pub fn put(&self, table: &mut Table, choice: &Choice) {
        let value = match self.switch {
            true => Value::Boolean(choice.value == "true"),
            false => Value::String(choice.value.to_owned()),
        };
        if self.key == "graphics_preset" && choice.value != "custom" {
            PRESET_KEYS.iter().for_each(|key| drop(table.remove(*key)));
        }
        table.insert(self.key.to_owned(), value);
    }
}
