use gtk4::prelude::*;
use gtk4::Orientation;
use gtk4::StringList;
use gtk4::{
    Adjustment, Box as GtkBox, Button, CheckButton, DropDown, Entry, Expression, Label, Scale,
    Stack, StackSwitcher,
};

pub mod layout;
pub mod pages;

pub use layout::*;
pub use pages::*;

pub fn vstack() -> GtkBox {
    let b = GtkBox::new(Orientation::Vertical, 0);
    b.set_spacing(4);
    b.add_css_class("aios-stack");
    b
}

pub fn hstack() -> GtkBox {
    let b = GtkBox::new(Orientation::Horizontal, 0);
    b.set_spacing(4);
    b.add_css_class("aios-stack-h");
    b
}

pub fn glass_panel() -> GtkBox {
    let b = GtkBox::new(Orientation::Vertical, 0);
    b.set_spacing(4);
    b.add_css_class("aios-panel");
    b
}

pub fn glass_row() -> GtkBox {
    let b = GtkBox::new(Orientation::Horizontal, 0);
    b.set_spacing(8);
    b.add_css_class("aios-row");
    b
}

pub fn glass_label_mono(text: &str) -> Label {
    let lbl = Label::new(Some(text));
    lbl.add_css_class("aios-label-mono");
    lbl
}

pub fn glass_label_title(text: &str) -> Label {
    let lbl = Label::new(Some(text));
    lbl.add_css_class("aios-label-title");
    lbl
}

pub fn glass_label_caption(text: &str) -> Label {
    let lbl = Label::new(Some(text));
    lbl.add_css_class("aios-label-caption");
    lbl
}

pub fn glass_button_primary(text: &str) -> Button {
    let btn = Button::with_label(text);
    btn.add_css_class("aios-btn-primary");
    btn.set_has_frame(false);
    btn
}

pub fn glass_button_ghost(text: &str) -> Button {
    let btn = Button::with_label(text);
    btn.add_css_class("aios-btn-ghost");
    btn.set_has_frame(false);
    btn
}

pub fn glass_section_header(text: &str) -> Label {
    let lbl = Label::new(Some(text));
    lbl.add_css_class("aios-section-header");
    lbl
}

pub fn glass_text_input() -> Entry {
    let entry = Entry::new();
    entry.add_css_class("aios-text-input");
    entry
}

pub fn glass_divider() -> GtkBox {
    let b = GtkBox::new(Orientation::Horizontal, 0);
    b.add_css_class("aios-divider");
    b
}

pub fn glass_switch(initial: bool) -> CheckButton {
    let btn = CheckButton::new();
    btn.set_active(initial);
    btn.add_css_class("aios-switch");
    btn
}

pub fn glass_select(options: &[&str]) -> DropDown {
    let model = StringList::new(options);
    let dd = DropDown::new(Some(model), None::<&Expression>);
    dd.add_css_class("aios-select");
    dd
}

pub fn glass_slider(min: f64, max: f64, step: f64, initial: f64) -> Scale {
    let adj = Adjustment::new(initial, min, max, step, step * 10.0, 0.0);
    let scale = Scale::new(Orientation::Horizontal, Some(&adj));
    scale.add_css_class("aios-slider");
    scale.set_draw_value(false);
    scale
}

pub fn glass_tabs() -> (GtkBox, Stack) {
    let stack = Stack::new();
    stack.add_css_class("aios-tabs-stack");

    let switcher = StackSwitcher::new();
    switcher.set_stack(Some(&stack));
    switcher.add_css_class("aios-tabs-switcher");

    let container = GtkBox::new(Orientation::Vertical, 4);
    container.add_css_class("aios-tabs");
    container.append(&switcher);
    container.append(&stack);

    (container, stack)
}
