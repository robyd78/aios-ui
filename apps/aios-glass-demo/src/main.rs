use std::cell::{Cell, RefCell};
use std::rc::Rc;

use aios_audio_core::{apply_card_profile, list_audio_cards, list_input_devices, AudioCard};
use aios_config_core::{load as load_settings, save as save_settings, AiosSettings};
use aios_ui_core::{run_glass_app, GlassConfig};
use aios_ui_widgets::{
    glass_divider, glass_grid, glass_label_caption, glass_label_mono, glass_label_title,
    glass_page_column, glass_panel, glass_row, glass_select, glass_slider, glass_split,
    glass_switch, glass_text_input, grid_append_labeled_row, vstack_glass, GlassNavigator,
    GlassPage, GridConfig, SplitConfig, SplitDirection,
};
use gtk4::prelude::*;
use gtk4::{DropDown, GestureClick, ListBox, SelectionMode, StringList};

fn main() {
    run_glass_app(
        GlassConfig {
            app_id: "aios.glass.demo",
            title: "aios@glass: ~",
        },
        |_window| build_settings_page(),
    );
}

fn add_nav_row(list: &ListBox, nav: &GlassNavigator, label: &str, id: &'static str) {
    let row = glass_row();
    row.append(&glass_label_mono(label));
    row.set_margin_top(8);
    row.set_margin_bottom(8);
    row.set_margin_start(12);
    row.set_margin_end(12);

    let nav_clone = nav.clone();
    let gesture = GestureClick::new();
    gesture.connect_released(move |_, _, _, _| nav_clone.show(id));
    row.add_controller(gesture);

    list.append(&row);
}

fn build_settings_page() -> gtk4::Widget {
    let settings = Rc::new(RefCell::new(
        load_settings().unwrap_or_else(|_| AiosSettings::default()),
    ));

    let (nav, stack) = GlassNavigator::new();

    let sidebar = ListBox::new();
    sidebar.add_css_class("aios-panel");
    sidebar.set_selection_mode(SelectionMode::None);

    add_nav_row(&sidebar, &nav, "General", "general");
    add_nav_row(&sidebar, &nav, "Appearance", "appearance");
    add_nav_row(&sidebar, &nav, "Display", "display");
    add_nav_row(&sidebar, &nav, "Audio", "audio");
    add_nav_row(&sidebar, &nav, "AI & Assistant", "ai_assistant");

    nav.push_page(GlassPage {
        id: "general",
        title: "General",
        icon_name: None,
        widget: build_general_page(),
    });
    nav.push_page(GlassPage {
        id: "appearance",
        title: "Appearance",
        icon_name: None,
        widget: build_appearance_page(settings.clone()),
    });
    nav.push_page(GlassPage {
        id: "display",
        title: "Display",
        icon_name: None,
        widget: build_display_page(settings.clone()),
    });
    nav.push_page(GlassPage {
        id: "audio",
        title: "Audio",
        icon_name: None,
        widget: build_audio_page(settings.clone()),
    });
    nav.push_page(GlassPage {
        id: "ai_assistant",
        title: "AI & Assistant",
        icon_name: None,
        widget: build_ai_page(settings),
    });

    let split = glass_split(
        SplitConfig {
            direction: SplitDirection::Horizontal,
            ratio: 0.25,
            handle_thickness: 6,
        },
        &sidebar.upcast::<gtk4::Widget>(),
        &stack.upcast::<gtk4::Widget>(),
    );

    split.upcast()
}

fn build_section_panel(title: &str, grid: gtk4::Grid) -> gtk4::Widget {
    let panel = glass_panel();
    let col = vstack_glass();
    col.append(&glass_label_caption(title));
    col.append(&glass_divider());
    col.append(&grid);
    panel.append(&col);
    panel.upcast()
}

fn build_general_page() -> gtk4::Widget {
    let root = glass_page_column();
    root.append(&glass_label_title("General"));
    root.append(&glass_divider());

    let grid = glass_grid(GridConfig {
        column_spacing: 24,
        row_spacing: 12,
    });
    grid_append_labeled_row(
        &grid,
        0,
        &glass_label_mono("Language:").upcast(),
        &glass_select(&["English", "Spanish"]).upcast(),
    );
    grid_append_labeled_row(
        &grid,
        1,
        &glass_label_mono("Time format:").upcast(),
        &glass_select(&["24h", "12h"]).upcast(),
    );
    grid_append_labeled_row(
        &grid,
        2,
        &glass_label_mono("Startup behaviour:").upcast(),
        &glass_select(&["Restore last session", "Open Home", "Do nothing"]).upcast(),
    );

    root.append(&build_section_panel("General", grid));
    root.upcast()
}
fn build_appearance_page(settings: Rc<RefCell<AiosSettings>>) -> gtk4::Widget {
    let root = glass_page_column();
    root.append(&glass_label_title("Appearance"));
    root.append(&glass_divider());

    let grid = glass_grid(GridConfig {
        column_spacing: 24,
        row_spacing: 12,
    });

    let theme_options = ["AIOS Neon", "AIOS Dark", "AIOS Light"];
    let theme_select = glass_select(&theme_options);
    {
        let current = settings.borrow().appearance.theme.clone();
        if let Some(pos) = theme_options.iter().position(|t| *t == current) {
            theme_select.set_selected(pos as u32);
        }
    }
    {
        let settings = settings.clone();
        let opts: Vec<String> = theme_options.iter().map(|s| s.to_string()).collect();
        theme_select.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(val) = opts.get(idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.appearance.theme = val.clone();
                }
                let _ = save_settings(&settings.borrow());
            }
        });
    }

    let blur_switch = glass_switch(settings.borrow().appearance.blur_enabled);
    {
        let settings = settings.clone();
        blur_switch.connect_toggled(move |sw| {
            {
                let mut s = settings.borrow_mut();
                s.appearance.blur_enabled = sw.is_active();
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let animations_switch = glass_switch(settings.borrow().appearance.animations_enabled);
    {
        let settings = settings.clone();
        animations_switch.connect_toggled(move |sw| {
            {
                let mut s = settings.borrow_mut();
                s.appearance.animations_enabled = sw.is_active();
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let font_size_slider = glass_slider(
        0.5,
        2.0,
        0.05,
        settings.borrow().appearance.font_size as f64,
    );
    {
        let settings = settings.clone();
        font_size_slider.connect_value_changed(move |sl| {
            {
                let mut s = settings.borrow_mut();
                s.appearance.font_size = sl.value() as f32;
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    grid_append_labeled_row(
        &grid,
        0,
        &glass_label_mono("Theme:").upcast(),
        &theme_select.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        1,
        &glass_label_mono("Blur:").upcast(),
        &blur_switch.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        2,
        &glass_label_mono("Animations:").upcast(),
        &animations_switch.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        3,
        &glass_label_mono("Font size:").upcast(),
        &font_size_slider.upcast(),
    );

    root.append(&build_section_panel("Appearance", grid));
    root.upcast()
}

fn build_display_page(settings: Rc<RefCell<AiosSettings>>) -> gtk4::Widget {
    let root = glass_page_column();
    root.append(&glass_label_title("Display"));
    root.append(&glass_divider());

    let grid = glass_grid(GridConfig {
        column_spacing: 24,
        row_spacing: 12,
    });

    let resolution_options = ["2560x1440", "1920x1080", "1280x720"];
    let resolution_select = glass_select(&resolution_options);
    {
        let current = settings.borrow().display.resolution.clone();
        if let Some(pos) = resolution_options.iter().position(|r| *r == current) {
            resolution_select.set_selected(pos as u32);
        }
    }
    {
        let settings = settings.clone();
        let opts: Vec<String> = resolution_options.iter().map(|s| s.to_string()).collect();
        resolution_select.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(val) = opts.get(idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.display.resolution = val.clone();
                }
                let _ = save_settings(&settings.borrow());
            }
        });
    }

    let ui_scale_options = ["100%", "125%", "150%"];
    let ui_scale_select = glass_select(&ui_scale_options);
    {
        let current = settings.borrow().display.ui_scale.clone();
        if let Some(pos) = ui_scale_options.iter().position(|r| *r == current) {
            ui_scale_select.set_selected(pos as u32);
        }
    }
    {
        let settings = settings.clone();
        let opts: Vec<String> = ui_scale_options.iter().map(|s| s.to_string()).collect();
        ui_scale_select.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(val) = opts.get(idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.display.ui_scale = val.clone();
                }
                let _ = save_settings(&settings.borrow());
            }
        });
    }

    let fullscreen_blur_switch = glass_switch(settings.borrow().display.fullscreen_blur);
    {
        let settings = settings.clone();
        fullscreen_blur_switch.connect_toggled(move |sw| {
            {
                let mut s = settings.borrow_mut();
                s.display.fullscreen_blur = sw.is_active();
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    grid_append_labeled_row(
        &grid,
        0,
        &glass_label_mono("Primary display:").upcast(),
        &glass_select(&["eDP-1", "DP-2", "HDMI-1"]).upcast(),
    );
    grid_append_labeled_row(
        &grid,
        1,
        &glass_label_mono("Resolution:").upcast(),
        &resolution_select.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        2,
        &glass_label_mono("UI scale:").upcast(),
        &ui_scale_select.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        3,
        &glass_label_mono("Fullscreen apps use blur:").upcast(),
        &fullscreen_blur_switch.upcast(),
    );

    root.append(&build_section_panel("Display", grid));
    root.upcast()
}

fn build_audio_page(settings: Rc<RefCell<AiosSettings>>) -> gtk4::Widget {
    let root = glass_page_column();
    root.append(&glass_label_title("Audio"));
    root.append(&glass_divider());

    let grid = glass_grid(GridConfig {
        column_spacing: 24,
        row_spacing: 12,
    });

    let cards: Rc<RefCell<Vec<AudioCard>>> = Rc::new(RefCell::new(list_audio_cards().unwrap_or_default()));
    let reload_cards = {
        let cards = cards.clone();
        move || {
            *cards.borrow_mut() = list_audio_cards().unwrap_or_default();
        }
    };
    let card_list = StringList::new(&[]);
    let profile_list = StringList::new(&[]);
    let card_dd = DropDown::new(Some(card_list.clone()), None::<&gtk4::Expression>);
    let profile_dd = DropDown::new(Some(profile_list.clone()), None::<&gtk4::Expression>);
    let suppress = Rc::new(Cell::new(false));

    let update_profile_dropdown = {
        let cards = cards.clone();
        let profile_list = profile_list.clone();
        let profile_dd = profile_dd.clone();
        let settings = settings.clone();
        let suppress = suppress.clone();
        let reload_cards = reload_cards.clone();
        move |card_idx: usize| {
            suppress.set(true);
            while profile_list.n_items() > 0 {
                profile_list.remove(0);
            }
            let cards_ref = cards.borrow();
            let Some(card) = cards_ref.get(card_idx) else {
                profile_dd.set_sensitive(false);
                drop(cards_ref);
                suppress.set(false);
                return;
            };

            for p in &card.profiles {
                profile_list.append(&p.description);
            }

            let mut active_profile_idx = 0usize;
            if !card.profiles.is_empty() {
                let current_profile = settings.borrow().audio.output_profile.clone();
                if let Some((idx, _)) = card
                    .profiles
                    .iter()
                    .enumerate()
                    .find(|(_, p)| p.name == current_profile)
                {
                    active_profile_idx = idx;
                } else if let Some((idx, _)) = card
                    .profiles
                    .iter()
                    .enumerate()
                    .find(|(_, p)| p.is_active)
                {
                    active_profile_idx = idx;
                }
            }

            profile_dd.set_selected(active_profile_idx as u32);
            profile_dd.set_sensitive(!card.profiles.is_empty());

            if let Some(profile) = card.profiles.get(active_profile_idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.audio.output_card = card.name.clone();
                    s.audio.output_profile = profile.name.clone();
                }
                let _ = save_settings(&settings.borrow());
                let _ = apply_card_profile(&card.name, &profile.name);
                drop(cards_ref);
                reload_cards();
            } else {
                drop(cards_ref);
            }
            suppress.set(false);
        }
    };

    let update_card_dropdown = {
        let cards = cards.clone();
        let card_list = card_list.clone();
        let card_dd = card_dd.clone();
        let settings = settings.clone();
        let suppress = suppress.clone();
        let update_profile_dropdown = update_profile_dropdown.clone();
        move || {
            suppress.set(true);
            while card_list.n_items() > 0 {
                card_list.remove(0);
            }

            let cards_ref = cards.borrow();
            for c in cards_ref.iter() {
                card_list.append(&c.description);
            }

            let mut active_idx = 0usize;
            if !cards_ref.is_empty() {
                let current_id = settings.borrow().audio.output_card.clone();
                if let Some((idx, _)) = cards_ref.iter().enumerate().find(|(_, c)| c.name == current_id)
                {
                    active_idx = idx;
                } else if let Some((idx, _)) = cards_ref.iter().enumerate().find(|(_, c)| c.is_active) {
                    active_idx = idx;
                }
            }

            card_dd.set_selected(active_idx as u32);
            card_dd.set_sensitive(!cards_ref.is_empty());

            drop(cards_ref);
            update_profile_dropdown(active_idx);
            suppress.set(false);
        }
    };

    {
        let suppress = suppress.clone();
        let update_profile_dropdown = update_profile_dropdown.clone();
        card_dd.connect_selected_notify(move |dd| {
            if suppress.get() {
                return;
            }
            let idx = dd.selected() as usize;
            update_profile_dropdown(idx);
        });
    }

    {
        let suppress = suppress.clone();
        let cards = cards.clone();
        let settings = settings.clone();
        let card_dd = card_dd.clone();
        let reload_cards = reload_cards.clone();
        profile_dd.connect_selected_notify(move |dd| {
            if suppress.get() {
                return;
            }
            let card_idx = card_dd.selected() as usize;
            let cards_ref = cards.borrow();
            let Some(card) = cards_ref.get(card_idx) else {
                drop(cards_ref);
                return;
            };
            let profile_idx = dd.selected() as usize;
            if let Some(profile) = card.profiles.get(profile_idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.audio.output_card = card.name.clone();
                    s.audio.output_profile = profile.name.clone();
                }
                let _ = save_settings(&settings.borrow());
                let _ = apply_card_profile(&card.name, &profile.name);
                drop(cards_ref);
                reload_cards();
            } else {
                drop(cards_ref);
            }
        });
    }

    update_card_dropdown();

    let output_volume_slider = glass_slider(
        0.0,
        100.0,
        1.0,
        (settings.borrow().audio.output_volume.clamp(0.0, 1.0) * 100.0) as f64,
    );
    {
        let settings = settings.clone();
        output_volume_slider.connect_value_changed(move |sl| {
            {
                let mut s = settings.borrow_mut();
                s.audio.output_volume = (sl.value() / 100.0) as f32;
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let input_devices = list_input_devices().unwrap_or_default();
    let input_labels: Vec<String> = if input_devices.is_empty() {
        vec!["(no inputs detected)".to_string()]
    } else {
        input_devices.iter().map(|d| d.label.clone()).collect()
    };
    let input_opts: Vec<&str> = input_labels.iter().map(|s| s.as_str()).collect();
    let input_select = glass_select(&input_opts);
    {
        let mut active_idx = 0usize;
        if !input_devices.is_empty() {
            let current_id = settings.borrow().audio.default_input.clone();
            if current_id != "Default" {
                if let Some((idx, _)) = input_devices
                    .iter()
                    .enumerate()
                    .find(|(_, d)| d.id == current_id)
                {
                    active_idx = idx;
                }
            }
        }
        input_select.set_selected(active_idx as u32);
    }
    {
        let settings = settings.clone();
        input_select.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(dev) = input_devices.get(idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.audio.default_input = dev.id.clone();
                }
                let _ = save_settings(&settings.borrow());
            }
        });
    }

    let input_gain_slider = glass_slider(
        0.0,
        24.0,
        1.0,
        (settings.borrow().audio.input_gain.clamp(0.0, 1.0) * 24.0) as f64,
    );
    {
        let settings = settings.clone();
        input_gain_slider.connect_value_changed(move |sl| {
            {
                let mut s = settings.borrow_mut();
                s.audio.input_gain = (sl.value() / 24.0) as f32;
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let system_audio_switch = glass_switch(settings.borrow().audio.system_audio_enabled);
    {
        let settings = settings.clone();
        system_audio_switch.connect_toggled(move |sw| {
            {
                let mut s = settings.borrow_mut();
                s.audio.system_audio_enabled = sw.is_active();
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let mic_switch = glass_switch(settings.borrow().audio.microphone_enabled);
    {
        let settings = settings.clone();
        mic_switch.connect_toggled(move |sw| {
            {
                let mut s = settings.borrow_mut();
                s.audio.microphone_enabled = sw.is_active();
            }
            let _ = save_settings(&settings.borrow());
        });
    }
    grid_append_labeled_row(
        &grid,
        0,
        &glass_label_mono("Output card:").upcast(),
        &card_dd.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        1,
        &glass_label_mono("Output profile:").upcast(),
        &profile_dd.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        2,
        &glass_label_mono("Output volume:").upcast(),
        &output_volume_slider.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        3,
        &glass_label_mono("Input device:").upcast(),
        &input_select.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        4,
        &glass_label_mono("Input gain:").upcast(),
        &input_gain_slider.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        5,
        &glass_label_mono("System sounds:").upcast(),
        &system_audio_switch.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        6,
        &glass_label_mono("Mic monitoring:").upcast(),
        &mic_switch.upcast(),
    );

    root.append(&build_section_panel("Audio", grid));
    root.upcast()
}

fn build_ai_page(settings: Rc<RefCell<AiosSettings>>) -> gtk4::Widget {
    let root = glass_page_column();
    root.append(&glass_label_title("AI & Assistant"));
    root.append(&glass_divider());

    let grid = glass_grid(GridConfig {
        column_spacing: 24,
        row_spacing: 12,
    });

    let voice_switch = glass_switch(settings.borrow().ai.voice_activation);
    {
        let settings = settings.clone();
        voice_switch.connect_toggled(move |sw| {
            {
                let mut s = settings.borrow_mut();
                s.ai.voice_activation = sw.is_active();
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let wake_input = glass_text_input();
    wake_input.set_text(&settings.borrow().ai.wake_word);
    {
        let settings = settings.clone();
        wake_input.connect_changed(move |entry| {
            let text = entry.text().to_string();
            {
                let mut s = settings.borrow_mut();
                s.ai.wake_word = text;
            }
            let _ = save_settings(&settings.borrow());
        });
    }

    let model_options = ["Balanced", "Fast", "Quality"];
    let model_select = glass_select(&model_options);
    {
        let current = settings.borrow().ai.model_profile.clone();
        if let Some(pos) = model_options.iter().position(|m| *m == current) {
            model_select.set_selected(pos as u32);
        }
    }
    {
        let settings = settings.clone();
        let opts: Vec<String> = model_options.iter().map(|s| s.to_string()).collect();
        model_select.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            if let Some(val) = opts.get(idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.ai.model_profile = val.clone();
                }
                let _ = save_settings(&settings.borrow());
            }
        });
    }

    grid_append_labeled_row(
        &grid,
        0,
        &glass_label_mono("Voice activation:").upcast(),
        &voice_switch.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        1,
        &glass_label_mono("Wake word:").upcast(),
        &wake_input.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        2,
        &glass_label_mono("Wake word sensitivity:").upcast(),
        &glass_slider(0.0, 100.0, 1.0, 50.0).upcast(),
    );
    grid_append_labeled_row(
        &grid,
        3,
        &glass_label_mono("Model profile:").upcast(),
        &model_select.upcast(),
    );
    grid_append_labeled_row(
        &grid,
        4,
        &glass_label_mono("Context retention:").upcast(),
        &glass_select(&["Short", "Medium", "Long"]).upcast(),
    );
    grid_append_labeled_row(
        &grid,
        5,
        &glass_label_mono("Allow AI to read notifications:").upcast(),
        &glass_switch(true).upcast(),
    );
    grid_append_labeled_row(
        &grid,
        6,
        &glass_label_mono("Allow AI to control windows:").upcast(),
        &glass_switch(false).upcast(),
    );

    root.append(&build_section_panel("AI & Assistant", grid));
    root.upcast()
}
