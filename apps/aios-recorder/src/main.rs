use std::cell::RefCell;
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use aios_ui_core::{run_glass_app, show_glass_info_dialog, GlassConfig};
use aios_ui_widgets::{
    glass_button_ghost, glass_button_primary, glass_divider, glass_label_caption, glass_label_mono,
    glass_panel, glass_row, glass_select, glass_slider, glass_switch, glass_tabs, vstack,
};
use gtk4::prelude::*;
use gtk4::{ApplicationWindow, DropDown, Widget};
use nix::sys::signal::{kill, Signal};
use nix::unistd::Pid;

use gtk4::CheckButton;
use gtk4::Scale;

type Outputs = Rc<RefCell<Vec<String>>>;
type RecordingState = Rc<RefCell<Option<(Child, String)>>>;
type SharedDropDown = Rc<DropDown>;
type SharedSwitch = Rc<CheckButton>;
type SharedSlider = Rc<Scale>;

struct AdvancedConfigWidgets {
    fps_select: SharedDropDown,
    quality_select: SharedDropDown,
}

struct AudioConfigWidgets {
    audio_enabled: SharedSwitch,
    system_source_dd: SharedDropDown,
    mic_enabled: SharedSwitch,
    mic_source_dd: SharedDropDown,
    gain_slider: SharedSlider,
    monitor_enabled: SharedSwitch,
    noise_suppression: SharedSwitch,
}

type AdvancedWidgets = Rc<AdvancedConfigWidgets>;
type AudioWidgets = Rc<AudioConfigWidgets>;

fn main() {
    run_glass_app(
        GlassConfig {
            app_id: "aios.recorder",
            title: "AIOS Recorder",
        },
        build_ui,
    );
}

fn list_audio_sources() -> Vec<String> {
    let out = Command::new("pactl")
        .args(["list", "sources", "short"])
        .output();

    if let Ok(out) = out {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut res = Vec::new();
        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let parts: Vec<&str> = trimmed.split_whitespace().collect();
            if parts.len() >= 2 {
                res.push(parts[1].to_string());
            }
        }
        res
    } else {
        Vec::new()
    }
}

fn build_ui(window: &ApplicationWindow) -> Widget {
    let recording: RecordingState = Rc::new(RefCell::new(None));
    let outputs: Outputs = Rc::new(RefCell::new(Vec::new()));

    // Query outputs
    if let Ok(out) = Command::new("wf-recorder").arg("-l").output() {
        let stdout = String::from_utf8_lossy(&out.stdout);
        let mut names: Vec<String> = Vec::new();

        for line in stdout.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty() {
                continue;
            }
            let lower = trimmed.to_lowercase();
            if lower.contains("available outputs")
                || lower.contains("please")
                || lower.contains("enter output")
                || lower.contains("capture")
            {
                continue;
            }

            let name = if let Some((_, rest)) = trimmed.split_once("Name:") {
                let rest = rest.trim();
                if let Some((name_part, _)) = rest.split_once("Description:") {
                    name_part.trim()
                } else {
                    rest
                }
            } else {
                trimmed
            };

            if !name.is_empty() {
                names.push(name.to_string());
            }
        }

        *outputs.borrow_mut() = names;
    }

    let outputs_vec = outputs.borrow().clone();
    let output_dd = if outputs_vec.is_empty() {
        glass_select(&["(no outputs detected)"])
    } else {
        let opts: Vec<&str> = outputs_vec.iter().map(|s| s.as_str()).collect();
        glass_select(&opts)
    };
    let output_dd: SharedDropDown = Rc::new(output_dd);

    let fps_dd = Rc::new(glass_select(&["30", "60", "120"]));
    let quality_dd = Rc::new(glass_select(&["Normal", "High", "Ultra"]));
    let advanced_widgets: AdvancedWidgets = Rc::new(AdvancedConfigWidgets {
        fps_select: fps_dd.clone(),
        quality_select: quality_dd.clone(),
    });

    let audio_sources = list_audio_sources();
    let audio_sources_for_dd: Vec<&str> = if audio_sources.is_empty() {
        vec!["(no sources detected)"]
    } else {
        audio_sources.iter().map(|s| s.as_str()).collect()
    };

    let audio_enabled = Rc::new(glass_switch(true));
    let system_source_dd = Rc::new(glass_select(&audio_sources_for_dd));

    let mic_enabled = Rc::new(glass_switch(false));
    let mic_source_dd = Rc::new(glass_select(&audio_sources_for_dd));

    let gain_slider = Rc::new(glass_slider(0.0, 24.0, 1.0, 0.0));
    let monitor_enabled = Rc::new(glass_switch(false));
    let noise_suppression = Rc::new(glass_switch(false));

    let audio_widgets: AudioWidgets = Rc::new(AudioConfigWidgets {
        audio_enabled: audio_enabled.clone(),
        system_source_dd: system_source_dd.clone(),
        mic_enabled: mic_enabled.clone(),
        mic_source_dd: mic_source_dd.clone(),
        gain_slider: gain_slider.clone(),
        monitor_enabled: monitor_enabled.clone(),
        noise_suppression: noise_suppression.clone(),
    });

    let root = vstack();
    let panel = glass_panel();

    panel.append(&glass_label_caption("Screen Recorder"));
    panel.append(&glass_divider());

    let (tabs_container, tabs_stack) = glass_tabs();

    let general_box = vstack();
    general_box.append(&glass_label_caption(
        "Select the output to record and control recording.",
    ));

    let out_row = glass_row();
    out_row.append(&glass_label_caption("Output:"));
    out_row.append(&(*output_dd));
    general_box.append(&out_row);

    let status_label = Rc::new(RefCell::new(glass_label_mono("Status: Idle")));
    general_box.append(&*status_label.borrow());

    general_box.append(&glass_divider());
    general_box.append(&glass_label_caption("Audio:"));

    let audio_row = glass_row();
    audio_row.append(&glass_label_caption("Enable audio:"));
    audio_row.append(&(*audio_widgets.audio_enabled));
    general_box.append(&audio_row);

    let system_row = glass_row();
    system_row.append(&glass_label_caption("System source:"));
    system_row.append(&(*audio_widgets.system_source_dd));
    general_box.append(&system_row);

    tabs_stack.add_titled(&general_box, Some("general"), "General");

    let advanced_box = vstack();
    advanced_box.append(&glass_label_caption("Recording options:"));

    let fps_row = glass_row();
    fps_row.append(&glass_label_caption("FPS:"));
    fps_row.append(&(*advanced_widgets.fps_select));
    advanced_box.append(&fps_row);

    let quality_row = glass_row();
    quality_row.append(&glass_label_caption("Quality:"));
    quality_row.append(&(*advanced_widgets.quality_select));
    advanced_box.append(&quality_row);

    advanced_box.append(&glass_divider());
    advanced_box.append(&glass_label_caption("Audio options:"));

    let mic_row = glass_row();
    mic_row.append(&glass_label_caption("Enable mic:"));
    mic_row.append(&(*audio_widgets.mic_enabled));
    advanced_box.append(&mic_row);

    let mic_src_row = glass_row();
    mic_src_row.append(&glass_label_caption("Mic source:"));
    mic_src_row.append(&(*audio_widgets.mic_source_dd));
    advanced_box.append(&mic_src_row);

    let gain_row = glass_row();
    gain_row.append(&glass_label_caption("Gain (dB):"));
    gain_row.append(&(*audio_widgets.gain_slider));
    advanced_box.append(&gain_row);

    let monitor_row = glass_row();
    monitor_row.append(&glass_label_caption("Monitor audio:"));
    monitor_row.append(&(*audio_widgets.monitor_enabled));
    advanced_box.append(&monitor_row);

    let ns_row = glass_row();
    ns_row.append(&glass_label_caption("Noise suppression:"));
    ns_row.append(&(*audio_widgets.noise_suppression));
    advanced_box.append(&ns_row);

    tabs_stack.add_titled(&advanced_box, Some("advanced"), "Advanced");

    panel.append(&tabs_container);

    let start_button = glass_button_primary("Start Recording");
    let stop_button = glass_button_ghost("Stop");
    stop_button.set_sensitive(false);

    // Start handler
    {
        let outputs = outputs.clone();
        let output_dd = output_dd.clone();
        let recording_state = recording.clone();
        let status_label = status_label.clone();
        let advanced_widgets = advanced_widgets.clone();
        let audio_widgets = audio_widgets.clone();
        let audio_sources = audio_sources.clone();
        let start_button = start_button.clone();
        let stop_button = stop_button.clone();

        start_button.clone().connect_clicked(move |_| {
            if recording_state.borrow().is_some() {
                return;
            }

            let outputs_vec = outputs.borrow();
            if outputs_vec.is_empty() {
                status_label
                    .borrow()
                    .set_text("Status: No outputs detected.");
                return;
            }

            let idx = output_dd.selected() as usize;
            if idx >= outputs_vec.len() {
                status_label
                    .borrow()
                    .set_text("Status: Invalid output selection.");
                return;
            }
            let resolved_output = outputs_vec[idx].clone();

            let fps_idx = advanced_widgets.fps_select.selected();
            let fps = match fps_idx {
                0 => 30,
                1 => 60,
                2 => 120,
                _ => 30,
            };

            let quality_idx = advanced_widgets.quality_select.selected();
            let _bitrate_kbps = match quality_idx {
                0 => 6000,
                1 => 12000,
                2 => 20000,
                _ => 8000,
            };

            let audio_enabled_state = audio_widgets.audio_enabled.is_active();
            let mic_enabled_state = audio_widgets.mic_enabled.is_active();

            let system_src_idx = audio_widgets.system_source_dd.selected() as usize;
            let mic_src_idx = audio_widgets.mic_source_dd.selected() as usize;

            let audio_sources_local = audio_sources.clone();
            let system_src = audio_sources_local.get(system_src_idx).cloned();
            let mic_src = audio_sources_local.get(mic_src_idx).cloned();

            let _gain_db = audio_widgets.gain_slider.value();
            let _monitor_on = audio_widgets.monitor_enabled.is_active();
            let _noise_suppression_on = audio_widgets.noise_suppression.is_active();

            // Ensure ~/Videos exists
            let home = match env::var("HOME") {
                Ok(h) => h,
                Err(e) => {
                    status_label
                        .borrow()
                        .set_text(&format!("Error: HOME not set ({e})"));
                    return;
                }
            };

            let mut videos_dir = PathBuf::from(home);
            videos_dir.push("Videos");

            if let Err(e) = fs::create_dir_all(&videos_dir) {
                status_label
                    .borrow()
                    .set_text(&format!("Error creating ~/Videos: {e}"));
                eprintln!("Error creating ~/Videos: {e}");
                return;
            }

            let ts = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs();
            videos_dir.push(format!("aios-recording-{ts}.mp4"));
            let output_path = videos_dir.to_string_lossy().to_string();

            status_label.borrow().set_text(&format!(
                "Status: Recording {} -> {}",
                resolved_output, output_path
            ));

            let mut cmd = Command::new("wf-recorder");
            cmd.arg("-o")
                .arg(&resolved_output)
                .arg("-r")
                .arg(fps.to_string())
                .arg("-f")
                .arg(&output_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null());

            if audio_enabled_state {
                if let Some(src) = system_src.clone() {
                    if !src.contains("(no sources detected)") {
                        cmd.arg("-a").arg(src);
                    }
                }
            }

            if mic_enabled_state {
                if let Some(src) = mic_src.clone() {
                    if !src.contains("(no sources detected)") {
                        cmd.arg("-a").arg(src);
                    }
                }
            }

            match cmd.spawn() {
                Ok(child) => {
                    *recording_state.borrow_mut() = Some((child, output_path.clone()));
                    start_button.set_sensitive(false);
                    stop_button.set_sensitive(true);
                }
                Err(e) => {
                    eprintln!("Error starting wf-recorder: {e}");
                    status_label
                        .borrow()
                        .set_text(&format!("Status: Failed to start recorder: {e}"));
                }
            }
        });
    }

    // Stop handler
    {
        let recording_state = recording.clone();
        let status_label = status_label.clone();
        let start_button = start_button.clone();
        let stop_button = stop_button.clone();
        let window = window.clone();

        stop_button.clone().connect_clicked(move |_| {
            if let Some((mut child, path)) = recording_state.borrow_mut().take() {
                let pid = Pid::from_raw(child.id() as i32);
                if let Err(e) = kill(pid, Signal::SIGINT) {
                    eprintln!("Error sending SIGINT to wf-recorder: {e}");
                }

                let _ = child.wait();

                status_label
                    .borrow()
                    .set_text(&format!("Status: Saved to {}", path));

                show_glass_info_dialog(
                    &window,
                    "Recording finished",
                    &format!("Recording saved to:\n{}", path),
                );
            }
            start_button.set_sensitive(true);
            stop_button.set_sensitive(false);
        });
    }

    panel.append(&start_button);
    panel.append(&stop_button);

    root.append(&panel);

    root.upcast()
}
