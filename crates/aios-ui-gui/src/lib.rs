use aios_theme_core::AiosTheme;
use gtk4::prelude::*;
use gtk4::{
    gdk, glib,
    Align, Application, ApplicationWindow, Box as GtkBox, Button, CenterBox, CssProvider,
    GestureClick, Label, Orientation, Window,
};

pub fn run_simple_window(app_id: &str) -> glib::ExitCode {
    let app = Application::builder()
        .application_id(app_id)
        .build();

    app.connect_activate(|app| {
        let theme = AiosTheme::load();
        apply_css(&theme);

        let window = ApplicationWindow::builder()
            .application(app)
            .title("AIOS Glass Demo")
            .default_width(900)
            .default_height(550)
            .decorated(false)
            .build();

        let root = GtkBox::new(Orientation::Vertical, 0);

        let header = build_header(&window);
        root.append(&header);

        let body = GtkBox::new(Orientation::Vertical, 0);
        body.add_css_class("aios-terminal");

        let line = Label::new(Some("$ echo \"hello from AIOS\""));
        line.add_css_class("aios-terminal-line");
        body.append(&line);

        root.append(&body);

        window.set_child(Some(&root));
        window.present();
    });

    app.run()
}

fn build_header(window: &ApplicationWindow) -> CenterBox {
    let header = CenterBox::new();
    header.add_css_class("aios-header");
    header.set_hexpand(true);

    let buttons = GtkBox::new(Orientation::Horizontal, 6);
    buttons.add_css_class("aios-header-buttons");

    let close_btn = Button::new();
    close_btn.add_css_class("aios-header-button");
    close_btn.add_css_class("aios-header-close");
    close_btn.set_has_frame(false);
    close_btn.set_focus_on_click(false);
    {
        let win = window.clone();
        close_btn.connect_clicked(move |_| win.close());
    }

    let minimize_btn = Button::new();
    minimize_btn.add_css_class("aios-header-button");
    minimize_btn.add_css_class("aios-header-minimize");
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

    let title = Label::new(Some("aios@glass: ~"));
    title.add_css_class("aios-header-title");
    title.set_halign(Align::Center);
    title.set_hexpand(true);

    header.set_start_widget(Some(&buttons));
    header.set_center_widget(Some(&title));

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

        .aios-header-close {{
            background-color: #ff5f57;
        }}

        .aios-header-minimize {{
            background-color: #febc2e;
        }}

        .aios-header-title {{
            font-size: 10px;
            color: {accent};
            font-family: "FiraCode Nerd Font", monospace;
        }}

        .aios-terminal {{
            padding: 10px;
        }}

        .aios-terminal-line {{
            padding: 2px 0;
            font-family: "FiraCode Nerd Font", monospace;
            color: {fg};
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
