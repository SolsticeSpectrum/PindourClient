use clay_layout::{
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    Declaration,
    fixed,
    grow,
};

use crate::ui::{sizing::*, theme, Layout, UiState, User};
use super::common::{avatar, pill, text_cfg};

pub fn sidebar<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    sidebar_w: f32,
    content_h: f32,
) {
    let s = state.scales;
    let sidebar_padding = s.f(ScaleType::Y, PAD_XL as f32);
    let sidebar_gap     = s.f(ScaleType::Y, GAP_LG as f32);
    let profile_h       = s.f(ScaleType::Y, PROFILE_CARD_H);
    let list_panel_h    = (content_h - sidebar_padding * 2.0 - profile_h - sidebar_gap).max(0.0);

    let mut sidebar_decl = Declaration::new();
    sidebar_decl
        .id(clay.id("Sidebar"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(sidebar_w))
        .height(fixed!(content_h))
        .padding(s.pad_all(PAD_XL))
        .child_gap(s.u(ScaleType::Y, GAP_LG))
        .end()
        .background_color(theme::PANEL_BG)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_LG))
        .end();

    clay.with(&sidebar_decl, |clay| {
        let selected = &state.users[state.selected_user];
        profile_card(clay, s, selected);
        list_panel(clay, state, list_panel_h);
    });
}

fn profile_card<'a>(clay: &mut Layout<'a>, s: Scales, user: &User) {
    let mut card = Declaration::new();
    card.id(clay.id("ProfileCard"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, PROFILE_CARD_H)))
        .padding(s.pad_all(PAD_XL))
        .child_gap(s.u(ScaleType::X, GAP_LG))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::ACCENT)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_LG))
        .end();

    clay.with(&card, |clay| {
        avatar(
            clay,
            "SelectedAvatar",
            0,
            user.avatar_index,
            s.f(ScaleType::Square, AVATAR_MD),
            s.f(ScaleType::Square, RADIUS_MD),
        );

        let mut info = Declaration::new();
        info.id(clay.id("ProfileInfo"))
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .child_gap(s.u(ScaleType::Y, GAP_SM))
            .end();

        clay.with(&info, |clay| {
            clay.text(user.name, text_cfg(s, FONT_XXL, theme::TEXT_LIGHT));
            clay.text(user.role, text_cfg(s, FONT_MD, theme::TEXT_LIGHT));
            pill(
                clay,
                s,
                "ProfileStatusPill",
                0,
                user.status,
                theme::ACCENT_DARK,
                theme::TEXT_LIGHT,
            );
        });
    });
}

fn list_panel<'a>(clay: &mut Layout<'a>, state: &mut UiState, panel_h: f32) {
    let s = state.scales;
    let panel_padding = s.f(ScaleType::Y, PAD_LG as f32);
    let panel_gap     = s.f(ScaleType::Y, GAP_MD as f32);
    let header_h      = s.f(ScaleType::Y, 20.0);
    let scroll_h      = (panel_h - panel_padding * 2.0 - header_h - panel_gap).max(0.0);

    let mut wrapper = Declaration::new();
    wrapper
        .id(clay.id("ListPanel"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(fixed!(panel_h))
        .padding(s.pad_all(PAD_LG))
        .child_gap(s.u(ScaleType::Y, GAP_MD))
        .end()
        .background_color(theme::PANEL_BG_DARK)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_MD))
        .end()
        .clip(true, true, Vector2::new(0.0, 0.0));

    clay.with(&wrapper, |clay| {
        clay.text("Team roster", text_cfg(s, FONT_MD, theme::TEXT_MUTED));

        let mut body = Declaration::new();
        body.id(clay.id("UserListBody"))
            .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(scroll_h))
            .child_gap(s.u(ScaleType::X, 2))
            .end();

        clay.with(&body, |clay| {
            let scroll_id = clay.id("UserListScroll");
            state.scroll.container_id = Some(scroll_id.id);

            let mut scroll = Declaration::new();
            scroll
                .id(scroll_id)
                .layout()
                .direction(LayoutDirection::TopToBottom)
                .width(grow!())
                .height(fixed!(scroll_h))
                .padding(s.pad(PAD_SM, PAD_SM, GAP_SM, GAP_SM))
                .child_gap(s.u(ScaleType::Y, GAP_MD))
                .end()
                .clip(false, true, Vector2::new(0.0, state.scroll.offset_y));

            let clicked  = state.mouse_clicked();
            let mut selected = state.selected_user;
            let users    = &state.users;

            clay.with(&scroll, |clay| {
                for (index, user) in users.iter().enumerate() {
                    user_list_item(clay, s, clicked, &mut selected, index, user);
                }
            });
            state.selected_user = selected;

            scroll_bar(clay, state, scroll_h);
        });
    });
}

fn user_list_item<'a>(
    clay: &mut Layout<'a>,
    s: Scales,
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

    let selected   = *selected_index == index;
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
        .height(fixed!(s.f(ScaleType::Y, LIST_ITEM_H)))
        .padding(s.pad_all(PAD_MD))
        .child_gap(s.u(ScaleType::X, GAP_MD))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(background)
        .corner_radius()
        .all(s.f(ScaleType::Square, 10.0))
        .end();

    if selected {
        item.border()
            .all_directions(s.u(ScaleType::Square, 2))
            .color(theme::ACCENT)
            .end();
    }

    clay.with(&item, |clay| {
        avatar(
            clay,
            "ListAvatar",
            index as u32,
            user.avatar_index,
            s.f(ScaleType::Square, AVATAR_SM),
            s.f(ScaleType::Square, RADIUS_SM),
        );

        let mut text_stack = Declaration::new();
        text_stack
            .id(clay.id_index("UserItemText", index as u32))
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(grow!())
            .child_gap(s.u(ScaleType::Y, PAD_SM))
            .end();

        clay.with(&text_stack, |clay| {
            clay.text(user.name, text_cfg(s, FONT_MD, theme::TEXT_DARK));
            clay.text(user.status, text_cfg(s, FONT_SM, theme::TEXT_MUTED));
        });
    });
}

fn scroll_bar<'a>(clay: &mut Layout<'a>, state: &mut UiState, scroll_h: f32) {
    let s      = state.scales;
    let scroll = &state.scroll;

    if !scroll.is_active() {
        return;
    }

    let view_h = if scroll.view_height > 0.0 { scroll.view_height } else { scroll_h };
    if view_h <= 0.0 {
        return;
    }

    let content_h  = scroll.content_height;
    let padding    = s.f(ScaleType::Square, 6.0);
    let track_h    = (view_h - s.f(ScaleType::Square, 12.0)).max(1.0);
    let handle_w   = s.f(ScaleType::Square, 8.0);
    let min_handle = s.f(ScaleType::Square, 18.0);

    let handle_h = ((track_h / content_h) * track_h).clamp(min_handle, track_h);
    let handle_y = (-(scroll.offset_y / content_h) * track_h + padding)
        .clamp(padding, padding + track_h - handle_h);

    let mut gutter = Declaration::new();
    gutter
        .id(clay.id("ScrollGutter"))
        .layout()
        .width(fixed!(s.f(ScaleType::Square, 12.0)))
        .height(fixed!(view_h))
        .end();

    clay.with(&gutter, |clay| {
        let handle_id = clay.id("ScrollHandle");
        state.scroll.handle_id = Some(handle_id.id);

        let mut handle = Declaration::new();
        handle
            .id(handle_id)
            .floating()
            .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
            .attach_points(
                clay_layout::elements::FloatingAttachPointType::LeftTop,
                clay_layout::elements::FloatingAttachPointType::LeftTop,
            )
            .offset(Vector2::new(s.f(ScaleType::Square, 2.0), handle_y))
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
