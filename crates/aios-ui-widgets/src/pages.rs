use gtk4::prelude::*;
use gtk4::{Stack, StackTransitionType, Widget};

pub struct GlassPage {
    pub id: &'static str,
    pub title: &'static str,
    pub icon_name: Option<&'static str>,
    pub widget: Widget,
}

#[derive(Clone)]
pub struct GlassNavigator {
    stack: Stack,
}

impl GlassNavigator {
    pub fn new() -> (Self, Stack) {
        let stack = Stack::new();
        stack.add_css_class("aios-page-stack");
        stack.set_transition_type(StackTransitionType::Crossfade);
        (
            Self {
                stack: stack.clone(),
            },
            stack,
        )
    }

    pub fn push_page(&self, page: GlassPage) {
        self.stack
            .add_titled(&page.widget, Some(page.id), page.title);
        let _ = page.icon_name; // icon handling placeholder
    }

    pub fn show(&self, id: &str) {
        self.stack.set_visible_child_name(id);
    }
}
