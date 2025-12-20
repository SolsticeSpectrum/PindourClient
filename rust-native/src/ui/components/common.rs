use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    text::TextConfig,
    Color,
};

use crate::ui::{AVATARS, Layout, theme, sizing::*};

/// Create a text config with common settings
pub fn text_cfg(s: Scales, size: u16, color: Color) -> clay_layout::text::TextElementConfig {
    let mut cfg = TextConfig::new();
    cfg.font_id(0)
        .font_size(s.u(ScaleType::Text, size))
        .line_height(s.u(ScaleType::Text, size.saturating_add(GAP_SM)))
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
    let avatar = &AVATARS[avatar_index];
    let mut image = Declaration::new();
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
    s: Scales,
    id_label: &str,
    index: u32,
    label: &str,
    bg: Color,
    fg: Color,
) {
    let mut pill = Declaration::new();
    pill.id(clay.id_index_local(id_label, index))
        .layout()
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, PILL_H)))
        .padding(s.pad(10, 10, PAD_SM, PAD_SM))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(bg)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_MD))
        .end();

    clay.with(&pill, |clay| {
        clay.text(label, text_cfg(s, FONT_SM, fg));
    });
}

/// Render a stat card
pub fn stat_card<'a>(
    clay: &mut Layout<'a>,
    s: Scales,
    label: &str,
    value_text: &str,
    color: Color,
) {
    let mut card = Declaration::new();
    card.id(clay.id(label))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(grow!())
        .padding(s.pad_all(PAD_LG))
        .child_gap(s.u(ScaleType::Y, GAP_SM))
        .end()
        .background_color(color)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_MD))
        .end();

    clay.with(&card, |clay| {
        let mut value_cfg = TextConfig::new();
        value_cfg
            .font_id(0)
            .font_size(s.u(ScaleType::Text, FONT_XL))
            .line_height(s.u(ScaleType::Text, FONT_TITLE))
            .color(theme::TEXT_LIGHT);
        clay.text(value_text, value_cfg.end());
        clay.text(label, text_cfg(s, FONT_SM, theme::TEXT_LIGHT));
    });
}
