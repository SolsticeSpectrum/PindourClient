use clay_layout::{
    Declaration,
    fixed,
    grow,
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    Color,
};

use crate::ui::{Layout, UiState, theme};
use super::common::{pad, pad_all, sfx, sfy, sfs, sux, sus, text_cfg};
use super::{details_panel, sidebar};

/// Window layout constants
const TITLE_BAR_HEIGHT: f32 = 36.0;
const CONTENT_PADDING: f32 = 24.0;

/// Render the main window frame
pub fn window_frame<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
    window_size: Vector2,
) {
    let pos = state.window_pos;
    let size = window_size;
    let border = sus(scale_square, 2);
    let corner_radius = sfs(scale_square, 16.0);

    // Calculate content area dimensions
    let title_bar_h = sfy(scale_y, TITLE_BAR_HEIGHT);
    let content_padding = sfy(scale_y, CONTENT_PADDING);
    let content_h = (size.y - title_bar_h - content_padding * 2.0).max(0.0);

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
        window_title_bar(clay, state, scale_x, scale_y, scale_text, scale_square);

        // Use X scale for horizontal measurements
        let padding_x = sfx(scale_x, CONTENT_PADDING);
        let gap_x = sfx(scale_x, CONTENT_PADDING);

        // Inner width after left+right padding
        let inner_w = (size.x - padding_x * 2.0).max(0.0);
        // Available for sidebar + details (gap is separate)
        let available_w = (inner_w - gap_x).max(0.0);

        // Sidebar gets ~35% of available, shrinks more at narrow widths
        let sidebar_ratio = if available_w < 400.0 { 0.32 } else { 0.38 };
        let min_sidebar = 140.0_f32.min(available_w * 0.4);
        let max_sidebar = 260.0_f32.min(available_w * 0.42);
        let sidebar_w = (available_w * sidebar_ratio).clamp(min_sidebar, max_sidebar);

        // Details panel gets remaining width
        let details_w = (available_w - sidebar_w).max(0.0);

        let mut content = Declaration::new();
        content
            .id(clay.id("WindowContent"))
            .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(fixed!(size.x))
            .height(fixed!(content_h + content_padding * 2.0))
            .padding(pad_all(scale_x, scale_y, 24))
            .child_gap(sux(scale_x, 24))
            .end()
            .clip(true, true, Vector2::new(0.0, 0.0));

        clay.with(&content, |clay| {
            sidebar(
                clay,
                state,
                scale_x,
                scale_y,
                scale_text,
                scale_square,
                sidebar_w,
                content_h,
            );
            let selected_index = state.selected_user;
            let selected = &state.users[selected_index];
            details_panel(clay, selected, scale_x, scale_y, scale_text, scale_square, content_h, details_w);
        });

        window_resize_handles(clay, state, scale_square, size);
    });
}

/// Render the window title bar
pub fn window_title_bar<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    scale_x: f32,
    scale_y: f32,
    scale_text: f32,
    scale_square: f32,
) {
    let mut bar = Declaration::new();
    let title_id = clay.id("WindowTitleBar");
    state.window_title_id = Some(title_id.id);
    bar.id(title_id)
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(sfy(scale_y, 36.0)))
        .padding(pad(scale_x, scale_y, 12, 12, 6, 6))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::TITLE_BAR_BG)
        .corner_radius()
        .top_left(sfs(scale_square, 16.0))
        .top_right(sfs(scale_square, 16.0))
        .end();

    clay.with(&bar, |clay| {
        clay.text("Clay Panel", text_cfg(scale_text, 14, theme::TEXT_LIGHT));
    });
}

/// Render invisible resize handles around the window
pub fn window_resize_handles<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    scale_square: f32,
    size: Vector2,
) {
    let edge_thickness = sfs(scale_square, 12.0);
    let corner_size = sfs(scale_square, 20.0);
    let outside_extend = sfs(scale_square, 4.0);
    let handle_color = Color::u_rgba(0, 0, 0, 0);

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
            .background_color(handle_color);
        clay.with(&decl, |_| {});
        id.id
    };

    // Edge handles (extend slightly outside)
    state.window_resize_left_id = Some(handle(
        clay,
        "WindowResizeLeft",
        Vector2::new(-outside_extend, corner_size),
        edge_thickness,
        size.y - corner_size * 2.0,
    ));
    state.window_resize_right_id = Some(handle(
        clay,
        "WindowResizeRight",
        Vector2::new(size.x - edge_thickness + outside_extend, corner_size),
        edge_thickness,
        size.y - corner_size * 2.0,
    ));
    state.window_resize_top_id = Some(handle(
        clay,
        "WindowResizeTop",
        Vector2::new(corner_size, -outside_extend),
        size.x - corner_size * 2.0,
        edge_thickness,
    ));
    state.window_resize_bottom_id = Some(handle(
        clay,
        "WindowResizeBottom",
        Vector2::new(corner_size, size.y - edge_thickness + outside_extend),
        size.x - corner_size * 2.0,
        edge_thickness,
    ));

    // Corner handles (squares extending slightly outside)
    state.window_resize_tl_id = Some(handle(
        clay,
        "WindowResizeTL",
        Vector2::new(-outside_extend, -outside_extend),
        corner_size,
        corner_size,
    ));
    state.window_resize_tr_id = Some(handle(
        clay,
        "WindowResizeTR",
        Vector2::new(size.x - corner_size + outside_extend, -outside_extend),
        corner_size,
        corner_size,
    ));
    state.window_resize_bl_id = Some(handle(
        clay,
        "WindowResizeBL",
        Vector2::new(-outside_extend, size.y - corner_size + outside_extend),
        corner_size,
        corner_size,
    ));
    state.window_resize_br_id = Some(handle(
        clay,
        "WindowResizeBR",
        Vector2::new(size.x - corner_size + outside_extend, size.y - corner_size + outside_extend),
        corner_size,
        corner_size,
    ));
}
