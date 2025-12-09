use serde::Deserialize;
use std::{fs, path::PathBuf};

#[derive(Debug, Clone, Deserialize)]
pub struct AiosTheme {
    pub bg: String,     // e.g. "#1a1b26"
    pub fg: String,     // e.g. "#c0caf5"
    pub accent: String, // e.g. "#7aa2f7"
}

impl Default for AiosTheme {
    fn default() -> Self {
        Self {
            // old:
            // bg: "#1a1b26".into(),
            // new – much closer to your kitty:
            bg: "#080a15".into(),
            fg: "#c0caf5".into(),
            accent: "#7aa2f7".into(),
        }
    }
}

impl AiosTheme {
    pub fn load() -> Self {
        let path = theme_path();
        if let Ok(data) = fs::read_to_string(&path) {
            if let Ok(cfg) = toml::from_str::<AiosTheme>(&data) {
                return cfg;
            }
        }
        Self::default()
    }
}

fn theme_path() -> PathBuf {
    let mut dir = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    dir.push("aios");
    dir.push("theme.toml");
    dir
}
