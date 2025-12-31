use clay_layout::{
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    Declaration,
    fixed,
    grow,
};

use crate::modules::{Category, Module};
use crate::ui::{sizing::*, theme, Layout, UiState};
use super::common::text_cfg;

pub struct ModuleListResult {
    pub sel_idx:  Option<usize>,
}

pub fn module_list<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    modules: &[Box<dyn Module>],
    category: Category,
    height: f32,
) -> ModuleListResult {
    let s      = state.scales;
    let list_w = s.f(ScaleType::X, MODULE_LIST_W);
    let item_h = s.f(ScaleType::Y, MODULE_ITEM_H);
    let clicked = state.mouse_clicked();

    let mods: Vec<(usize, &dyn Module)> = modules
        .iter()
        .enumerate()
        .filter(|(_, m)| m.category() == category)
        .map(|(i, m)| (i, m.as_ref()))
        .collect();

    let mut res = ModuleListResult {
        sel_idx: state.sel_mod,
    };

    let mut panel = Declaration::new();
    panel
        .id(clay.id("ModuleListPanel"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(fixed!(list_w))
        .height(fixed!(height))
        .padding(s.pad(PAD_SM, PAD_SM, PAD_MD, PAD_MD))
        .child_gap(s.u(ScaleType::Y, GAP_XS))
        .end();

    clay.with(&panel, |clay| {
        let mut header = Declaration::new();
        header
            .id(clay.id("ModuleListHeader"))
            .layout()
            .width(grow!())
            .height(fixed!(s.f(ScaleType::Y, 20.0)))
            .padding(s.pad(PAD_SM, PAD_SM, PAD_XS, PAD_XS))
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end();

        clay.with(&header, |clay| {
            clay.text(category.name(), text_cfg(s, FONT_SM, theme::TEXT_SECONDARY));
        });

        let scroll_h = height - s.f(ScaleType::Y, 36.0);
        let scroll_id = clay.id("ModuleListScroll");
        state.scroll.cont_id = Some(scroll_id.id);

        let mut scroll = Declaration::new();
        scroll
            .id(scroll_id)
            .layout()
            .direction(LayoutDirection::TopToBottom)
            .width(grow!())
            .height(fixed!(scroll_h))
            .child_gap(s.u(ScaleType::Y, GAP_XS))
            .end()
            .clip(false, true, Vector2::new(0.0, state.scroll.off_y));

        clay.with(&scroll, |clay| {
            for (list_idx, (global_idx, module)) in mods.iter().enumerate() {
                let is_sel  = state.sel_mod == Some(*global_idx);
                let enabled = module.is_enabled();

                let id      = clay.id_index("ModuleItem", list_idx as u32);
                let hovered = clay.pointer_over(id);

                if hovered && clicked {
                    res.sel_idx = Some(*global_idx);
                }

                let bg = if is_sel {
                    theme::BG_SELECTED
                } else if hovered {
                    theme::MODULE_HOVER
                } else {
                    theme::BG_INACTIVE
                };

                let text = if enabled || is_sel {
                    theme::TEXT_PRIMARY
                } else {
                    theme::TEXT_SECONDARY
                };

                let mut item = Declaration::new();
                item.id(id)
                    .layout()
                    .direction(LayoutDirection::LeftToRight)
                    .width(grow!())
                    .height(fixed!(item_h))
                    .padding(s.pad(PAD_MD, PAD_MD, PAD_SM, PAD_SM))
                    .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
                    .child_gap(s.u(ScaleType::X, GAP_SM))
                    .end()
                    .background_color(bg)
                    .corner_radius()
                    .all(s.f(ScaleType::Square, RADIUS_SM))
                    .end();

                clay.with(&item, |clay| {
                    if enabled {
                        let mut dot = Declaration::new();
                        dot.id(clay.id_index_local("EnabledDot", list_idx as u32))
                            .layout()
                            .width(fixed!(s.f(ScaleType::Square, 6.0)))
                            .height(fixed!(s.f(ScaleType::Square, 6.0)))
                            .end()
                            .background_color(theme::TOGGLE_ENABLED)
                            .corner_radius()
                            .all(3.0)
                            .end();
                        clay.with(&dot, |_| {});
                    }

                    clay.text(module.name(), text_cfg(s, FONT_MD, text));
                });
            }
        });
    });

    res
}
