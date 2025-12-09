fn build_audio_page(settings: Rc<RefCell<AiosSettings>>) -> gtk4::Widget {
    let root = glass_page_column();
    root.append(&glass_label_title("Audio"));
    root.append(&glass_divider());

    let grid = glass_grid(GridConfig {
        column_spacing: 24,
        row_spacing: 12,
    });

    // ---------------------------
    // Output: cards + profiles
    // ---------------------------
    let cards_vec = list_audio_cards().unwrap_or_default();
    let cards: Rc<Vec<AudioCard>> = Rc::new(cards_vec);

    let card_list = StringList::new(&[]);
    let profile_list = StringList::new(&[]);

    let card_dd = DropDown::new(Some(card_list.clone()), None::<&gtk4::Expression>);
    let profile_dd = DropDown::new(Some(profile_list.clone()), None::<&gtk4::Expression>);

    // Track which card is currently selected
    let current_card_idx = Rc::new(RefCell::new(0usize));

    // Fill card dropdown from real cards
    {
        for c in cards.iter() {
            card_list.append(&c.description);
        }

        let mut active_idx = 0usize;
        if !cards.is_empty() {
            let current_id = settings.borrow().audio.output_card.clone();
            if !current_id.is_empty() {
                if let Some((idx, _)) = cards
                    .iter()
                    .enumerate()
                    .find(|(_, c)| c.name == current_id)
                {
                    active_idx = idx;
                } else if let Some((idx, _)) =
                    cards.iter().enumerate().find(|(_, c)| c.is_active)
                {
                    active_idx = idx;
                }
            } else if let Some((idx, _)) =
                cards.iter().enumerate().find(|(_, c)| c.is_active)
            {
                active_idx = idx;
            }
        }

        *current_card_idx.borrow_mut() = active_idx;
        card_dd.set_sensitive(!cards.is_empty());
        card_dd.set_selected(active_idx as u32);
    }

    // Helper: repopulate profiles for the currently selected card
    let update_profiles = {
        let cards = cards.clone();
        let profile_list = profile_list.clone();
        let profile_dd = profile_dd.clone();
        let settings = settings.clone();
        let current_card_idx = current_card_idx.clone();

        move || {
            // Clear existing entries
            while profile_list.n_items() > 0 {
                profile_list.remove(0);
            }

            let cards_ref: &Vec<AudioCard> = &cards;
            if cards_ref.is_empty() {
                profile_dd.set_sensitive(false);
                return;
            }

            let card_idx = *current_card_idx.borrow();
            let Some(card) = cards_ref.get(card_idx) else {
                profile_dd.set_sensitive(false);
                return;
            };

            for p in &card.profiles {
                profile_list.append(&p.description);
            }

            // Decide which profile to highlight
            let mut active_profile_idx = 0usize;
            if !card.profiles.is_empty() {
                let current_profile = settings.borrow().audio.output_profile.clone();
                if !current_profile.is_empty() {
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
                } else if let Some((idx, _)) = card
                    .profiles
                    .iter()
                    .enumerate()
                    .find(|(_, p)| p.is_active)
                {
                    active_profile_idx = idx;
                }
            }

            profile_dd.set_sensitive(!card.profiles.is_empty());
            profile_dd.set_selected(active_profile_idx as u32);

            // Apply immediately so UI == reality
            if let Some(profile) = card.profiles.get(active_profile_idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.audio.output_card = card.name.clone();
                    s.audio.output_profile = profile.name.clone();
                }
                let _ = save_settings(&settings.borrow());
                let _ = apply_card_profile(&card.name, &profile.name);
            }
        }
    };

    // Initial profile list
    update_profiles();

    // When card changes, just change index + repop profiles
    {
        let current_card_idx = current_card_idx.clone();
        let update_profiles = update_profiles.clone();
        card_dd.connect_selected_notify(move |dd| {
            let idx = dd.selected() as usize;
            *current_card_idx.borrow_mut() = idx;
            update_profiles();
        });
    }

    // When profile changes, apply to that card only
    {
        let cards = cards.clone();
        let current_card_idx = current_card_idx.clone();
        let settings = settings.clone();
        profile_dd.connect_selected_notify(move |dd| {
            let card_idx = *current_card_idx.borrow();
            let Some(card) = cards.get(card_idx) else { return; };

            let profile_idx = dd.selected() as usize;
            if let Some(profile) = card.profiles.get(profile_idx) {
                {
                    let mut s = settings.borrow_mut();
                    s.audio.output_card = card.name.clone();
                    s.audio.output_profile = profile.name.clone();
                }
                let _ = save_settings(&settings.borrow());
                let _ = apply_card_profile(&card.name, &profile.name);
            }
        });
    }

    // ---------------------------
    // Output volume
    // ---------------------------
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

    // ---------------------------
    // Input devices
    // ---------------------------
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

    // ---------------------------
    // Input gain + toggles
    // ---------------------------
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

    // ---------------------------
    // Layout
    // ---------------------------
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
