use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection, Padding},
    math::{Dimensions, Vector2},
    text::TextConfig,
    Color,
};

use super::{AVATARS, Layout, UiState, User, theme};

pub fn main_page<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let mut root = Declaration::new();
    root.id(clay.id("Root"))
        .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(24))
            .child_gap(24)
            .end()
        .background_color(theme::ROOT_BG);

    clay.with(&root, |clay| {
        sidebar(clay, state);
        let selected_index = state.selected_user;
        let selected = &state.users[selected_index];
        details_panel(clay, selected);
    });
}

fn sidebar<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let mut sidebar = Declaration::new();
    sidebar.id(clay.id("Sidebar"))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(fixed!(320.0))
            .height(grow!())
            .padding(Padding::all(16))
            .child_gap(16)
            .end()
        .background_color(theme::PANEL_BG)
        .corner_radius()
            .all(14.0)
            .end();

    clay.with(&sidebar, |clay| {
        let selected_index = state.selected_user;
        let selected = &state.users[selected_index];
        profile_card(clay, selected);
        list_panel(clay, state);
    });
}

fn profile_card<'a>(clay: &mut Layout<'a>, user: &User) {
    let mut card = Declaration::new();
    card.id(clay.id("ProfileCard"))
        .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(130.0))
            .padding(Padding::all(16))
            .child_gap(16)
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end()
        .background_color(theme::ACCENT)
        .corner_radius()
            .all(14.0)
            .end();

    clay.with(&card, |clay| {
        avatar(clay, "SelectedAvatar", 0, user.avatar_index, 72.0, 12.0);

        let mut info = Declaration::new();
        info.id(clay.id("ProfileInfo"))
            .layout()
                .direction(LayoutDirection::TopToBottom)
                .width(grow!())
                .height(grow!())
                .child_gap(6)
                .end();
        clay.with(&info, |clay| {
            clay.text(user.name, text_cfg(20, theme::TEXT_LIGHT));
            clay.text(user.role, text_cfg(14, theme::TEXT_LIGHT));
            pill(clay, "ProfileStatusPill", 0, user.status, theme::ACCENT_DARK, theme::TEXT_LIGHT);
        });
    });
}

fn list_panel<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let mut wrapper = Declaration::new();
    wrapper.id(clay.id("ListPanel"))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(12))
            .child_gap(12)
            .end()
        .background_color(theme::PANEL_BG_DARK)
        .corner_radius()
            .all(12.0)
            .end();

    clay.with(&wrapper, |clay| {
        clay.text("Team roster", text_cfg(14, theme::TEXT_MUTED));

        let scroll_id = clay.id("UserListScroll");
        state.scroll_container_id = Some(scroll_id.id);

        let mut scroll = Declaration::new();
        scroll.id(scroll_id)
            .layout()
                .direction(LayoutDirection::TopToBottom)
                .width(grow!())
                .height(grow!())
                .child_gap(12)
                .end()
            .clip(false, true, clay.scroll_offset());

        let clicked = state.mouse_clicked();
        let mut selected = state.selected_user;
        clay.with(&scroll, |clay| {
            for (index, user) in state.users.iter().enumerate() {
                user_list_item(clay, clicked, &mut selected, index, user);
            }
        });
        state.selected_user = selected;

        scroll_bar(clay, state);
    });
}

fn user_list_item<'a>(
    clay: &mut Layout<'a>,
    clicked: bool,
    selected_index: &mut usize,
    index: usize,
    user: &User,
) {
    let id = clay.id_index("UserItem", index as u32);
    let hovered = clay.pointer_over(id);
    if hovered && clicked {
        *selected_index = index;
    }

    let selected = *selected_index == index;
    let background = if selected {
        theme::ITEM_BG_SELECTED
    } else if hovered {
        theme::ITEM_BG_HOVER
    } else {
        theme::ITEM_BG
    };

    let mut item = Declaration::new();
    item.id(id)
        .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(56.0))
            .padding(Padding::all(10))
            .child_gap(12)
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end()
        .background_color(background)
        .corner_radius()
            .all(10.0)
            .end();

    if selected {
        item.border()
            .all_directions(2)
            .color(theme::ACCENT)
            .end();
    }

    clay.with(&item, |clay| {
        avatar(clay, "ListAvatar", index as u32, user.avatar_index, 36.0, 8.0);

        let mut text_stack = Declaration::new();
        text_stack.id(clay.id_index("UserItemText", index as u32))
            .layout()
                .direction(LayoutDirection::TopToBottom)
                .width(grow!())
                .height(grow!())
                .child_gap(4)
                .end();

        clay.with(&text_stack, |clay| {
            clay.text(user.name, text_cfg(14, theme::TEXT_DARK));
            clay.text(user.status, text_cfg(12, theme::TEXT_MUTED));
        });
    });
}

fn details_panel<'a>(clay: &mut Layout<'a>, user: &User) {
    let mut panel = Declaration::new();
    panel.id(clay.id("DetailsPanel"))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(20))
            .child_gap(18)
            .end()
        .background_color(theme::DETAIL_BG)
        .corner_radius()
            .all(14.0)
            .end();

    clay.with(&panel, |clay| {
        detail_header(clay, user);
        detail_stats(clay, user);
        detail_bio(clay, user);
    });
}

fn detail_header<'a>(clay: &mut Layout<'a>, user: &User) {
    let mut header = Declaration::new();
    header.id(clay.id("DetailHeader"))
        .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(120.0))
            .padding(Padding::all(16))
            .child_gap(16)
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end()
        .background_color(theme::DETAIL_CARD)
        .corner_radius()
            .all(12.0)
            .end();

    clay.with(&header, |clay| {
        avatar(clay, "DetailAvatar", 0, user.avatar_index, 80.0, 14.0);

        let mut meta = Declaration::new();
        meta.id(clay.id("DetailMeta"))
            .layout()
                .direction(LayoutDirection::TopToBottom)
                .width(grow!())
                .height(grow!())
                .child_gap(6)
                .end();
        clay.with(&meta, |clay| {
            clay.text(user.name, text_cfg(22, theme::TEXT_DARK));
            clay.text(user.role, text_cfg(14, theme::TEXT_MUTED));
            pill(clay, "LocationPill", 0, user.location, theme::PANEL_BG, theme::TEXT_DARK);
        });
    });
}

fn detail_stats<'a>(clay: &mut Layout<'a>, user: &User) {
    let mut row = Declaration::new();
    row.id(clay.id("DetailStats"))
        .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(92.0))
            .child_gap(12)
            .end();

    clay.with(&row, |clay| {
        stat_card(clay, "Sessions", &user.stats.sessions_text, theme::ACCENT);
        stat_card(clay, "Commits", &user.stats.commits_text, theme::ITEM_BG);
        stat_card(clay, "Streak", &user.stats.streak_text, theme::ACCENT_DARK);
    });
}

fn detail_bio<'a>(clay: &mut Layout<'a>, user: &User) {
    let mut card = Declaration::new();
    card.id(clay.id("DetailBio"))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(16))
            .child_gap(10)
            .end()
        .background_color(theme::DETAIL_CARD)
        .corner_radius()
            .all(12.0)
            .end();

    clay.with(&card, |clay| {
        clay.text("About", text_cfg(14, theme::TEXT_MUTED));
        let mut body = TextConfig::new();
        body
            .font_id(0)
            .font_size(16)
            .line_height(22)
            .color(theme::TEXT_DARK);
        clay.text(user.bio, body.end());
    });
}

fn scroll_bar<'a>(clay: &mut Layout<'a>, state: &UiState) {
    let metrics = &state.scroll_metrics;
    if !metrics.active {
        return;
    }
    let Some(scroll_id) = state.scroll_container_id else {
        return;
    };

    let view_h = metrics.container.height;
    let content_h = metrics.content_height;
    if content_h <= view_h + 1.0 {
        return;
    }

    let track_w = 8.0;
    let min_handle = 24.0;
    let handle_h = ((view_h / content_h) * view_h).max(min_handle);
    let max_scroll = (content_h - view_h).max(1.0);
    let scroll_y = (-metrics.offset_y).clamp(0.0, max_scroll);
    let t = (scroll_y / max_scroll).clamp(0.0, 1.0);
    let handle_y = t * (view_h - handle_h);

    let mut track = Declaration::new();
    track.id(clay.id("UserListScrollTrack"))
        .floating()
            .attach_to(clay_layout::elements::FloatingAttachToElement::ElementWithId)
            .parent_id(scroll_id.id)
            .attach_points(
                clay_layout::elements::FloatingAttachPointType::RightTop,
                clay_layout::elements::FloatingAttachPointType::RightTop,
            )
            .offset(Vector2::new(-4.0, 0.0))
            .dimensions(Dimensions::new(track_w, view_h))
            .pointer_capture_mode(clay_layout::elements::PointerCaptureMode::Passthrough)
            .end()
        .background_color(theme::SCROLL_TRACK)
        .corner_radius()
            .all(4.0)
            .end();

    clay.with(&track, |clay| {
        let mut handle = Declaration::new();
        handle.id(clay.id("UserListScrollHandle"))
            .floating()
                .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
                .attach_points(
                    clay_layout::elements::FloatingAttachPointType::LeftTop,
                    clay_layout::elements::FloatingAttachPointType::LeftTop,
                )
                .offset(Vector2::new(0.0, handle_y))
                .dimensions(Dimensions::new(track_w, handle_h))
                .pointer_capture_mode(clay_layout::elements::PointerCaptureMode::Passthrough)
                .end()
            .background_color(theme::SCROLL_HANDLE)
            .corner_radius()
                .all(4.0)
                .end();
        clay.with(&handle, |_| {});
    });
}

fn avatar<'a>(clay: &mut Layout<'a>, label: &str, index: u32, avatar_index: usize, size: f32, radius: f32) {
    let mut image = Declaration::new();
    let avatar = &AVATARS[avatar_index];
    image.id(clay.id_index_local(label, index))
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

fn pill<'a>(clay: &mut Layout<'a>, id_label: &str, index: u32, label: &str, bg: Color, fg: Color) {
    let mut pill = Declaration::new();
    pill.id(clay.id_index_local(id_label, index))
        .layout()
            .width(grow!())
            .height(fixed!(24.0))
            .padding(Padding::new(10, 10, 4, 4))
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end()
        .background_color(bg)
        .corner_radius()
            .all(12.0)
            .end();

    clay.with(&pill, |clay| {
        clay.text(label, text_cfg(12, fg));
    });
}

fn stat_card<'a>(clay: &mut Layout<'a>, label: &str, value_text: &str, color: Color) {
    let mut card = Declaration::new();
    card.id(clay.id(label))
        .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .padding(Padding::all(12))
            .child_gap(6)
            .end()
        .background_color(color)
        .corner_radius()
            .all(12.0)
            .end();

    clay.with(&card, |clay| {
        let mut value_cfg = TextConfig::new();
        value_cfg
            .font_id(0)
            .font_size(18)
            .line_height(22)
            .color(theme::TEXT_LIGHT);
        clay.text(value_text, value_cfg.end());
        clay.text(label, text_cfg(12, theme::TEXT_LIGHT));
    });
}

fn text_cfg(size: u16, color: Color) -> clay_layout::text::TextElementConfig {
    let mut cfg = TextConfig::new();
    cfg.font_id(0)
        .font_size(size)
        .line_height(size.saturating_add(6))
        .color(color);
    cfg.end()
}
