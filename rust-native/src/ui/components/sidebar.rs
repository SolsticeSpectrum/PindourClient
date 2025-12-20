use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
};

use crate::ui::{Layout, UiState, User, theme};
use super::common::{avatar, pad, pad_all, pill, sfy, sfs, sux, suy, sus, text_cfg};

/// Layout constants for sidebar
const SIDEBAR_PADDING: f32 = 16.0;
const SIDEBAR_GAP: f32 = 16.0;
const PROFILE_CARD_HEIGHT: f32 = 130.0;
const LIST_PANEL_PADDING: f32 = 12.0;
const LIST_PANEL_GAP: f32 = 12.0;
const TEAM_ROSTER_HEIGHT: f32 = 20.0;

/// Render the sidebar with profile card and user list
pub fn sidebar<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
    sidebar_w: f32,
    content_h: f32,
) {
    let sidebar_padding = sfy(scale_y, SIDEBAR_PADDING);
    let sidebar_gap = sfy(scale_y, SIDEBAR_GAP);
    let profile_h = sfy(scale_y, PROFILE_CARD_HEIGHT);

    // Calculate list panel height
    let list_panel_h = (content_h - sidebar_padding * 2.0 - profile_h - sidebar_gap).max(0.0);

    let mut sidebar = Declaration::new();
    sidebar
        .id(clay.id("Sidebar"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(sidebar_w))
        .height(fixed!(content_h))
        .padding(pad_all(scale_x, scale_y, 16))
        .child_gap(suy(scale_y, 16))
        .end()
        .background_color(theme::PANEL_BG)
        .corner_radius()
        .all(sfs(scale_square, 14.0))
        .end();

    clay.with(&sidebar, |clay| {
        let selected_index = state.selected_user;
        let selected = &state.users[selected_index];
        profile_card(clay, selected, scale_x, scale_y, scale_text, scale_square);
        list_panel(clay, state, scale_x, scale_y, scale_text, scale_square, list_panel_h);
    });
}

/// Render the profile card showing the selected user
fn profile_card<'a>(
    clay: &mut Layout<'a>,
    user: &User,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut card = Declaration::new();
    card.id(clay.id("ProfileCard"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(sfy(scale_y, 130.0)))
        .padding(pad_all(scale_x, scale_y, 16))
        .child_gap(sux(scale_x, 16))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::ACCENT)
        .corner_radius()
        .all(sfs(scale_square, 14.0))
        .end();

    clay.with(&card, |clay| {
        avatar(
            clay,
            "SelectedAvatar",
            0,
            user.avatar_index,
            sfs(scale_square, 72.0),
            sfs(scale_square, 12.0),
        );

        let mut info = Declaration::new();
        info.id(clay.id("ProfileInfo"))
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .child_gap(suy(scale_y, 6))
            .end();
        clay.with(&info, |clay| {
            clay.text(user.name, text_cfg(scale_text, 20, theme::TEXT_LIGHT));
            clay.text(user.role, text_cfg(scale_text, 14, theme::TEXT_LIGHT));
            pill(
                clay,
                "ProfileStatusPill",
                0,
                user.status,
                theme::ACCENT_DARK,
                theme::TEXT_LIGHT,
                scale_x,
                scale_y,
                scale_text,
                scale_square,
            );
        });
    });
}

/// Render the scrollable user list panel
fn list_panel<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
    panel_h: f32,
) {
    let panel_padding = sfy(scale_y, LIST_PANEL_PADDING);
    let panel_gap = sfy(scale_y, LIST_PANEL_GAP);
    let header_h = sfy(scale_y, TEAM_ROSTER_HEIGHT);

    // Calculate scroll container height
    let scroll_h = (panel_h - panel_padding * 2.0 - header_h - panel_gap).max(0.0);

    let mut wrapper = Declaration::new();
    wrapper
        .id(clay.id("ListPanel"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(fixed!(panel_h))
        .padding(pad_all(scale_x, scale_y, 12))
        .child_gap(suy(scale_y, 12))
        .end()
        .background_color(theme::PANEL_BG_DARK)
        .corner_radius()
        .all(sfs(scale_square, 12.0))
        .end()
        .clip(true, true, Vector2::new(0.0, 0.0));

    clay.with(&wrapper, |clay| {
        clay.text("Team roster", text_cfg(scale_text, 14, theme::TEXT_MUTED));

        let mut body = Declaration::new();
        body.id(clay.id("UserListBody"))
            .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(scroll_h))
            .child_gap(sux(scale_x, 2))
            .end();

        clay.with(&body, |clay| {
            let scroll_id = clay.id("UserListScroll");
            state.scroll_container_id = Some(scroll_id.id);

            let mut scroll = Declaration::new();
            scroll
                .id(scroll_id)
                .layout()
                .direction(LayoutDirection::TopToBottom)
                .width(grow!())
                .height(fixed!(scroll_h))
                .padding(pad(scale_x, scale_y, 4, 4, 6, 6))
                .child_gap(suy(scale_y, 12))
                .end()
                .clip(false, true, Vector2::new(0.0, state.scroll_metrics.offset_y));

            let clicked = state.mouse_clicked();
            let mut selected = state.selected_user;
            clay.with(&scroll, |clay| {
                for (index, user) in state.users.iter().enumerate() {
                    user_list_item(
                        clay,
                        clicked,
                        &mut selected,
                        index,
                        user,
                        scale_x,
                        scale_y,
                        scale_text,
                        scale_square,
                    );
                }
            });
            state.selected_user = selected;

            scroll_bar_column(clay, state, scale_square, scroll_h);
        });
    });
}

/// Render a single user list item
fn user_list_item<'a>(
    clay: &mut Layout<'a>,
    clicked: bool,
    selected_index: &mut usize,
    index: usize,
    user: &User,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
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
        .height(fixed!(sfy(scale_y, 48.0)))
        .padding(pad_all(scale_x, scale_y, 8))
        .child_gap(sux(scale_x, 12))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(background)
        .corner_radius()
        .all(sfs(scale_square, 10.0))
        .end();

    if selected {
        item.border()
            .all_directions(sus(scale_square, 2))
            .color(theme::ACCENT)
            .end();
    }

    clay.with(&item, |clay| {
        avatar(
            clay,
            "ListAvatar",
            index as u32,
            user.avatar_index,
            sfs(scale_square, 32.0),
            sfs(scale_square, 8.0),
        );

        let mut text_stack = Declaration::new();
        text_stack
            .id(clay.id_index("UserItemText", index as u32))
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .child_gap(suy(scale_y, 4))
            .end();

        clay.with(&text_stack, |clay| {
            clay.text(user.name, text_cfg(scale_text, 14, theme::TEXT_DARK));
            clay.text(user.status, text_cfg(scale_text, 12, theme::TEXT_MUTED));
        });
    });
}

/// Render the scrollbar column
fn scroll_bar_column<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    scale_square: f32,
    scroll_h: f32,
) {
    let metrics = &state.scroll_metrics;
    if !metrics.active || state.scroll_container_id.is_none() {
        return;
    }

    // Use passed scroll_h if metrics not yet populated
    let view_h = if metrics.view_height > 0.0 {
        metrics.view_height
    } else {
        scroll_h
    };
    if view_h <= 0.0 {
        return;
    }

    let content_h = metrics.content_height;
    if content_h <= view_h + 1.0 {
        return;
    }

    let scroll_padding = sfs(scale_square, 6.0);
    let scroll_height = (view_h - sfs(scale_square, 12.0)).max(1.0);
    let handle_w = sfs(scale_square, 8.0);
    let min_handle = sfs(scale_square, 18.0);

    let mut handle_h = (scroll_height / content_h) * scroll_height;
    handle_h = handle_h.clamp(min_handle, scroll_height);

    let mut handle_y = -(metrics.offset_y / content_h) * scroll_height + scroll_padding;
    let max_y = scroll_padding + (scroll_height - handle_h);
    handle_y = handle_y.clamp(scroll_padding, max_y);

    let mut gutter = Declaration::new();
    gutter
        .id(clay.id("UserListScrollGutter"))
        .layout()
        .width(fixed!(sfs(scale_square, 12.0)))
        .height(fixed!(view_h))
        .end();

    clay.with(&gutter, |clay| {
        let handle_id = clay.id("UserListScrollHandle");
        state.scroll_handle_id = Some(handle_id.id);

        let mut handle = Declaration::new();
        handle
            .id(handle_id)
            .floating()
            .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
            .attach_points(
                clay_layout::elements::FloatingAttachPointType::LeftTop,
                clay_layout::elements::FloatingAttachPointType::LeftTop,
            )
            .offset(Vector2::new(sfs(scale_square, 2.0), handle_y))
            .pointer_capture_mode(clay_layout::elements::PointerCaptureMode::Capture)
            .end()
            .layout()
            .width(fixed!(handle_w))
            .height(fixed!(handle_h))
            .end()
            .background_color(theme::SCROLL_HANDLE)
            .corner_radius()
            .all(5.0)
            .end();

        clay.with(&handle, |_| {});
    });
}
