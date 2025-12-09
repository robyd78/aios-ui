use gtk4::prelude::*;
use gtk4::{Align, Box as GtkBox, Grid, Orientation, Paned, Widget};

#[derive(Clone, Copy)]
pub enum FlexAlign {
    Start,
    Center,
    End,
    SpaceBetween,
    SpaceAround,
}

pub struct FlexConfig {
    pub spacing: i32,
    pub align_main: FlexAlign,
    pub align_cross: FlexAlign,
    pub expand_children: bool,
}

pub fn flex_row(cfg: FlexConfig) -> GtkBox {
    build_flex(Orientation::Horizontal, cfg, "aios-flex-row")
}

pub fn flex_col(cfg: FlexConfig) -> GtkBox {
    build_flex(Orientation::Vertical, cfg, "aios-flex-col")
}

pub fn hstack_glass() -> GtkBox {
    flex_row(FlexConfig {
        spacing: 8,
        align_main: FlexAlign::Start,
        align_cross: FlexAlign::Center,
        expand_children: false,
    })
}

pub fn vstack_glass() -> GtkBox {
    flex_col(FlexConfig {
        spacing: 8,
        align_main: FlexAlign::Start,
        align_cross: FlexAlign::Center,
        expand_children: false,
    })
}

/// Standard page root for form/control-heavy views.
pub fn glass_page_column() -> GtkBox {
    let column = vstack_glass();
    column.set_hexpand(true);
    column.set_vexpand(true);
    column.set_margin_start(32);
    column.set_margin_end(32);
    column.set_margin_top(24);
    column.set_margin_bottom(24);
    column.add_css_class("aios-page-column");
    column
}

fn build_flex(orientation: Orientation, cfg: FlexConfig, class: &str) -> GtkBox {
    let b = GtkBox::new(orientation, cfg.spacing);
    b.add_css_class(class);

    // SpaceBetween/SpaceAround are treated as Fill; callers add spacers if needed.
    let (main_align, cross_align) = match orientation {
        Orientation::Horizontal => (to_halign(cfg.align_main), to_valign(cfg.align_cross)),
        Orientation::Vertical => (to_halign(cfg.align_cross), to_valign(cfg.align_main)),
        _ => (Align::Fill, Align::Fill), // non-exhaustive safeguard
    };

    b.set_halign(main_align);
    b.set_valign(cross_align);

    if cfg.expand_children {
        b.set_hexpand(true);
        b.set_vexpand(true);
    }

    b
}

fn to_halign(align: FlexAlign) -> Align {
    match align {
        FlexAlign::Start => Align::Start,
        FlexAlign::Center => Align::Center,
        FlexAlign::End => Align::End,
        FlexAlign::SpaceBetween | FlexAlign::SpaceAround => Align::Fill,
    }
}

fn to_valign(align: FlexAlign) -> Align {
    match align {
        FlexAlign::Start => Align::Start,
        FlexAlign::Center => Align::Center,
        FlexAlign::End => Align::End,
        FlexAlign::SpaceBetween | FlexAlign::SpaceAround => Align::Fill,
    }
}

#[derive(Clone, Copy)]
pub enum SplitDirection {
    Horizontal,
    Vertical,
}

pub struct SplitConfig {
    pub direction: SplitDirection,
    pub ratio: f32,
    pub handle_thickness: i32,
}

pub fn glass_split(cfg: SplitConfig, first: &Widget, second: &Widget) -> Paned {
    let orientation = match cfg.direction {
        SplitDirection::Horizontal => Orientation::Horizontal,
        SplitDirection::Vertical => Orientation::Vertical,
    };

    let paned = Paned::new(orientation);
    paned.add_css_class("aios-split");
    paned.set_start_child(Some(first));
    paned.set_end_child(Some(second));

    let ratio = cfg.ratio.clamp(0.0, 1.0);
    paned.connect_map(move |p| {
        let alloc = p.allocation();
        let total = match orientation {
            Orientation::Horizontal => alloc.width(),
            Orientation::Vertical => alloc.height(),
            _ => 0,
        };
        if total <= 0 {
            return;
        }
        let mut pos = (total as f32 * ratio).round() as i32;
        pos = pos.clamp(0, total);
        p.set_position(pos);
    });

    if cfg.handle_thickness > 0 {
        // GTK4 doesn't expose direct thickness; wide handle lets CSS adjust.
        paned.set_wide_handle(true);
    }

    paned
}

pub struct GridConfig {
    pub column_spacing: i32,
    pub row_spacing: i32,
}

pub fn glass_grid(cfg: GridConfig) -> Grid {
    let grid = Grid::new();
    grid.add_css_class("aios-grid");
    grid.set_column_spacing(cfg.column_spacing as u32);
    grid.set_row_spacing(cfg.row_spacing as u32);
    grid
}

pub fn grid_append_labeled_row(grid: &Grid, row: i32, label: &Widget, control: &Widget) {
    label.set_halign(Align::Start);
    control.set_halign(Align::Fill);
    control.set_hexpand(true);
    grid.attach(label, 0, row, 1, 1);
    grid.attach(control, 1, row, 1, 1);
}
