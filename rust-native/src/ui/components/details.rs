use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    text::TextConfig,
};

use crate::ui::{Layout, User, theme};
use super::common::{avatar, pad_all, pill, sfy, sfs, sux, suy, sus, stat_card, text_cfg};

/// Render the details panel for the selected user
pub fn details_panel<'a>(
    clay: &mut Layout<'a>,
    user: &User,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
    content_h: f32,
    panel_w: f32,
) {
    let mut panel = Declaration::new();
    panel
        .id(clay.id("DetailsPanel"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(panel_w))
        .height(fixed!(content_h))
        .padding(pad_all(scale_x, scale_y, 20))
        .child_gap(suy(scale_y, 18))
        .end()
        .background_color(theme::DETAIL_BG)
        .corner_radius()
        .all(sfs(scale_square, 14.0))
        .end()
        .clip(true, true, Vector2::new(0.0, 0.0));

    clay.with(&panel, |clay| {
        detail_header(clay, user, scale_x, scale_y, scale_text, scale_square);
        detail_stats(clay, user, scale_x, scale_y, scale_text, scale_square);
        detail_bio(clay, user, scale_x, scale_y, scale_text, scale_square);
    });
}

/// Render the header section of the details panel
fn detail_header<'a>(
    clay: &mut Layout<'a>,
    user: &User,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut header = Declaration::new();
    header
        .id(clay.id("DetailHeader"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(sfy(scale_y, 120.0)))
        .padding(pad_all(scale_x, scale_y, 16))
        .child_gap(sux(scale_x, 16))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::DETAIL_CARD)
        .corner_radius()
        .all(sfs(scale_square, 12.0))
        .end();

    clay.with(&header, |clay| {
        avatar(
            clay,
            "DetailAvatar",
            0,
            user.avatar_index,
            sfs(scale_square, 80.0),
            sfs(scale_square, 12.0),
        );

        let mut meta = Declaration::new();
        meta.id(clay.id("DetailMeta"))
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .child_gap(suy(scale_y, 6))
            .end();
        clay.with(&meta, |clay| {
            clay.text(user.name, text_cfg(scale_text, 22, theme::TEXT_DARK));
            clay.text(user.role, text_cfg(scale_text, 14, theme::TEXT_MUTED));
            pill(
                clay,
                "LocationPill",
                0,
                user.location,
                theme::PANEL_BG,
                theme::TEXT_DARK,
                scale_x,
                scale_y,
                scale_text,
                scale_square,
            );
        });
    });
}

/// Render the stats section of the details panel
fn detail_stats<'a>(
    clay: &mut Layout<'a>,
    user: &User,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut row = Declaration::new();
    row.id(clay.id("DetailStats"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(sfy(scale_y, 92.0)))
        .child_gap(sux(scale_x, 8))
        .end()
        .clip(true, true, Vector2::new(0.0, 0.0));

    clay.with(&row, |clay| {
        stat_card(
            clay,
            "Sessions",
            &user.stats.sessions_text,
            theme::ACCENT,
            scale_x,
            scale_y,
            scale_text,
            scale_square,
        );
        stat_card(
            clay,
            "Commits",
            &user.stats.commits_text,
            theme::ITEM_BG,
            scale_x,
            scale_y,
            scale_text,
            scale_square,
        );
        stat_card(
            clay,
            "Streak",
            &user.stats.streak_text,
            theme::ACCENT_DARK,
            scale_x,
            scale_y,
            scale_text,
            scale_square,
        );
    });
}

/// Render the bio section of the details panel
fn detail_bio<'a>(
    clay: &mut Layout<'a>,
    user: &User,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut card = Declaration::new();
    card.id(clay.id("DetailBio"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(grow!())
        .padding(pad_all(scale_x, scale_y, 16))
        .child_gap(suy(scale_y, 10))
        .end()
        .background_color(theme::DETAIL_CARD)
        .corner_radius()
        .all(sfs(scale_square, 12.0))
        .end();

    clay.with(&card, |clay| {
        clay.text("About", text_cfg(scale_text, 14, theme::TEXT_MUTED));
        let mut body = TextConfig::new();
        body.font_id(0)
            .font_size(sus(scale_text, 16))
            .line_height(sus(scale_text, 22))
            .color(theme::TEXT_DARK);
        clay.text(user.bio, body.end());
    });
}
