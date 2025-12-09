Documentation Skeleton

(this is the structure we’ll grow into — save it, paste it, build on it)

1. Overview

AIOS Glass is a minimal, theme-driven GUI framework built on top of Rust + GTK4.
It provides a consistent neon-glass aesthetic across all AIOS apps, with:

custom undecorated glass window

unified header bar

theme-driven CSS (via `AiosTheme::load()` from a theme file)

reusable layout primitives

reusable widgets

theme-file–driven look & feel (current implementation is not OS-theme aware)

2. Crates
aios-theme-core

Purpose:
System-wide theme tokens (colors, fonts, spacing, accents).

Exports:

pub struct AiosTheme {
    pub bg: String,
    pub fg: String,
    pub accent: String,
}

aios-ui-core

Purpose:
Core windowing framework — creates the Glass window, header, theme injection, drag handling.

Exports:

pub struct GlassConfig<'a> {
    pub app_id: &'a str,
    pub title: &'a str,
}

pub fn run_glass_app<F>(cfg: GlassConfig<'_>, build: F) -> glib::ExitCode
where
    F: 'static + Fn(&ApplicationWindow) -> gtk4::Widget;


Responsibilities:

undecorated GTK window

custom glass header

drag-to-move

close/minimize buttons

theme CSS injection

root layout

aios-ui-widgets

Purpose:
Reusable glass-styled UI components.

Current components:

pub fn vstack() -> GtkBox
pub fn hstack() -> GtkBox
pub fn glass_label_mono(text: &str) -> Label
pub fn glass_button_primary(text: &str) -> Button


Upcoming components:

glass_button_ghost()

glass_text_input()

glass_section_header()

glass_list()

glass_card()

glass_switch()

etc.

3. Using the Framework (Example App)
use aios_ui_core::{run_glass_app, GlassConfig};
use aios_ui_widgets::{vstack, glass_label_mono};
use gtk4::prelude::*;

fn main() {
    run_glass_app(
        GlassConfig {
            app_id: "aios.example",
            title: "AIOS Example App",
        },
        |_win| {
            let layout = vstack();
            layout.append(&glass_label_mono("$ hello world"));
            layout.upcast()
        }
    );
}

4. Theming

Every widget + window automatically receives:

background color: theme.bg

foreground color: theme.fg

accents/borders: theme.accent

Changing the theme file consumed by `AiosTheme::load()` restyles every app (current implementation is theme-file driven, not OS theme aware).

5. Component Classes

The framework uses predictable CSS classes:

Class	Meaning
.aios-header	Glass window header
.aios-header-button	Circle buttons
.aios-stack	VStack
.aios-stack-h	HStack
.aios-label-mono	monospace label
.aios-btn-primary	primary action button
.aios-terminal	terminal-like container (legacy/helper)
.aios-terminal-line	terminal-like line styling (legacy/helper)

# Dependencies for the example
- Add to your Cargo.toml:
  - `aios-ui-core = { path = "../../crates/aios-ui-core" }`
  - `aios-ui-widgets = { path = "../../crates/aios-ui-widgets" }`
  - `gtk4 = "0.9"`
6. Roadmap (v0.1 → v1.0)
v0.1 (next days)

text input

secondary/ghost button

spacing tokens

glass cards

built-in icons

dialog toasts

v0.5

full app navigation components

sidebars

tab views

toolbar variants

async loaders/spinners

v1.0

full documentation

app generator template

theme override system

integrated with AIOS voice layer commands

7. Developer Experience Philosophy

Every AIOS app should be 5 lines of code at minimum.

UI should always look consistent with zero CSS required by app devs.

Components follow terminal aesthetic but feel like a GUI.

“Glass but readable”, “neon but usable”.

8. Example App Gallery (coming)

We’ll include screenshots in the internal docs once we have more example apps:

AIOS Notes

AIOS Settings

AIOS Assistant

AIOS Mail

AIOS Browser Shell
