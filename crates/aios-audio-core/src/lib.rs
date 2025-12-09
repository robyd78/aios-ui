use std::collections::HashMap;
use std::process::Command;

use thiserror::Error;

#[derive(Debug, Clone)]
pub enum AudioDirection {
    Output,
    Input,
}

#[derive(Debug, Clone)]
pub struct AudioDevice {
    pub id: String,
    pub label: String,
    pub direction: AudioDirection,
}

#[derive(Debug, Clone)]
pub struct OutputOption {
    pub id: String,    // sink name
    pub label: String, // user-facing label
}

#[derive(Debug, Clone)]
pub struct SinkInfo {
    pub id: String,
    pub label: String,
    pub card_name: String,
    pub is_pro_audio_card: bool,
    pub is_default: bool,
}

#[derive(Debug, Clone)]
pub struct BasicSink {
    pub id: String,
    pub label: String,
}

#[derive(Debug, Clone)]
pub struct CardProfile {
    pub name: String,        // profile key, e.g. "output:hdmi-stereo-extra1+input:analog-stereo"
    pub description: String, // human description
    pub is_active: bool,
}

#[derive(Debug, Clone)]
pub struct AudioCard {
    pub index: u32,          // numeric index from "Card #N" / pactl list cards short
    pub name: String,        // pactl card name, e.g. "alsa_card.pci-0000_00_1f.3"
    pub description: String, // user-facing description
    pub profiles: Vec<CardProfile>,
    pub is_active: bool,
}
#[derive(Debug, Error)]
pub enum AudioError {
    #[error("failed to run command: {0}")]
    Command(#[from] std::io::Error),
    #[error("invalid output: {0}")]
    Parse(String),
}

pub fn list_output_devices() -> Result<Vec<AudioDevice>, AudioError> {
    let sink_labels = parse_sink_labels()?;

    let out = Command::new("pactl")
        .args(["list", "short", "sinks"])
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut res = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[1].to_string();
            let label = sink_labels
                .get(&name)
                .cloned()
                .unwrap_or_else(|| pretty_name(&name));
            res.push(AudioDevice {
                id: name.clone(),
                label,
                direction: AudioDirection::Output,
            });
        }
    }
    Ok(res)
}

pub fn list_input_devices() -> Result<Vec<AudioDevice>, AudioError> {
    let out = Command::new("pactl")
        .args(["list", "sources", "short"])
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut res = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            let id = parts[1].to_string();
            res.push(AudioDevice {
                id: id.clone(),
                label: id,
                direction: AudioDirection::Input,
            });
        }
    }
    Ok(res)
}

pub fn list_output_options() -> Result<Vec<OutputOption>, AudioError> {
    let sink_labels = parse_sink_labels()?;
    let out = Command::new("pactl")
        .args(["list", "short", "sinks"])
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut options = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[1].to_string();
            let label = sink_labels
                .get(&name)
                .cloned()
                .unwrap_or_else(|| pretty_name(&name));
            options.push(OutputOption { id: name, label });
        }
    }
    Ok(options)
}

pub fn list_sinks_basic() -> Result<Vec<BasicSink>, AudioError> {
    let sink_labels = parse_sink_labels()?;
    let out = Command::new("pactl")
        .args(["list", "short", "sinks"])
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut res = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[1].to_string();
            let label = sink_labels
                .get(&name)
                .cloned()
                .unwrap_or_else(|| pretty_name(&name));
            res.push(BasicSink { id: name, label });
        }
    }
    Ok(res)
}

pub fn list_sinks_with_cards() -> Result<Vec<SinkInfo>, AudioError> {
    let sink_labels = parse_sink_labels()?;
    let card_info = parse_card_profiles()?;
    let default_sink = parse_default_sink()?;

    let out = Command::new("pactl")
        .args(["list", "short", "sinks"])
        .output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut sinks = Vec::new();
    for line in stdout.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let parts: Vec<&str> = trimmed.split_whitespace().collect();
        if parts.len() >= 2 {
            let name = parts[1].to_string();
            let label = sink_labels
                .get(&name)
                .cloned()
                .unwrap_or_else(|| pretty_name(&name));

            let card_name = sink_to_card(&name);
            let is_pro_audio = card_name
                .as_ref()
                .and_then(|c| card_info.get(c).map(|(pro, _)| *pro))
                .unwrap_or(false);
            let is_default = default_sink.as_ref().map(|d| d == &name).unwrap_or(false);

            sinks.push(SinkInfo {
                id: name,
                label,
                card_name: card_name.unwrap_or_default(),
                is_pro_audio_card: is_pro_audio,
                is_default,
            });
        }
    }
    Ok(sinks)
}

pub fn list_audio_cards() -> Result<Vec<AudioCard>, AudioError> {
    // First, collect card indices + names from the short listing (authoritative IDs)
    let short_out = Command::new("pactl")
        .args(["list", "cards", "short"])
        .output()?;
    let short_stdout = String::from_utf8_lossy(&short_out.stdout);
    let mut short_map: HashMap<String, u32> = HashMap::new();
    for line in short_stdout.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.len() >= 2 {
            if let Ok(idx) = parts[0].parse::<u32>() {
                short_map.insert(parts[1].to_string(), idx);
            }
        }
    }

    let out = Command::new("pactl").args(["list", "cards"]).output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);

    let mut cards = Vec::new();
    let mut current_index: Option<u32> = None;
    let mut current_name: Option<String> = None;
    let mut current_desc: Option<String> = None;
    let mut current_profiles: Vec<CardProfile> = Vec::new();
    let mut active_profile: Option<String> = None;
    let mut in_profiles = false;

    let push_current = |cards: &mut Vec<AudioCard>,
                        index: Option<u32>,
                        name: Option<String>,
                        desc: Option<String>,
                        profiles: Vec<CardProfile>,
                        active: Option<String>| {
        if let Some(name) = name {
            let mut profiles = profiles;
            if let Some(active_name) = active {
                for p in &mut profiles {
                    if p.name == active_name {
                        p.is_active = true;
                    }
                }
            }
            let is_active = profiles.iter().any(|p| p.is_active);
            let description = desc.unwrap_or_else(|| name.clone());
            cards.push(AudioCard {
                index: index.unwrap_or(0),
                name,
                description,
                profiles,
                is_active,
            });
        }
    };

    for line in stdout.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("Card #") {
            push_current(
                &mut cards,
                current_index.take(),
                current_name.take(),
                current_desc.take(),
                current_profiles.drain(..).collect(),
                active_profile.take(),
            );
            in_profiles = false;
            current_index = trimmed
                .trim_start_matches("Card #")
                .trim()
                .parse::<u32>()
                .ok();
            continue;
        }

        if trimmed.starts_with("Name:") {
            let name = trimmed["Name:".len()..].trim().to_string();
            if short_map.contains_key(&name) {
                current_name = Some(name.clone());
                current_index = short_map.get(&name).copied();
            } else {
                // Unknown card name; skip this block by clearing current_name
                current_name = None;
            }
            continue;
        }

        if trimmed.starts_with("device.description") {
            if let Some(start) = trimmed.find('\"') {
                if let Some(end) = trimmed[start + 1..].find('\"') {
                    current_desc = Some(
                        trimmed[start + 1..start + 1 + end]
                            .replace('\\', "")
                            .to_string(),
                    );
                }
            }
            continue;
        }

        if trimmed.starts_with("Profiles:") {
            in_profiles = true;
            continue;
        }

        if trimmed.starts_with("Active Profile:") {
            active_profile = Some(trimmed["Active Profile:".len()..].trim().to_string());
            in_profiles = false;
            continue;
        }

        if in_profiles {
            if trimmed.is_empty()
                || trimmed.starts_with("Ports:")
                || trimmed.starts_with("Properties:")
                || trimmed.starts_with("Off")
            {
                continue;
            }
            if let Some(colon_pos) = trimmed.find(':') {
                let name = trimmed[..colon_pos].trim().to_string();
                let description = trimmed[colon_pos + 1..].trim().to_string();
                if name == "off" {
                    continue;
                }
                if description.to_lowercase().ends_with("/ off") {
                    continue;
                }
                current_profiles.push(CardProfile {
                    name,
                    description,
                    is_active: false,
                });
            }
            continue;
        }
    }

    push_current(
        &mut cards,
        current_index,
        current_name,
        current_desc,
        current_profiles,
        active_profile,
    );

    Ok(cards)
}

#[derive(Debug, Clone)]
struct SinkDescriptor {
    name: String,
    #[allow(dead_code)]
    description: Option<String>,
    card_index: Option<u32>,
    card_name: Option<String>,
}

fn list_sinks_with_card_indices() -> Result<Vec<SinkDescriptor>, AudioError> {
    let out = Command::new("pactl").args(["list", "sinks"]).output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);

    let mut sinks = Vec::new();
    let mut current_name: Option<String> = None;
    let mut current_desc: Option<String> = None;
    let mut current_card: Option<u32> = None;
    let mut current_card_name: Option<String> = None;

    let push_current = |sinks: &mut Vec<SinkDescriptor>,
                        name: Option<String>,
                        desc: Option<String>,
                        card: Option<u32>,
                        card_name: Option<String>| {
        if let Some(name) = name {
            sinks.push(SinkDescriptor {
                name,
                description: desc,
                card_index: card,
                card_name,
            });
        }
    };

    for line in stdout.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("Sink #") {
            push_current(
                &mut sinks,
                current_name.take(),
                current_desc.take(),
                current_card.take(),
                current_card_name.take(),
            );
            continue;
        }

        if trimmed.starts_with("Name:") {
            current_name = Some(trimmed["Name:".len()..].trim().to_string());
            continue;
        }

        if trimmed.starts_with("Description:") {
            current_desc = Some(trimmed["Description:".len()..].trim().to_string());
            continue;
        }

        if trimmed.starts_with("device.name") {
            if let Some(start) = trimmed.find('\"') {
                if let Some(end) = trimmed[start + 1..].find('\"') {
                    current_card_name = Some(
                        trimmed[start + 1..start + 1 + end]
                            .replace('\\', "")
                            .to_string(),
                    );
                }
            }
            continue;
        }

        if trimmed.starts_with("Card:") {
            if let Ok(idx) = trimmed["Card:".len()..].trim().parse::<u32>() {
                current_card = Some(idx);
            }
            continue;
        }

        if trimmed.starts_with("device.string") && current_card.is_none() {
            if let Some(start) = trimmed.find('\"') {
                if let Some(end) = trimmed[start + 1..].find('\"') {
                    let num = &trimmed[start + 1..start + 1 + end];
                    if let Ok(idx) = num.parse::<u32>() {
                        current_card = Some(idx);
                    }
                }
            }
            continue;
        }
    }

    push_current(
        &mut sinks,
        current_name,
        current_desc,
        current_card,
        current_card_name,
    );

    Ok(sinks)
}

pub fn apply_output_target(id: &str) -> Result<(), AudioError> {
    let status = Command::new("pactl")
        .args(["set-default-sink", id])
        .status()?;
    eprintln!(
        "[aios-audio-core] apply_output_target sink {} -> {:?}",
        id, status
    );
    if status.success() {
        Ok(())
    } else {
        Err(AudioError::Parse(format!(
            "set-default-sink failed for {}",
            id
        )))
    }
}

pub fn apply_card_profile(card_name: &str, profile_name: &str) -> Result<(), AudioError> {
    eprintln!(
        "AIOS DEBUG: apply_card_profile card={} profile={}",
        card_name, profile_name
    );
    // 1) Locate card index by name
    let cards = list_audio_cards()?;
    let card = cards
        .iter()
        .find(|c| c.name == card_name)
        .ok_or_else(|| AudioError::Parse(format!("Unknown card: {}", card_name)))?;
    let card_index = card.index;

    // 2) Set card profile
    let status = Command::new("pactl")
        .args(["set-card-profile", card_name, profile_name])
        .status()?;
    if !status.success() {
        return Err(AudioError::Parse(format!(
            "set-card-profile failed for {} {}",
            card_name, profile_name
        )));
    }

    // 3) Find sinks belonging to this card index
    let sinks = list_sinks_with_card_indices()?;
    let candidates: Vec<&SinkDescriptor> = sinks
        .iter()
        .filter(|s| {
            s.card_index == Some(card_index)
                || s.card_name
                    .as_ref()
                    .map(|n| n == card_name)
                    .unwrap_or(false)
        })
        .collect();

    if candidates.is_empty() {
        eprintln!(
            "[aios-audio-core] apply_card_profile: no sinks found for card {} (index {})",
            card_name, card_index
        );
        return Ok(());
    }

    // 4) Choose the first sink that belongs to this card (no preference/guessing)
    let chosen = candidates[0];

    // 5) Set default sink
    let sink_name = &chosen.name;
    let status = Command::new("pactl")
        .args(["set-default-sink", sink_name])
        .status()?;
    if !status.success() {
        return Err(AudioError::Parse(format!(
            "set-default-sink failed for {}",
            sink_name
        )));
    }

    eprintln!(
        "[aios-audio-core] apply_card_profile: card={} profile={} -> default sink={}",
        card_name, profile_name, sink_name
    );

    Ok(())
}

fn pretty_name(raw: &str) -> String {
    raw.replace('_', " ")
        .replace('.', " ")
        .replace('-', " ")
        .split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                None => String::new(),
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_sink_labels() -> Result<HashMap<String, String>, AudioError> {
    let mut map = HashMap::new();
    let out = Command::new("pactl").args(["list", "sinks"]).output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut current: Option<String> = None;
    let mut desc: Option<String> = None;
    let mut product: Option<String> = None;

    for line in stdout.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("Sink #") {
            if let Some(name) = current.take() {
                let label = desc
                    .clone()
                    .or(product.clone())
                    .unwrap_or_else(|| pretty_name(&name));
                map.insert(name, label);
            }
            desc = None;
            product = None;
            continue;
        }

        if trimmed.starts_with("Name:") {
            current = Some(trimmed["Name:".len()..].trim().to_string());
            continue;
        }

        if trimmed.starts_with("Description:") {
            desc = Some(trimmed["Description:".len()..].trim().to_string());
            continue;
        }

        if trimmed.starts_with("device.description") {
            if let Some(start) = trimmed.find('\"') {
                if let Some(end) = trimmed[start + 1..].find('\"') {
                    desc = Some(
                        trimmed[start + 1..start + 1 + end]
                            .replace('\\', "")
                            .to_string(),
                    );
                }
            }
            continue;
        }

        if trimmed.starts_with("device.product.name") {
            if let Some(start) = trimmed.find('\"') {
                if let Some(end) = trimmed[start + 1..].find('\"') {
                    product = Some(
                        trimmed[start + 1..start + 1 + end]
                            .replace('\\', "")
                            .to_string(),
                    );
                }
            }
            continue;
        }
    }

    if let Some(name) = current {
        let label = desc
            .clone()
            .or(product.clone())
            .unwrap_or_else(|| pretty_name(&name));
        map.insert(name, label);
    }

    Ok(map)
}

fn parse_card_profiles() -> Result<HashMap<String, (bool, Option<String>)>, AudioError> {
    let mut map = HashMap::new();
    let out = Command::new("pactl").args(["list", "cards"]).output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    let mut current_card: Option<String> = None;
    let mut is_pro = false;
    let mut label: Option<String> = None;

    for line in stdout.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("Card #") {
            if let Some(c) = current_card.take() {
                map.insert(c, (is_pro, label.clone()));
            }
            current_card = None;
            is_pro = false;
            label = None;
            continue;
        }

        if trimmed.starts_with("Name:") {
            current_card = Some(trimmed["Name:".len()..].trim().to_string());
            continue;
        }

        if trimmed.starts_with("device.product.name") {
            if let Some(start) = trimmed.find('\"') {
                if let Some(end) = trimmed[start + 1..].find('\"') {
                    label = Some(
                        trimmed[start + 1..start + 1 + end]
                            .replace('\\', "")
                            .to_string(),
                    );
                }
            }
            continue;
        }

        if trimmed.starts_with("Active Profile:") || trimmed.starts_with("Profiles:") {
            if trimmed.to_lowercase().contains("pro-audio") {
                is_pro = true;
            }
        }

        if trimmed.starts_with("profile") && trimmed.to_lowercase().contains("pro-audio") {
            is_pro = true;
        }
    }

    if let Some(c) = current_card.take() {
        map.insert(c, (is_pro, label.clone()));
    }

    Ok(map)
}

fn parse_default_sink() -> Result<Option<String>, AudioError> {
    let out = Command::new("pactl").args(["info"]).output()?;
    let stdout = String::from_utf8_lossy(&out.stdout);
    for line in stdout.lines() {
        if let Some(rest) = line.strip_prefix("Default Sink:") {
            return Ok(Some(rest.trim().to_string()));
        }
    }
    Ok(None)
}

fn sink_to_card(sink: &str) -> Option<String> {
    if sink.starts_with("alsa_output.") {
        let rest = &sink["alsa_output.".len()..];
        if let Some(pos) = rest.find('.') {
            let card_part = &rest[..pos];
            return Some(format!("alsa_card.{}", card_part));
        }
    }
    None
}
