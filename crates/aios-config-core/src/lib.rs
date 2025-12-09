use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf};
use thiserror::Error;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OutputMode {
    System,
    Card,
}

fn default_output_mode() -> OutputMode {
    OutputMode::System
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppearanceSettings {
    pub theme: String,
    pub blur_enabled: bool,
    pub animations_enabled: bool,
    pub font_size: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplaySettings {
    pub resolution: String,
    pub ui_scale: String,
    pub fullscreen_blur: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiSettings {
    pub voice_activation: bool,
    pub wake_word: String,
    pub model_profile: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioSettings {
    /// Name/id of the default output device (e.g. "Built-in Audio", "HAIER TV", etc.)
    pub default_output: String,
    /// Name/id of the default input device (microphone)
    pub default_input: String,
    /// Master output volume [0.0, 1.0]
    pub output_volume: f32,
    /// Mic input gain [0.0, 1.0]
    pub input_gain: f32,
    /// Whether system audio should be used/enabled by default
    pub system_audio_enabled: bool,
    /// Whether microphone input should be used/enabled by default
    pub microphone_enabled: bool,
    #[serde(default = "default_output_mode")]
    pub output_mode: OutputMode,
    #[serde(default)]
    pub output_card: String, // pactl card name, e.g. "alsa_card.pci-0000_00_1f.3"
    #[serde(default)]
    pub output_profile: String, // profile key, e.g. "output:analog-stereo+input:analog-stereo"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiosSettings {
    pub appearance: AppearanceSettings,
    pub display: DisplaySettings,
    pub ai: AiSettings,
    pub audio: AudioSettings,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: "AIOS Neon".into(),
            blur_enabled: true,
            animations_enabled: true,
            font_size: 1.0,
        }
    }
}

impl Default for DisplaySettings {
    fn default() -> Self {
        Self {
            resolution: "2560x1440".into(),
            ui_scale: "100%".into(),
            fullscreen_blur: true,
        }
    }
}

impl Default for AiSettings {
    fn default() -> Self {
        Self {
            voice_activation: false,
            wake_word: "Hey AIOS".into(),
            model_profile: "Balanced".into(),
        }
    }
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            default_output: "Default".into(),
            default_input: "Default".into(),
            output_volume: 1.0,
            input_gain: 1.0,
            system_audio_enabled: true,
            microphone_enabled: false,
            output_mode: default_output_mode(),
            output_card: String::new(),
            output_profile: String::new(),
        }
    }
}

impl Default for AiosSettings {
    fn default() -> Self {
        Self {
            appearance: AppearanceSettings::default(),
            display: DisplaySettings::default(),
            ai: AiSettings::default(),
            audio: AudioSettings::default(),
        }
    }
}

#[derive(Debug, Error)]
pub enum ConfigError {
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Parse error: {0}")]
    Parse(#[from] toml::de::Error),

    #[error("Serialize error: {0}")]
    Serialize(#[from] toml::ser::Error),
}

fn config_path() -> PathBuf {
    let base = dirs::config_dir().unwrap_or_else(|| PathBuf::from("."));
    base.join("aios").join("settings.toml")
}

pub fn load() -> Result<AiosSettings, ConfigError> {
    let path = config_path();

    let contents = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(AiosSettings::default());
        }
        Err(e) => return Err(e.into()),
    };

    Ok(toml::from_str(&contents)?)
}

pub fn save(settings: &AiosSettings) -> Result<(), ConfigError> {
    let path = config_path();

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }

    let text = toml::to_string_pretty(settings)?;
    fs::write(path, text)?;
    Ok(())
}
