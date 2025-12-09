use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use std::time::{SystemTime, UNIX_EPOCH};

use chrono;
use gtk4::glib;
use gtk4::prelude::*;
use gtk4::ListBox;
use gtk4::{gdk, gio, ApplicationWindow, Orientation, PolicyType, ScrolledWindow, SelectionMode};
use gtk4::{Align, FlowBox};

use aios_fm_core::{list_dir, FileEntry};
use aios_ui_core::{run_glass_app, GlassConfig};
use aios_ui_widgets::glass_label_caption;

struct AppState {
    current_path: RefCell<PathBuf>,
    entries: RefCell<Vec<FileEntry>>,
    path_label: gtk4::Label,
    listbox: gtk4::ListBox,
    grid_flow: gtk4::FlowBox,
    view_mode: RefCell<ViewMode>,
    show_hidden: RefCell<bool>,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
enum ViewMode {
    List,
    Grid,
}

#[derive(Clone)]
struct SidebarPlace {
    label: String,
    path: PathBuf,
}

fn format_size(size: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;

    let s = size as f64;
    if s >= GB {
        format!("{:.1} GB", s / GB)
    } else if s >= MB {
        format!("{:.1} MB", s / MB)
    } else if s >= KB {
        format!("{:.1} KB", s / KB)
    } else {
        format!("{size} B")
    }
}

fn format_modified(modified: &SystemTime) -> String {
    match modified.duration_since(UNIX_EPOCH) {
        Ok(duration) => {
            let secs = duration.as_secs();
            let dt = chrono::DateTime::<chrono::Local>::from(
                UNIX_EPOCH + std::time::Duration::from_secs(secs),
            );
            dt.format("%Y-%m-%d %H:%M").to_string()
        }
        Err(_) => "Unknown".to_string(),
    }
}

fn build_sidebar_places() -> Vec<SidebarPlace> {
    let home = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"));

    let mut places = Vec::new();

    places.push(SidebarPlace {
        label: "Home".to_string(),
        path: home.clone(),
    });

    let append_if_exists = |places: &mut Vec<SidebarPlace>, label: &str, rel: &str| {
        let p = home.join(rel);
        if p.exists() {
            places.push(SidebarPlace {
                label: label.to_string(),
                path: p,
            });
        }
    };

    append_if_exists(&mut places, "Desktop", "Desktop");
    append_if_exists(&mut places, "Documents", "Documents");
    append_if_exists(&mut places, "Downloads", "Downloads");
    append_if_exists(&mut places, "Music", "Music");
    append_if_exists(&mut places, "Pictures", "Pictures");
    append_if_exists(&mut places, "Videos", "Videos");

    places.push(SidebarPlace {
        label: "Filesystem".to_string(),
        path: PathBuf::from("/"),
    });

    places
}

fn main() {
    run_glass_app(
        GlassConfig {
            app_id: "aios.files",
            title: "aios@files: ~",
        },
        build_ui,
    );
}

fn build_ui(window: &ApplicationWindow) -> gtk4::Widget {
    let app_opt = window.application();
    if let Some(app) = app_opt.as_ref() {
        let quit_action = gio::SimpleAction::new("quit", None);
        let app_clone = app.clone();
        quit_action.connect_activate(move |_, _| {
            app_clone.quit();
        });
        app.add_action(&quit_action);
        app.set_accels_for_action("app.quit", &["<Ctrl>q"]);
    }

    let root = gtk4::Box::new(Orientation::Vertical, 8);
    root.set_margin_top(10);
    root.set_margin_bottom(10);
    root.set_margin_start(12);
    root.set_margin_end(12);
    root.set_vexpand(true);
    root.set_hexpand(true);
    root.add_css_class("aios-glass-root");

    let path_label = gtk4::Label::new(None);
    path_label.set_xalign(0.0);
    path_label.add_css_class("aios-label-mono");

    let toolbar = gtk4::Box::new(Orientation::Horizontal, 6);
    toolbar.set_hexpand(true);
    toolbar.add_css_class("aios-toolbar");
    let home_button = gtk4::Button::with_label("⌂");
    let up_button = gtk4::Button::with_label("↑");
    let refresh_button = gtk4::Button::with_label("⟳");
    let list_button = gtk4::Button::with_label("≣");
    let grid_button = gtk4::Button::with_label("⬚");
    let yazi_button = gtk4::Button::with_label("Yazi");
    let yazi_parent_button = gtk4::Button::with_label("Yazi ↑");

    for btn in [
        &home_button,
        &up_button,
        &refresh_button,
        &list_button,
        &grid_button,
        &yazi_button,
        &yazi_parent_button,
    ] {
        btn.set_has_frame(true);
        btn.set_margin_top(0);
        btn.set_margin_bottom(0);
        btn.set_margin_start(0);
        btn.set_margin_end(0);
        btn.set_halign(Align::Start);
        btn.set_valign(Align::Center);
        btn.set_size_request(32, 24);
        btn.add_css_class("aios-toolbar-button");
    }

    toolbar.append(&home_button);
    toolbar.append(&up_button);
    toolbar.append(&refresh_button);
    toolbar.append(&list_button);
    toolbar.append(&grid_button);
    toolbar.append(&yazi_button);
    toolbar.append(&yazi_parent_button);

    let path_box = gtk4::Box::new(Orientation::Horizontal, 0);
    path_box.set_hexpand(true);
    path_box.append(&glass_label_caption("Path:"));
    path_box.append(&path_label);
    toolbar.append(&path_box);

    root.append(&toolbar);

    let list_box = ListBox::new();
    list_box.set_vexpand(true);
    list_box.set_hexpand(true);
    list_box.add_css_class("aios-file-list");
    list_box.set_selection_mode(SelectionMode::Single);
    list_box.set_activate_on_single_click(false);

    let grid_flow = FlowBox::new();
    grid_flow.set_selection_mode(SelectionMode::Single);
    grid_flow.set_activate_on_single_click(false);
    grid_flow.set_row_spacing(16);
    grid_flow.set_column_spacing(24);
    grid_flow.set_max_children_per_line(8);
    grid_flow.set_min_children_per_line(3);
    grid_flow.add_css_class("aios-file-grid");
    grid_flow.set_halign(Align::Start);
    grid_flow.set_valign(Align::Start);
    grid_flow.set_hexpand(true);

    let main_box = gtk4::Box::new(Orientation::Horizontal, 0);
    main_box.set_vexpand(true);
    main_box.set_hexpand(true);

    let sidebar = gtk4::Box::new(Orientation::Vertical, 4);
    sidebar.set_width_request(200);
    sidebar.set_vexpand(true);
    sidebar.set_hexpand(false);
    sidebar.set_margin_end(8);
    sidebar.add_css_class("aios-sidebar");

    let sidebar_label = gtk4::Label::new(Some("Places"));
    sidebar_label.set_xalign(0.0);
    let sidebar_list = gtk4::ListBox::new();
    sidebar_list.set_selection_mode(SelectionMode::Single);
    sidebar_list.add_css_class("aios-sidebar-list");

    sidebar.append(&sidebar_label);
    sidebar.append(&sidebar_list);
    main_box.append(&sidebar);

    let content_box = gtk4::Box::new(Orientation::Vertical, 4);
    content_box.set_vexpand(true);
    content_box.set_hexpand(true);
    content_box.add_css_class("aios-content");

    let scroller_list = ScrolledWindow::new();
    scroller_list.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    scroller_list.set_child(Some(&list_box));
    scroller_list.set_vexpand(true);
    scroller_list.set_hexpand(true);
    scroller_list.set_policy(PolicyType::Never, PolicyType::Automatic);

    let scroller_grid = ScrolledWindow::new();
    scroller_grid.set_policy(gtk4::PolicyType::Automatic, gtk4::PolicyType::Automatic);
    scroller_grid.set_child(Some(&grid_flow));
    scroller_grid.set_vexpand(true);
    scroller_grid.set_hexpand(true);
    scroller_grid.set_margin_start(0);
    scroller_grid.set_margin_end(0);
    scroller_grid.set_policy(PolicyType::Never, PolicyType::Automatic);

    scroller_list.set_visible(true);
    scroller_grid.set_visible(false);

    content_box.append(&scroller_list);
    content_box.append(&scroller_grid);
    main_box.append(&content_box);

    root.append(&main_box);

    let start_path = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"));
    let state = Rc::new(AppState {
        current_path: RefCell::new(start_path.clone()),
        entries: RefCell::new(Vec::new()),
        path_label,
        listbox: list_box,
        grid_flow,
        view_mode: RefCell::new(ViewMode::List),
        show_hidden: RefCell::new(false),
    });

    let places = build_sidebar_places();
    for (idx, place) in places.iter().enumerate() {
        let row = gtk4::ListBoxRow::new();
        row.add_css_class("aios-sidebar-row");

        let label = gtk4::Label::new(Some(&place.label));
        label.set_xalign(0.0);
        label.add_css_class("aios-sidebar-label");

        row.set_child(Some(&label));
        unsafe {
            row.set_data("index", idx as u32);
        }

        sidebar_list.append(&row);
    }

    load_directory(&state, &start_path);

    {
        let state = state.clone();
        up_button.connect_clicked(move |_| {
            go_up(&state);
        });
    }

    {
        let state = state.clone();
        home_button.connect_clicked(move |_| {
            if let Ok(home) = std::env::var("HOME") {
                let home_path = PathBuf::from(home);
                load_directory(&state, &home_path);
            }
        });
    }

    {
        let state = state.clone();
        refresh_button.connect_clicked(move |_| {
            let current = state.current_path.borrow().clone();
            load_directory(&state, &current);
        });
    }

    {
        let state = state.clone();
        yazi_button.connect_clicked(move |_| {
            let current = state.current_path.borrow().clone();
            Command::new("yazi").current_dir(&current).spawn().ok();
        });
    }

    {
        let state = state.clone();
        yazi_parent_button.connect_clicked(move |_| {
            let current = state.current_path.borrow().clone();
            if let Some(parent) = current.parent() {
                Command::new("yazi").current_dir(parent).spawn().ok();
            }
        });
    }

    {
        let state_for_list = state.clone();
        let scroller_list_clone = scroller_list.clone();
        let scroller_grid_clone = scroller_grid.clone();
        list_button.connect_clicked(move |_| {
            *state_for_list.view_mode.borrow_mut() = ViewMode::List;
            scroller_list_clone.set_visible(true);
            scroller_grid_clone.set_visible(false);
        });
    }

    {
        let state_for_grid = state.clone();
        let scroller_list_clone2 = scroller_list.clone();
        let scroller_grid_clone2 = scroller_grid.clone();
        grid_button.connect_clicked(move |_| {
            *state_for_grid.view_mode.borrow_mut() = ViewMode::Grid;
            scroller_list_clone2.set_visible(false);
            scroller_grid_clone2.set_visible(true);
        });
    }

    {
        let state_for_sidebar = state.clone();
        let places_for_sidebar = places.clone();
        sidebar_list.connect_row_activated(move |_, row| {
            let idx_opt = unsafe { row.data::<u32>("index").map(|v| *v.as_ref() as usize) };

            if let Some(idx) = idx_opt {
                if let Some(place) = places_for_sidebar.get(idx) {
                    load_directory(&state_for_sidebar, &place.path);
                }
            }
        });
    }

    {
        let state_for_list = state.clone();
        state.listbox.connect_row_activated(move |_, row| {
            use std::process::Command;

            let idx = row.index() as usize;

            let entry_opt = {
                let entries = state_for_list.entries.borrow();
                entries.get(idx).cloned()
            };

            if let Some(entry) = entry_opt {
                if entry.is_dir {
                    load_directory(&state_for_list, &entry.path);
                } else {
                    let _ = Command::new("xdg-open").arg(&entry.path).spawn();
                }
            }
        });
    }

    {
        let state_for_grid = state.clone();
        state.grid_flow.connect_child_activated(move |_, child| {
            use std::process::Command;

            let idx = child.index() as usize;

            let entry_opt = {
                let entries = state_for_grid.entries.borrow();
                entries.get(idx).cloned()
            };

            if let Some(entry) = entry_opt {
                if entry.is_dir {
                    load_directory(&state_for_grid, &entry.path);
                } else {
                    let _ = Command::new("xdg-open").arg(&entry.path).spawn();
                }
            }
        });
    }

    {
        let state_keys = state.clone();
        let app_for_keys = app_opt.clone();
        let window_for_keys = window.clone();
        let key_controller = gtk4::EventControllerKey::new();
        key_controller.connect_key_pressed(move |_, key, _keycode, state_mods| {
            use gdk::Key;
            use gdk::ModifierType;

            let ctrl = state_mods.contains(ModifierType::CONTROL_MASK);
            let shift = state_mods.contains(ModifierType::SHIFT_MASK);

            match key {
                Key::BackSpace => {
                    go_up(&state_keys);
                    glib::Propagation::Stop
                }
                Key::F5 => {
                    let current = state_keys.current_path.borrow().clone();
                    load_directory(&state_keys, &current);
                    glib::Propagation::Stop
                }
                Key::period => {
                    {
                        let mut flag = state_keys.show_hidden.borrow_mut();
                        *flag = !*flag;
                    }
                    let path = state_keys.current_path.borrow().clone();
                    load_directory(&state_keys, &path);
                    glib::Propagation::Stop
                }
                Key::n if ctrl && shift => {
                    fm_create_new_folder(&state_keys);
                    glib::Propagation::Stop
                }
                Key::F2 => {
                    fm_rename_entry(&state_keys);
                    glib::Propagation::Stop
                }
                Key::Delete => {
                    fm_delete_entry(&state_keys);
                    glib::Propagation::Stop
                }
                Key::Escape => {
                    if let Some(app) = app_for_keys.as_ref() {
                        app.quit();
                    }
                    window_for_keys.close();
                    glib::Propagation::Stop
                }
                _ => glib::Propagation::Proceed,
            }
        });
        window.add_controller(key_controller);
    }

    if let Some(app) = app_opt.clone() {
        window.connect_close_request(move |_| {
            app.quit();
            glib::Propagation::Proceed
        });
    } else {
        window.connect_close_request(|_| glib::Propagation::Proceed);
    }

    root.upcast()
}

fn load_directory(state: &AppState, path: &Path) {
    let entries: Vec<FileEntry> = match list_dir(path) {
        Ok(v) => {
            let show_hidden = *state.show_hidden.borrow();
            v.into_iter()
                .filter(|e| show_hidden || !e.name.starts_with('.'))
                .collect()
        }
        Err(err) => {
            eprintln!("Failed to list {:?}: {}", path, err);
            return;
        }
    };

    {
        let mut current_path = state.current_path.borrow_mut();
        *current_path = path.to_path_buf();
    }
    state.path_label.set_text(&path.to_string_lossy());

    while let Some(child) = state.listbox.first_child() {
        state.listbox.remove(&child);
    }
    while let Some(child) = state.grid_flow.first_child() {
        state.grid_flow.remove(&child);
    }

    {
        let mut stored = state.entries.borrow_mut();
        stored.clear();
        stored.extend(entries.iter().cloned());
    }

    for entry in entries.into_iter() {
        let row = gtk4::ListBoxRow::new();
        row.add_css_class("aios-file-row");

        let row_box = gtk4::Box::new(Orientation::Horizontal, 8);
        row_box.set_hexpand(true);
        row_box.set_margin_top(3);
        row_box.set_margin_bottom(3);
        row_box.set_margin_start(10);
        row_box.set_margin_end(10);

        let icon_name = if entry.is_dir {
            "folder"
        } else {
            match entry
                .name
                .rsplit_once('.')
                .map(|(_, ext)| ext.to_lowercase())
            {
                Some(ext) if ["png", "jpg", "jpeg", "gif", "webp"].contains(&ext.as_str()) => {
                    "image-x-generic"
                }
                Some(ext) if ["mp3", "wav", "flac", "ogg"].contains(&ext.as_str()) => {
                    "audio-x-generic"
                }
                Some(ext) if ["mp4", "mkv", "webm"].contains(&ext.as_str()) => "video-x-generic",
                Some(ext) if ["pdf"].contains(&ext.as_str()) => "application-pdf",
                Some(ext) if ["sh", "py", "rs", "c", "cpp", "js", "ts"].contains(&ext.as_str()) => {
                    "text-x-script"
                }
                _ => "text-x-generic",
            }
        };

        let icon = gtk4::Image::from_icon_name(icon_name);
        icon.add_css_class("aios-file-icon");

        let text_column = gtk4::Box::new(Orientation::Vertical, 0);
        text_column.set_hexpand(true);

        let name_label = gtk4::Label::new(Some(&entry.name));
        name_label.set_xalign(0.0);
        name_label.set_hexpand(true);
        name_label.add_css_class("aios-file-name");

        let size_part = format_size(entry.size);
        let modified_part = entry
            .modified
            .as_ref()
            .map_or("Unknown".to_string(), |m| format_modified(m));
        let meta_text = format!("{size_part}  •  {modified_part}");

        let meta_label = gtk4::Label::new(Some(&meta_text));
        meta_label.set_xalign(0.0);
        meta_label.add_css_class("aios-file-meta");

        text_column.append(&name_label);
        text_column.append(&meta_label);

        row_box.append(&icon);
        row_box.append(&text_column);

        row.set_child(Some(&row_box));
        state.listbox.append(&row);

        let grid_tile = gtk4::Box::new(Orientation::Vertical, 4);
        grid_tile.set_hexpand(false);
        grid_tile.set_vexpand(false);
        grid_tile.set_margin_top(8);
        grid_tile.set_margin_bottom(8);
        grid_tile.set_margin_start(8);
        grid_tile.set_margin_end(8);
        grid_tile.set_size_request(96, -1);
        grid_tile.add_css_class("aios-grid-tile");

        let grid_icon = gtk4::Image::from_icon_name(icon_name);
        grid_icon.add_css_class("aios-file-icon-large");

        let grid_name = gtk4::Label::new(Some(&entry.name));
        grid_name.set_xalign(0.5);
        grid_name.add_css_class("aios-file-name");

        grid_tile.append(&grid_icon);
        grid_tile.append(&grid_name);

        state.grid_flow.insert(&grid_tile, -1);
    }

    state.listbox.show();
}

fn go_up(state: &AppState) {
    let maybe_parent = {
        let current = state.current_path.borrow();
        current.parent().map(|p| p.to_path_buf())
    };

    if let Some(parent) = maybe_parent {
        load_directory(state, &parent);
    }
}

fn fm_get_selected_entry(state: &AppState) -> Option<FileEntry> {
    use gtk4::prelude::*;
    match *state.view_mode.borrow() {
        ViewMode::List => state.listbox.selected_row().and_then(|row| {
            let idx = row.index() as usize;
            state.entries.borrow().get(idx).cloned()
        }),
        ViewMode::Grid => state
            .grid_flow
            .selected_children()
            .first()
            .map(|child| child.index() as usize)
            .and_then(|idx| state.entries.borrow().get(idx).cloned()),
    }
}

fn fm_create_new_folder(state: &AppState) {
    use std::fs;
    let base = state.current_path.borrow().clone();
    let mut n = 1u32;
    let name = loop {
        let candidate = if n == 1 {
            "New Folder".to_string()
        } else {
            format!("New Folder {n}")
        };
        if !base.join(&candidate).exists() {
            break candidate;
        }
        n += 1;
        if n > 999 {
            eprintln!("Too many New Folders");
            return;
        }
    };
    if let Err(err) = fs::create_dir(base.join(&name)) {
        eprintln!("Failed to create folder: {err}");
        return;
    }
    load_directory(state, &base);
}

fn fm_rename_entry(state: &AppState) {
    use std::io::{self, Write};
    if let Some(entry) = fm_get_selected_entry(state) {
        eprintln!("Rename: {}", entry.name);
        eprint!("New name: ");
        let _ = io::stdout().flush();
        let mut buf = String::new();
        if io::stdin().read_line(&mut buf).is_err() {
            eprintln!("Failed to read new name");
            return;
        }
        let new_name = buf.trim();
        if new_name.is_empty() || new_name == entry.name {
            return;
        }
        let base = state.current_path.borrow().clone();
        let from = entry.path.clone();
        let to = base.join(new_name);
        if let Err(err) = std::fs::rename(&from, &to) {
            eprintln!("Failed to rename: {err}");
            return;
        }
        load_directory(state, &base);
    }
}

fn fm_delete_entry(state: &AppState) {
    use std::fs;
    if let Some(entry) = fm_get_selected_entry(state) {
        let base = state.current_path.borrow().clone();
        let path = entry.path.clone();
        let res = if entry.is_dir {
            fs::remove_dir_all(&path)
        } else {
            fs::remove_file(&path)
        };
        if let Err(err) = res {
            eprintln!("Failed to delete {:?}: {err}", path);
            return;
        }
        load_directory(state, &base);
    }
}
