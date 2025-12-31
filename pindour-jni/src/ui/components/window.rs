use clay_layout::{
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    Color,
    Declaration,
    fixed,
    grow,
};

use crate::modules::{Module, Setting};
use crate::ui::{sizing::*, theme, Layout, UiState};
use super::common::text_cfg;
use super::{category_sidebar, modules, settings};

pub fn window_frame_with_modules<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    modules: &mut [Box<dyn Module>],
) {
    let s    = state.scales;
    let pos  = state.win_pos;
    let size = state.win_size;

    let border    = s.u(ScaleType::Square, 1);
    let radius    = s.f(ScaleType::Square, RADIUS_LG);
    let title_h   = s.f(ScaleType::Y, TITLE_BAR_H);
    let pad       = s.f(ScaleType::Y, PAD_MD as f32);
    let content_h = (size.y - title_h - pad * 2.0).max(0.0);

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
        .background_color(theme::BG_MAIN)
        .corner_radius()
        .all(radius)
        .end()
        .border()
        .all_directions(border)
        .color(theme::WINDOW_BORDER)
        .end();

    clay.with(&window, |clay| {
        window_title_bar(clay, state);

        let _gap = s.f(ScaleType::X, GAP_SM as f32);

        let mut content = Declaration::new();
        content
            .id(clay.id("WindowContent"))
            .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(fixed!(size.x))
            .height(fixed!(content_h + pad * 2.0))
            .padding(s.pad(PAD_SM, PAD_SM, PAD_MD, PAD_MD))
            .child_gap(s.u(ScaleType::X, GAP_SM))
            .end()
            .clip(true, true, Vector2::new(0.0, 0.0));

        clay.with(&content, |clay| {
            category_sidebar(clay, state, content_h);

            let mod_res = modules::module_list(
                clay,
                state,
                modules,
                state.sel_cat,
                content_h,
            );

            if mod_res.sel_idx != state.sel_mod {
                state.sel_mod = mod_res.sel_idx;
            }

            let sel_mod = state.sel_mod.and_then(|idx| modules.get(idx).map(|m| m.as_ref()));
            let mod_enabled = sel_mod.map(|m| m.is_enabled()).unwrap_or(false);
            let settings: Vec<Setting> = sel_mod
                .map(|m| m.settings().to_vec())
                .unwrap_or_default();

            let settings_res = settings::settings_panel(
                clay,
                state,
                sel_mod,
                mod_enabled,
                &settings,
                content_h,
            );

            if let Some(idx) = state.sel_mod {
                if settings_res.toggle {
                    if let Some(module) = modules.get_mut(idx) {
                        module.toggle();
                    }
                }

                if let Some(module) = modules.get_mut(idx) {
                    for (set_idx, change) in settings_res.changes {
                        if let Some(setting) = module.settings_mut().get_mut(set_idx) {
                            match change {
                            settings::SettingChange::Bool(v) => setting.set_bool(v),
                            settings::SettingChange::Float(v) => setting.set_float(v),
                            settings::SettingChange::Enum(v) => setting.set_enum(v),
                            }
                        }
                    }
                }
            }
        });

        window_resize_handles(clay, state);
    });
}

fn window_title_bar<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let s = state.scales;
    let title_id = clay.id("WindowTitleBar");
    state.title_id = Some(title_id.id);

    let mut bar = Declaration::new();
    bar.id(title_id)
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, TITLE_BAR_H)))
        .padding(s.pad(PAD_LG, PAD_LG, PAD_SM, PAD_SM))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .end()
        .background_color(theme::TITLE_BAR)
        .corner_radius()
        .top_left(s.f(ScaleType::Square, RADIUS_LG))
        .top_right(s.f(ScaleType::Square, RADIUS_LG))
        .end();

    clay.with(&bar, |clay| {
        clay.text("Pindour Client", text_cfg(s, FONT_MD, theme::TEXT_PRIMARY));
    });
}

fn window_resize_handles<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let s    = state.scales;
    let size = state.win_size;

    let edge        = s.f(ScaleType::Square, 10.0);
    let corner      = s.f(ScaleType::Square, 16.0);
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

    state.rsz_l_id = Some(handle(
        clay,
        "ResizeL",
        Vector2::new(-extend, corner),
        edge,
        size.y - corner * 2.0,
    ));
    state.rsz_r_id = Some(handle(
        clay,
        "ResizeR",
        Vector2::new(size.x - edge + extend, corner),
        edge,
        size.y - corner * 2.0,
    ));
    state.rsz_t_id = Some(handle(
        clay,
        "ResizeT",
        Vector2::new(corner, -extend),
        size.x - corner * 2.0,
        edge,
    ));
    state.rsz_b_id = Some(handle(
        clay,
        "ResizeB",
        Vector2::new(corner, size.y - edge + extend),
        size.x - corner * 2.0,
        edge,
    ));

    state.rsz_tl_id = Some(handle(
        clay,
        "ResizeTL",
        Vector2::new(-extend, -extend),
        corner,
        corner,
    ));
    state.rsz_tr_id = Some(handle(
        clay,
        "ResizeTR",
        Vector2::new(size.x - corner + extend, -extend),
        corner,
        corner,
    ));
    state.rsz_bl_id = Some(handle(
        clay,
        "ResizeBL",
        Vector2::new(-extend, size.y - corner + extend),
        corner,
        corner,
    ));
    state.rsz_br_id = Some(handle(
        clay,
        "ResizeBR",
        Vector2::new(size.x - corner + extend, size.y - corner + extend),
        corner,
        corner,
    ));
}
