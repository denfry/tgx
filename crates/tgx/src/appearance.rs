//! Appearance settings (UI spec §2.4): mode, a preset per mode, accent, bubble
//! shape and text size. Persisted as JSON next to the TDLib directory and
//! resolved here into the token values the Slint `Theme` global displays.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    #[default]
    System,
    Light,
    Dark,
}

impl Mode {
    pub fn from_index(i: i32) -> Mode {
        match i {
            1 => Mode::Light,
            2 => Mode::Dark,
            _ => Mode::System,
        }
    }
    pub fn index(self) -> i32 {
        match self {
            Mode::System => 0,
            Mode::Light => 1,
            Mode::Dark => 2,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub mode: Mode,
    pub light_preset: String,
    pub dark_preset: String,
    /// 0 keeps the preset's own accent, 1.. picks from `ACCENTS`.
    pub accent: usize,
    pub radius: u32,
    pub font: u32,
    pub tails: bool,
    pub auto_update: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            mode: Mode::System,
            light_preset: "day".into(),
            dark_preset: "night".into(),
            accent: 0,
            radius: 14,
            font: 14,
            tails: true,
            auto_update: true,
        }
    }
}

pub const RADIUS: (u32, u32) = (2, 22);
pub const FONT: (u32, u32) = (12, 18);

impl Settings {
    /// Clamps values a hand-edited file could put out of range.
    pub fn sanitized(mut self) -> Self {
        self.radius = self.radius.clamp(RADIUS.0, RADIUS.1);
        self.font = self.font.clamp(FONT.0, FONT.1);
        if self.accent > ACCENTS.len() {
            self.accent = 0;
        }
        if preset(&self.light_preset).is_none_or(|p| p.dark) {
            self.light_preset = "day".into();
        }
        if preset(&self.dark_preset).is_none_or(|p| !p.dark) {
            self.dark_preset = "night".into();
        }
        self
    }

    pub fn load(path: &Path) -> Settings {
        std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Settings>(&s).ok())
            .unwrap_or_default()
            .sanitized()
    }

    /// Writes through a temporary file so a crash never leaves half a file.
    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("json.tmp");
        let body = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        std::fs::write(&tmp, body)?;
        std::fs::rename(&tmp, path)
    }

    /// The preset in effect for the current mode.
    pub fn palette(&self, system_dark: bool) -> &'static Preset {
        let dark = match self.mode {
            Mode::System => system_dark,
            Mode::Light => false,
            Mode::Dark => true,
        };
        let key = if dark { &self.dark_preset } else { &self.light_preset };
        preset(key).unwrap_or(if dark { &PRESETS[2] } else { &PRESETS[0] })
    }

    /// Accent colour after the user's choice is applied.
    pub fn accent_for(&self, p: &Preset) -> u32 {
        match self.accent {
            0 => p.accent,
            i => {
                let (light, dark) = ACCENTS[i - 1];
                if p.dark { dark } else { light }
            }
        }
    }
}

/// `%LOCALAPPDATA%\tgx\settings.json` for the default data dir (`...\tgx\td`).
pub fn settings_path(data_dir: &Path) -> PathBuf {
    data_dir.parent().unwrap_or(data_dir).join("settings.json")
}

/// Colours are 0xRRGGBB, or 0xAARRGGBB where `alpha` says so.
pub struct Preset {
    pub key: &'static str,
    pub name: &'static str,
    pub dark: bool,
    pub win: u32,
    pub pane: u32,
    pub chat: u32,
    pub wall: [u32; 3],
    pub wall_angle: f32,
    pub line: u32,
    pub text: u32,
    pub muted: u32,
    pub faint: u32,
    pub sel: u32,
    pub accent: u32,
    /// Selected chat row; `None` uses the accent.
    pub sel_on: Option<u32>,
    pub in_bubble: u32,
    pub out_bubble: u32,
    pub in_meta: u32,
    pub out_meta: u32,
    /// 0xAARRGGBB.
    pub chip_bg: u32,
    pub chip_ink: u32,
    pub ok: u32,
    pub warn: u32,
    pub bad: u32,
}

pub static PRESETS: [Preset; 5] = [
    Preset {
        key: "day",
        name: "Дневная",
        dark: false,
        win: 0xffffff,
        pane: 0xffffff,
        chat: 0xcfdcc4,
        wall: [0xd4e5bf, 0xb6d4bf, 0xbcd5df],
        wall_angle: 140.0,
        line: 0xe9ecef,
        text: 0x121417,
        muted: 0x6c7277,
        faint: 0x9aa1a7,
        sel: 0xf1f3f5,
        accent: 0x3a8ee6,
        sel_on: None,
        in_bubble: 0xffffff,
        out_bubble: 0xe2f6d1,
        in_meta: 0x8b9298,
        out_meta: 0x3f9a45,
        chip_bg: 0x61304a3c,
        chip_ink: 0xffffff,
        ok: 0x2e8a4f,
        warn: 0x9a6410,
        bad: 0xd0443a,
    },
    Preset {
        key: "warm",
        name: "Тёплая",
        dark: false,
        win: 0xfcfbf9,
        pane: 0xfcfbf9,
        chat: 0xe9e1d4,
        wall: [0xf1e7d6, 0xe6d6c0, 0xeedfcb],
        wall_angle: 150.0,
        line: 0xebe5dc,
        text: 0x1f1c18,
        muted: 0x766e66,
        faint: 0xa59d94,
        sel: 0xf3eee7,
        accent: 0xc2603a,
        sel_on: None,
        in_bubble: 0xffffff,
        out_bubble: 0xf7e4cf,
        in_meta: 0x8f877f,
        out_meta: 0xa8693a,
        chip_bg: 0x66574332,
        chip_ink: 0xffffff,
        ok: 0x2e8a4f,
        warn: 0x9a6410,
        bad: 0xc8402f,
    },
    Preset {
        key: "night",
        name: "Ночная",
        dark: true,
        win: 0x17212b,
        pane: 0x17212b,
        chat: 0x0e1621,
        wall: [0x0f1b27, 0x0c1620, 0x14222f],
        wall_angle: 160.0,
        line: 0x0d141b,
        text: 0xf2f4f6,
        muted: 0x7d8e9e,
        faint: 0x5f6f7e,
        sel: 0x202c38,
        accent: 0x5aa9ec,
        sel_on: Some(0x2b5278),
        in_bubble: 0x182533,
        out_bubble: 0x2b5278,
        in_meta: 0x6d7f8f,
        out_meta: 0x86b5e0,
        chip_bg: 0xcc14202c,
        chip_ink: 0xdfe7ee,
        ok: 0x5cc98a,
        warn: 0xe5aa4e,
        bad: 0xec6f62,
    },
    Preset {
        key: "midnight",
        name: "Полночь",
        dark: true,
        win: 0x000000,
        pane: 0x000000,
        chat: 0x000000,
        wall: [0x000000, 0x04070b, 0x000000],
        wall_angle: 160.0,
        line: 0x16191d,
        text: 0xf2f2f2,
        muted: 0x8a9096,
        faint: 0x5a6067,
        sel: 0x111418,
        accent: 0x5aa9ec,
        sel_on: Some(0x1d3a57),
        in_bubble: 0x15181c,
        out_bubble: 0x1d3a57,
        in_meta: 0x7a828a,
        out_meta: 0x8fb9e3,
        chip_bg: 0xcc1a1d21,
        chip_ink: 0xdfe3e7,
        ok: 0x5cc98a,
        warn: 0xe5aa4e,
        bad: 0xec6f62,
    },
    Preset {
        key: "graphite",
        name: "Графит",
        dark: true,
        win: 0x1f2023,
        pane: 0x1f2023,
        chat: 0x18191b,
        wall: [0x1a1b1e, 0x222327, 0x1c1d20],
        wall_angle: 160.0,
        line: 0x131416,
        text: 0xececec,
        muted: 0x9a9ca1,
        faint: 0x66686d,
        sel: 0x2a2b2f,
        accent: 0x8ab4f8,
        sel_on: Some(0x3a3e47),
        in_bubble: 0x2b2c30,
        out_bubble: 0x394a66,
        in_meta: 0x8a8c91,
        out_meta: 0xa9c1ef,
        chip_bg: 0xcc2a2b2f,
        chip_ink: 0xe6e6e6,
        ok: 0x5cc98a,
        warn: 0xe5aa4e,
        bad: 0xec6f62,
    },
];

/// Accent swatches (light, dark), spec §2.1.
pub static ACCENTS: [(u32, u32); 6] = [
    (0x3a8ee6, 0x5aa9ec),
    (0x2b8a78, 0x5fbfa9),
    (0x7b5cd6, 0xa48cf0),
    (0xc2603a, 0xee9268),
    (0xc94f86, 0xec86b4),
    (0x4a525a, 0xaab2b9),
];

pub fn preset(key: &str) -> Option<&'static Preset> {
    PRESETS.iter().find(|p| p.key == key)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_round_trip() {
        let s = Settings::default();
        let json = serde_json::to_string(&s).unwrap();
        assert_eq!(serde_json::from_str::<Settings>(&json).unwrap(), s);
    }

    #[test]
    fn missing_and_bad_fields_fall_back() {
        let s: Settings = serde_json::from_str(r#"{"mode":"dark","radius":99,"light_preset":"night","accent":40}"#)
            .unwrap();
        let s = s.sanitized();
        assert_eq!(s.mode, Mode::Dark);
        assert_eq!(s.radius, RADIUS.1);
        assert_eq!(s.light_preset, "day");
        assert_eq!(s.accent, 0);
        assert!(s.tails);
    }

    #[test]
    fn palette_follows_mode() {
        let mut s = Settings::default();
        assert!(!s.palette(false).dark);
        assert!(s.palette(true).dark);
        s.mode = Mode::Light;
        assert!(!s.palette(true).dark);
        s.dark_preset = "graphite".into();
        s.mode = Mode::Dark;
        assert_eq!(s.palette(false).key, "graphite");
    }

    #[test]
    fn accent_choice() {
        let mut s = Settings::default();
        let night = preset("night").unwrap();
        assert_eq!(s.accent_for(night), night.accent);
        s.accent = 3;
        assert_eq!(s.accent_for(night), ACCENTS[2].1);
    }

    #[test]
    fn save_and_load() {
        let dir = std::env::temp_dir().join(format!("tgx-settings-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("settings.json");
        let s = Settings { radius: 8, accent: 2, ..Settings::default() };
        s.save(&path).unwrap();
        assert_eq!(Settings::load(&path), s);
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
