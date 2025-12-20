use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    text::TextConfig,
    Color,
};

use crate::ui::{AVATARS, Layout, theme};

/// Scale a float by X scale factor
pub fn sfx(scale: f32, value: f32) -> f32 {
    value * scale
}

/// Scale a float by Y scale factor
pub fn sfy(scale: f32, value: f32) -> f32 {
    value * scale
}

/// Scale a float by square scale factor (for icons, corners)
pub fn sfs(scale: f32, value: f32) -> f32 {
    value * scale
}

/// Scale a u16 by X scale factor, with min of 1
pub fn sux(scale: f32, value: u16) -> u16 {
    ((value as f32) * scale).round().max(1.0) as u16
}

/// Scale a u16 by Y scale factor, with min of 1
pub fn suy(scale: f32, value: u16) -> u16 {
    ((value as f32) * scale).round().max(1.0) as u16
}

/// Scale a u16 by square scale factor, with min of 1
pub fn sus(scale: f32, value: u16) -> u16 {
    ((value as f32) * scale).round().max(1.0) as u16
}

/// Create uniform padding scaled by x and y factors
pub fn pad_all(scale_x: f32, scale_y: f32, value: u16) -> Padding {
    Padding::new(
        sux(scale_x, value),
        sux(scale_x, value),
        suy(scale_y, value),
        suy(scale_y, value),
    )
}

/// Create padding with different values for each side
pub fn pad(scale_x: f32, scale_y: f32, left: u16, right: u16, top: u16, bottom: u16) -> Padding {
    Padding::new(
        sux(scale_x, left),
        sux(scale_x, right),
        suy(scale_y, top),
        suy(scale_y, bottom),
    )
}

/// Create a text config with common settings
pub fn text_cfg(scale: f32, size: u16, color: Color) -> clay_layout::text::TextElementConfig {
    let mut cfg = TextConfig::new();
    cfg.font_id(0)
        .font_size(sus(scale, size))
        .line_height(sus(scale, size.saturating_add(6)))
        .color(color);
    cfg.end()
}

/// Render an avatar image
pub fn avatar<'a>(
    clay: &mut Layout<'a>,
    label: &str,
    index: u32,
    avatar_index: usize,
    size: f32,
    radius: f32,
) {
    let mut image = Declaration::new();
    let avatar = &AVATARS[avatar_index];
    image
        .id(clay.id_index_local(label, index))
        .layout()
        .width(fixed!(size))
        .height(fixed!(size))
        .end()
        .background_color(theme::NEUTRAL)
        .corner_radius()
        .all(radius)
        .end()
        .image()
        .data(avatar)
        .end();
    clay.with(&image, |_| {});
}

/// Render a pill/badge component
pub fn pill<'a>(
    clay: &mut Layout<'a>,
    id_label: &str,
    index: u32,
    label: &str,
    bg: Color,
    fg: Color,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut pill = Declaration::new();
    pill.id(clay.id_index_local(id_label, index))
        .layout()
        .width(grow!())
        .height(fixed!(sfy(scale_y, 24.0)))
        .padding(pad(scale_x, scale_y, 10, 10, 4, 4))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(bg)
        .corner_radius()
        .all(sfs(scale_square, 12.0))
        .end();

    clay.with(&pill, |clay| {
        clay.text(label, text_cfg(scale_text, 12, fg));
    });
}

/// Render a stat card
pub fn stat_card<'a>(
    clay: &mut Layout<'a>,
    label: &str,
    value_text: &str,
    color: Color,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut card = Declaration::new();
    card.id(clay.id(label))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(grow!())
        .padding(pad_all(scale_x, scale_y, 12))
        .child_gap(suy(scale_y, 6))
        .end()
        .background_color(color)
        .corner_radius()
        .all(sfs(scale_square, 12.0))
        .end();

    clay.with(&card, |clay| {
        let mut value_cfg = TextConfig::new();
        value_cfg
            .font_id(0)
            .font_size(sus(scale_text, 18))
            .line_height(sus(scale_text, 22))
            .color(theme::TEXT_LIGHT);
        clay.text(value_text, value_cfg.end());
        clay.text(label, text_cfg(scale_text, 12, theme::TEXT_LIGHT));
    });
}
