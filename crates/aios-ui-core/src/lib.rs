use aios_theme_core::AiosTheme;
use gtk4::prelude::*;
use gtk4::{
    gdk, gio, glib, Align, Application, ApplicationWindow, Box as GtkBox, Button, CenterBox,
    CssProvider, Dialog, DialogFlags, GestureClick, Label, NamedAction, Orientation, ResponseType,
    Shortcut, ShortcutController, ShortcutTrigger, Widget, Window,
};

pub struct GlassConfig<'a> {
    pub app_id: &'a str,
    pub title: &'a str,
}

pub fn run_glass_app<F>(cfg: GlassConfig<'_>, build_body: F) -> glib::ExitCode
where
    F: 'static + Fn(&ApplicationWindow) -> Widget,
{
    let GlassConfig { app_id, title } = cfg;
    let app_id = app_id.to_string();
    let title = title.to_string();

    let app = Application::builder().application_id(&app_id).build();

    app.connect_activate(move |app| {
        let theme = AiosTheme::load();
        apply_css(&theme);

        let window = ApplicationWindow::builder()
            .application(app)
            .title(&title)
            .default_width(900)
            .default_height(550)
            .decorated(false)
            .build();

        // --- Global shortcut controller ---
        let shortcuts = ShortcutController::new();

        // Ctrl+Q (quit)
        let trigger_quit =
            ShortcutTrigger::parse_string("<Control>q").expect("Failed to parse Ctrl+Q trigger");
        let action_quit = NamedAction::new("app.quit");
        shortcuts.add_shortcut(Shortcut::new(
            Some(trigger_quit.clone()),
            Some(action_quit.clone()),
        ));

        // Escape (close window)
        let trigger_escape =
            ShortcutTrigger::parse_string("Escape").expect("Failed to parse Escape trigger");
        let action_escape = NamedAction::new("win.close");
        shortcuts.add_shortcut(Shortcut::new(
            Some(trigger_escape.clone()),
            Some(action_escape.clone()),
        ));

        window.add_controller(shortcuts);

        // --- Action registrations ---
        app.set_accels_for_action("app.quit", &["<Control>q"]);
        let quit_action = gio::SimpleAction::new("quit", None);
        let app_clone = app.clone();
        quit_action.connect_activate(move |_, _| {
            app_clone.quit();
        });
        app.add_action(&quit_action);

        let close_action = gio::SimpleAction::new("close", None);
        let win_clone = window.clone();
        close_action.connect_activate(move |_, _| {
            win_clone.close();
        });
        window.add_action(&close_action);

        let root = GtkBox::new(Orientation::Vertical, 0);
        root.add_css_class("aios-app-root");

        let header = build_header(&window, &title);
        root.append(&header);

        let body = build_body(&window);
        root.append(&body);

        window.set_child(Some(&root));
        window.present();
    });

    app.run()
}

pub fn show_glass_info_dialog(parent: &ApplicationWindow, title: &str, body: &str) {
    let dialog = Dialog::with_buttons(
        Some(title),
        Some(parent),
        DialogFlags::MODAL,
        &[("OK", ResponseType::Ok)],
    );

    dialog.add_css_class("aios-dialog");

    let content_area = dialog.content_area();

    let title_label = Label::new(Some(title));
    title_label.add_css_class("aios-dialog-title");

    let body_label = Label::new(Some(body));
    body_label.add_css_class("aios-dialog-body");
    body_label.set_wrap(true);
    body_label.set_xalign(0.0);

    content_area.append(&title_label);
    content_area.append(&body_label);

    dialog.show();
    let _ = glib::MainContext::default().block_on(dialog.run_future());
    dialog.close();
}

fn build_header(window: &ApplicationWindow, title: &str) -> CenterBox {
    let header = CenterBox::new();
    header.add_css_class("aios-header");
    header.set_hexpand(true);

    let buttons = GtkBox::new(Orientation::Horizontal, 6);
    buttons.add_css_class("aios-header-buttons");

    let close_btn = Button::new();
    close_btn.add_css_class("aios-header-button");
    close_btn.add_css_class("aios-header-button-close");
    close_btn.set_has_frame(false);
    close_btn.set_focus_on_click(false);
    {
        let win = window.clone();
        close_btn.connect_clicked(move |_| win.close());
    }

    let minimize_btn = Button::new();
    minimize_btn.add_css_class("aios-header-button");
    minimize_btn.add_css_class("aios-header-button-min");
    minimize_btn.set_has_frame(false);
    minimize_btn.set_focus_on_click(false);
    {
        let win: Window = window.clone().upcast();
        minimize_btn.connect_clicked(move |_| {
            if let Some(toplevel) = window_toplevel(&win) {
                toplevel.minimize();
            }
        });
    }

    buttons.append(&close_btn);
    buttons.append(&minimize_btn);

    let title_label = Label::new(Some(title));
    title_label.add_css_class("aios-header-title");
    title_label.set_halign(Align::Center);
    title_label.set_hexpand(true);

    header.set_start_widget(Some(&buttons));
    header.set_center_widget(Some(&title_label));

    attach_drag_gesture(&header, window);

    header
}

fn attach_drag_gesture(header: &impl IsA<gtk4::Widget>, window: &ApplicationWindow) {
    let gesture = GestureClick::new();
    gesture.set_button(1);
    let win: Window = window.clone().upcast();
    gesture.connect_pressed(move |gesture, _, x, y| {
        if let Some(event) = gesture.current_event() {
            if let Some(device) = event.device() {
                if let Some(toplevel) = window_toplevel(&win) {
                    toplevel.begin_move(&device, 1, x, y, event.time());
                }
            }
        }
    });
    header.add_controller(gesture);
}

fn apply_css(theme: &AiosTheme) {
    let css = format!(
        r#"
        window,
        window.background {{
            background-color: {bg};
            color: {fg};
            font-family: "FiraCode Nerd Font", monospace;
            border-radius: 0;
        }}

        .aios-header {{
            background-color: {bg};
            border-bottom: 1px solid {accent};
            padding: 2px 6px;
            min-height: 16px;
        }}

        .aios-header-buttons {{
            padding: 0;
            margin: 0;
        }}

        .aios-header-button,
        .aios-header-button:hover,
        .aios-header-button:active,
        .aios-header-button:checked {{
            min-width: 11px;
            min-height: 11px;
            padding: 0;
            margin: 0 3px 0 0;
            border-radius: 999px;
            border: none;
            box-shadow: none;
            background-image: none;
            outline: none;
        }}

        .aios-header-button image {{
            -gtk-icon-source: none;
        }}

        .aios-header-button-close {{
            background-color: #ff5f57;
        }}

        .aios-header-button-min {{
            background-color: #febc2e;
        }}

        .aios-header-title {{
            font-size: 10px;
            color: {accent};
            font-family: "FiraCode Nerd Font", monospace;
        }}

        .aios-stack {{
            padding: 4px 8px;
            margin: 0;
        }}

        .aios-stack-h {{
            padding: 4px 8px;
            margin: 0;
        }}

        .aios-panel {{
            background-color: rgba(255, 255, 255, 0.03);
            border: 1px solid rgba(255, 255, 255, 0.08);
            border-radius: 6px;
            padding: 10px 12px;
            margin-top: 8px;
        }}

        .aios-label-mono {{
            font-family: "FiraCode Nerd Font", monospace;
            color: {fg};
        }}

        .aios-label-title {{
            font-size: 12px;
            font-weight: 500;
            color: {fg};
        }}

        .aios-label-caption {{
            font-size: 10px;
            color: rgba(255, 255, 255, 0.55);
        }}

        .aios-dialog {{
            background-color: rgba(0, 0, 0, 0.85);
            border-radius: 8px;
            padding: 12px;
        }}

        .aios-dialog-title {{
            font-size: 12px;
            font-weight: 600;
            margin-bottom: 6px;
            color: {fg};
        }}

        .aios-dialog-body {{
            font-size: 11px;
            color: rgba(255, 255, 255, 0.8);
        }}

        .aios-btn-primary {{
            background-color: {accent};
            color: {bg};
            border-radius: 4px;
            border: none;
            min-height: 18px;
            padding: 1px 8px;
            font-size: 11px;
            box-shadow: none;
            background-image: none;
        }}

        .aios-btn-primary:hover {{
            opacity: 0.9;
        }}

        .aios-btn-primary:active {{
            opacity: 0.8;
        }}

        .aios-btn-ghost {{
            background-color: transparent;
            color: {accent};
            border: 1px solid {accent};
            border-radius: 4px;
            min-height: 18px;
            padding: 1px 8px;
            font-size: 11px;
            box-shadow: none;
            background-image: none;
        }}

        .aios-btn-ghost:hover {{
            background-color: rgba(255, 255, 255, 0.03);
        }}

        .aios-btn-ghost:active {{
            background-color: rgba(255, 255, 255, 0.06);
        }}

        .aios-section-header {{
            font-size: 12px;
            color: {accent};
            font-family: "FiraCode Nerd Font", monospace;
            padding-bottom: 4px;
            border-bottom: 1px solid {accent};
            letter-spacing: 0.4px;
        }}

        .aios-text-input {{
            background-color: {bg};
            color: {fg};
            font-family: "FiraCode Nerd Font", monospace;
            border: 1px solid {accent};
            border-radius: 4px;
            padding: 3px 6px;
            font-size: 11px;
        }}

        .aios-text-input:focus {{
            border: 1px solid {accent};
            box-shadow: 0 0 0 1px {accent};
        }}

        .aios-switch {{
            padding: 0;
            margin-top: 4px;
            margin-bottom: 4px;
        }}

        .aios-select {{
            padding: 2px 6px;
            border-radius: 4px;
            background-color: {bg};
        }}

        .aios-slider {{
            margin-top: 4px;
            margin-bottom: 4px;
        }}

        .aios-tabs {{
            margin-top: 10px;
        }}

        .aios-tabs-switcher {{
            margin-bottom: 6px;
        }}

        .aios-tabs-stack {{
            padding: 6px 4px;
        }}

        .aios-row {{
            margin-top: 4px;
            margin-bottom: 4px;
        }}

        .aios-divider {{
            margin-top: 6px;
            margin-bottom: 6px;
            min-height: 1px;
            background-color: rgba(255, 255, 255, 0.12);
        }}

        .aios-terminal {{
            padding: 10px;
        }}

        .aios-terminal-line {{
            padding: 2px 0;
            font-family: "FiraCode Nerd Font", monospace;
            color: {fg};
        }}

        .aios-app-root {{
            /* Inner glass surface for all apps */
            background-color: transparent;
        }}

        /* ---- Layout regions ---- */

        .aios-sidebar {{
            background-color: rgba(0, 0, 0, 0.55);
            border-radius: 8px;
            padding: 8px 10px;
        }}

        .aios-sidebar-list {{
            background-color: transparent;
            border-radius: 4px;
        }}

        .aios-sidebar-row {{
            padding: 3px 6px;
            border-radius: 4px;
        }}

        .aios-sidebar-row:selected {{
            background-color: rgba(255, 255, 255, 0.10);
        }}

        .aios-sidebar-row:hover:not(:selected) {{
            background-color: rgba(255, 255, 255, 0.05);
        }}

        .aios-sidebar-label {{
            font-size: 11px;
            color: rgba(255, 255, 255, 0.85);
        }}

        .aios-content {{
            background-color: rgba(0, 0, 0, 0.45);
            border-radius: 8px;
            padding: 8px 10px;
        }}

        /* ---- Toolbar ---- */

        .aios-toolbar {{
            padding: 4px 6px;
        }}

        .aios-toolbar-button {{
            background-color: transparent;
            color: {fg};
            border-radius: 2px;
            border: 1px solid rgba(255, 255, 255, 0.18);
            min-height: 18px;
            min-width: 24px;
            padding: 1px 4px;
            font-size: 10px;
            box-shadow: none;
            background-image: none;
        }}

        .aios-toolbar-button:hover {{
            background-color: rgba(255, 255, 255, 0.06);
        }}

        .aios-toolbar-button:active {{
            background-color: rgba(255, 255, 255, 0.10);
        }}

        /* ---- File list view ---- */

        .aios-file-list {{
            background-color: transparent;
        }}

        .aios-file-row {{
            border-radius: 4px;
        }}

        .aios-file-row:selected {{
            background-color: rgba(255, 255, 255, 0.10);
        }}

        .aios-file-row:hover:not(:selected) {{
            background-color: rgba(255, 255, 255, 0.05);
        }}

        .aios-file-name {{
            font-size: 11px;
        }}

        .aios-file-meta {{
            font-size: 10px;
            color: rgba(255, 255, 255, 0.55);
        }}

        /* ---- File grid view ---- */

        .aios-file-grid {{
            background-color: transparent;
        }}

        .aios-grid-tile {{
            background-color: rgba(255, 255, 255, 0.02);
            border-radius: 6px;
        }}

        .aios-grid-tile:hover {{
            background-color: rgba(255, 255, 255, 0.08);
        }}

        .aios-file-icon-large {{
            margin-bottom: 4px;
        }}
        "#,
        bg = theme.bg,
        fg = theme.fg,
        accent = theme.accent,
    );

    let provider = CssProvider::new();
    provider.load_from_data(&css);

    gtk4::style_context_add_provider_for_display(
        &gdk::Display::default().expect("No display"),
        &provider,
        gtk4::STYLE_PROVIDER_PRIORITY_APPLICATION,
    );
}

fn window_toplevel(win: &Window) -> Option<gdk::Toplevel> {
    win.surface()
        .and_then(|surf| surf.downcast::<gdk::Toplevel>().ok())
}
