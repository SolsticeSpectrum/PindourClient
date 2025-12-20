use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    text::TextConfig,
};

use crate::ui::{Layout, UiState, User, theme, sizing::*};
use super::common::{avatar, pill, stat_card, text_cfg};

/// Render the details panel for the selected user
pub fn details_panel<'a>(
    clay: &mut Layout<'a>,
    state: &UiState,
    user: &User,
    content_h: f32,
    panel_w: f32,
) {
    let s = state.scales;

    let mut panel = Declaration::new();
    panel
        .id(clay.id("DetailsPanel"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(panel_w))
        .height(fixed!(content_h))
        .padding(s.pad_all(PAD_XXL))
        .child_gap(s.u(ScaleType::Y, 18))
        .end()
        .background_color(theme::DETAIL_BG)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_LG))
        .end()
        .clip(true, true, Vector2::new(0.0, 0.0));

    clay.with(&panel, |clay| {
        detail_header(clay, s, user);
        detail_stats(clay, s, user);
        detail_bio(clay, s, user);
    });
}

/// Render the header section of the details panel
fn detail_header<'a>(clay: &mut Layout<'a>, s: Scales, user: &User) {
    let mut header = Declaration::new();
    header
        .id(clay.id("DetailHeader"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, DETAIL_HEADER_H)))
        .padding(s.pad_all(PAD_XL))
        .child_gap(s.u(ScaleType::X, GAP_LG))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::DETAIL_CARD)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_MD))
        .end();

    clay.with(&header, |clay| {
        avatar(clay, "DetailAvatar", 0, user.avatar_index,
            s.f(ScaleType::Square, AVATAR_LG), s.f(ScaleType::Square, RADIUS_MD));

        let mut meta = Declaration::new();
        meta.id(clay.id("DetailMeta"))
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .child_gap(s.u(ScaleType::Y, GAP_SM))
            .end();

        clay.with(&meta, |clay| {
            clay.text(user.name, text_cfg(s, FONT_TITLE, theme::TEXT_DARK));
            clay.text(user.role, text_cfg(s, FONT_MD, theme::TEXT_MUTED));
            pill(clay, s, "LocationPill", 0, user.location,
                theme::PANEL_BG, theme::TEXT_DARK);
        });
    });
}

/// Render the stats section of the details panel
fn detail_stats<'a>(clay: &mut Layout<'a>, s: Scales, user: &User) {
    let mut row = Declaration::new();
    row.id(clay.id("DetailStats"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, STAT_CARD_H)))
        .child_gap(s.u(ScaleType::X, PAD_MD))
        .end()
        .clip(true, true, Vector2::new(0.0, 0.0));

    clay.with(&row, |clay| {
        stat_card(clay, s, "Sessions", &user.stats.sessions_text, theme::ACCENT);
        stat_card(clay, s, "Commits", &user.stats.commits_text, theme::ITEM_BG);
        stat_card(clay, s, "Streak", &user.stats.streak_text, theme::ACCENT_DARK);
    });
}

/// Render the bio section of the details panel
fn detail_bio<'a>(clay: &mut Layout<'a>, s: Scales, user: &User) {
    let mut card = Declaration::new();
    card.id(clay.id("DetailBio"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(grow!())
        .padding(s.pad_all(PAD_XL))
        .child_gap(s.u(ScaleType::Y, 10))
        .end()
        .background_color(theme::DETAIL_CARD)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_MD))
        .end();

    clay.with(&card, |clay| {
        clay.text("About", text_cfg(s, FONT_MD, theme::TEXT_MUTED));

        let mut body = TextConfig::new();
        body.font_id(0)
            .font_size(s.u(ScaleType::Text, FONT_LG))
            .line_height(s.u(ScaleType::Text, FONT_TITLE))
            .color(theme::TEXT_DARK);
        clay.text(user.bio, body.end());
    });
}
