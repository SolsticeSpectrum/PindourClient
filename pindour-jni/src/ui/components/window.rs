use clay_layout::{
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    Color,
    Declaration,
    fixed,
    grow,
};

use crate::ui::{sizing::*, theme, Layout, UiState};
use super::common::text_cfg;
use super::{details_panel, sidebar};

pub fn window_frame<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let s    = state.scales;
    let pos  = state.window_pos;
    let size = state.window_size;

    let border          = s.u(ScaleType::Square, 2);
    let corner_radius   = s.f(ScaleType::Square, RADIUS_XL);
    let title_bar_h     = s.f(ScaleType::Y, TITLE_BAR_H);
    let content_padding = s.f(ScaleType::Y, GAP_XL as f32);
    let content_h       = (size.y - title_bar_h - content_padding * 2.0).max(0.0);

    let mut window = Declaration::new();
    window
        .id(clay.id("MainWindow"))
        .floating()
        .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
        .attach_points(
            clay_layout::elements::FloatingAttachPointType::LeftTop,
            clay_layout::elements::FloatingAttachPointType::LeftTop,
        )
        .offset(pos)
        .end()
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(size.x))
        .height(fixed!(size.y))
        .end()
        .background_color(theme::ROOT_BG)
        .corner_radius()
        .all(corner_radius)
        .end()
        .border()
        .all_directions(border)
        .color(theme::WINDOW_BORDER)
        .end();

    clay.with(&window, |clay| {
        window_title_bar(clay, state);

        let padding_x  = s.f(ScaleType::X, GAP_XL as f32);
        let gap_x      = padding_x;
        let inner_w    = (size.x - padding_x * 2.0).max(0.0);
        let available_w = (inner_w - gap_x).max(0.0);

        let sidebar_ratio = if available_w < 400.0 { 0.32 } else { 0.38 };
        let min_sidebar   = 140.0_f32.min(available_w * 0.4);
        let max_sidebar   = 260.0_f32.min(available_w * 0.42);
        let sidebar_w     = (available_w * sidebar_ratio).clamp(min_sidebar, max_sidebar);
        let details_w     = (available_w - sidebar_w).max(0.0);

        let mut content = Declaration::new();
        content
            .id(clay.id("WindowContent"))
            .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(fixed!(size.x))
            .height(fixed!(content_h + content_padding * 2.0))
            .padding(s.pad_all(GAP_XL))
            .child_gap(s.u(ScaleType::X, GAP_XL))
            .end()
            .clip(true, true, Vector2::new(0.0, 0.0));

        clay.with(&content, |clay| {
            sidebar(clay, state, sidebar_w, content_h);
            let selected = &state.users[state.selected_user];
            details_panel(clay, state, selected, content_h, details_w);
        });

        window_resize_handles(clay, state);
    });
}

fn window_title_bar<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let s = state.scales;
    let title_id = clay.id("WindowTitleBar");
    state.window_title_id = Some(title_id.id);

    let mut bar = Declaration::new();
    bar.id(title_id)
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, TITLE_BAR_H)))
        .padding(s.pad(PAD_LG, PAD_LG, GAP_SM, GAP_SM))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::TITLE_BAR_BG)
        .corner_radius()
        .top_left(s.f(ScaleType::Square, RADIUS_XL))
        .top_right(s.f(ScaleType::Square, RADIUS_XL))
        .end();

    clay.with(&bar, |clay| {
        clay.text("Clay Panel", text_cfg(s, FONT_MD, theme::TEXT_LIGHT));
    });
}

fn window_resize_handles<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let s    = state.scales;
    let size = state.window_size;

    let edge        = s.f(ScaleType::Square, 12.0);
    let corner      = s.f(ScaleType::Square, 20.0);
    let extend      = s.f(ScaleType::Square, 4.0);
    let transparent = Color::u_rgba(0, 0, 0, 0);

    let handle = |clay: &mut Layout<'a>, label: &str, offset: Vector2, w: f32, h: f32| {
        let id = clay.id(label);
        let mut decl = Declaration::new();
        decl.id(id)
            .floating()
            .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
            .attach_points(
                clay_layout::elements::FloatingAttachPointType::LeftTop,
                clay_layout::elements::FloatingAttachPointType::LeftTop,
            )
            .offset(offset)
            .pointer_capture_mode(clay_layout::elements::PointerCaptureMode::Capture)
            .end()
            .layout()
            .width(fixed!(w))
            .height(fixed!(h))
            .end()
            .background_color(transparent);
        clay.with(&decl, |_| {});
        id.id
    };

    state.window_resize_left_id = Some(handle(
        clay,
        "ResizeL",
        Vector2::new(-extend, corner),
        edge,
        size.y - corner * 2.0,
    ));
    state.window_resize_right_id = Some(handle(
        clay,
        "ResizeR",
        Vector2::new(size.x - edge + extend, corner),
        edge,
        size.y - corner * 2.0,
    ));
    state.window_resize_top_id = Some(handle(
        clay,
        "ResizeT",
        Vector2::new(corner, -extend),
        size.x - corner * 2.0,
        edge,
    ));
    state.window_resize_bottom_id = Some(handle(
        clay,
        "ResizeB",
        Vector2::new(corner, size.y - edge + extend),
        size.x - corner * 2.0,
        edge,
    ));

    state.window_resize_tl_id = Some(handle(
        clay,
        "ResizeTL",
        Vector2::new(-extend, -extend),
        corner,
        corner,
    ));
    state.window_resize_tr_id = Some(handle(
        clay,
        "ResizeTR",
        Vector2::new(size.x - corner + extend, -extend),
        corner,
        corner,
    ));
    state.window_resize_bl_id = Some(handle(
        clay,
        "ResizeBL",
        Vector2::new(-extend, size.y - corner + extend),
        corner,
        corner,
    ));
    state.window_resize_br_id = Some(handle(
        clay,
        "ResizeBR",
        Vector2::new(size.x - corner + extend, size.y - corner + extend),
        corner,
        corner,
    ));
}
