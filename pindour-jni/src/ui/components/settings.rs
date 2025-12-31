use clay_layout::{
    layout::{Alignment, LayoutAlignmentX, LayoutAlignmentY, LayoutDirection},
    math::Vector2,
    Declaration,
    fixed,
    grow,
};

use crate::modules::{Module, Setting};
use crate::ui::{sizing::*, theme, Layout, UiState};
use super::common::text_cfg;

pub struct SettingsPanelResult {
    pub toggle:  bool,
    pub changes: Vec<(usize, SettingChange)>,
}

pub enum SettingChange {
    Bool(bool),
    Float(f32),
    Enum(usize),
}

pub fn settings_panel<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    module: Option<&dyn Module>,
    mod_enabled: bool,
    settings: &[Setting],
    height: f32,
) -> SettingsPanelResult {
    let s = state.scales;

    let mut res = SettingsPanelResult {
        toggle:  false,
        changes: Vec::new(),
    };

    let mut panel = Declaration::new();
    panel
        .id(clay.id("SettingsPanel"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(fixed!(height))
        .padding(s.pad(PAD_LG, PAD_LG, PAD_MD, PAD_MD))
        .child_gap(s.u(ScaleType::Y, GAP_MD))
        .end()
        .background_color(theme::BG_MAIN)
        .corner_radius()
        .all(s.f(ScaleType::Square, RADIUS_MD))
        .end();

    clay.with(&panel, |clay| {
        if let Some(module) = module {
            module_header(clay, state, module, mod_enabled, &mut res);

            if !module.description().is_empty() {
                let mut desc = Declaration::new();
                desc.id(clay.id("ModuleDescription"))
                    .layout()
                    .width(grow!())
                    .padding(s.pad(PAD_SM, PAD_SM, PAD_XS, PAD_XS))
                    .end();

                clay.with(&desc, |clay| {
                    clay.text(module.description(), text_cfg(s, FONT_SM, theme::TEXT_MUTED));
                });
            }

            let settings_h = height - s.f(ScaleType::Y, 100.0);
            settings_list(clay, state, settings, settings_h, &mut res);
        } else {
            let mut placeholder = Declaration::new();
            placeholder
                .id(clay.id("NoModuleSelected"))
                .layout()
                .width(grow!())
                .height(grow!())
                .child_alignment(Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Center))
                .end();

            clay.with(&placeholder, |clay| {
                clay.text("Select a module", text_cfg(s, FONT_MD, theme::TEXT_MUTED));
            });
        }
    });

    res
}

fn module_header<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    module: &dyn Module,
    enabled: bool,
    res: &mut SettingsPanelResult,
) {
    let s       = state.scales;
    let clicked = state.mouse_clicked();

    let mut header = Declaration::new();
    header
        .id(clay.id("ModuleHeader"))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, 40.0)))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .child_gap(s.u(ScaleType::X, GAP_MD))
        .end();

    clay.with(&header, |clay| {
        let mut name = Declaration::new();
        name.id(clay.id("ModuleName"))
            .layout()
            .width(grow!())
            .height(grow!())
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end();

        clay.with(&name, |clay| {
            clay.text(module.name(), text_cfg(s, FONT_XL, theme::TEXT_PRIMARY));
        });

        let toggle_id = clay.id("EnableToggle");
        let handle_id = clay.id("EnableToggleHandle");
        let hovered   = clay.pointer_over(toggle_id) || clay.pointer_over(handle_id);

        if hovered && clicked {
            res.toggle = true;
        }

        let toggle_w   = s.f(ScaleType::X, TOGGLE_W);
        let toggle_h   = s.f(ScaleType::Y, TOGGLE_H);
        let handle_sz  = toggle_h - 4.0;

        let bg = if enabled {
            if hovered { theme::TOGGLE_HOVER } else { theme::TOGGLE_ENABLED }
        } else {
            if hovered { theme::BG_HOVER } else { theme::BG_INACTIVE }
        };

        let mut toggle = Declaration::new();
        toggle
            .id(toggle_id)
            .layout()
            .width(fixed!(toggle_w))
            .height(fixed!(toggle_h))
            .end()
            .background_color(bg)
            .corner_radius()
            .all(toggle_h / 2.0)
            .end();

        clay.with(&toggle, |clay| {
            let handle_x = if enabled { toggle_w - handle_sz - 2.0 } else { 2.0 };

            let mut handle = Declaration::new();
            handle
                .id(handle_id)
                .floating()
                .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
                .attach_points(
                    clay_layout::elements::FloatingAttachPointType::LeftTop,
                    clay_layout::elements::FloatingAttachPointType::LeftTop,
                )
                .offset(Vector2::new(handle_x, 2.0))
                .end()
                .layout()
                .width(fixed!(handle_sz))
                .height(fixed!(handle_sz))
                .end()
                .background_color(if enabled { theme::BG_MAIN } else { theme::TEXT_MUTED })
                .corner_radius()
                .all(handle_sz / 2.0)
                .end();

            clay.with(&handle, |_| {});
        });
    });
}

fn settings_list<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    settings: &[Setting],
    height: f32,
    res: &mut SettingsPanelResult,
) {
    let s = state.scales;

    let mut list = Declaration::new();
    list.id(clay.id("SettingsList"))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .height(fixed!(height))
        .child_gap(s.u(ScaleType::Y, GAP_SM))
        .end();

    clay.with(&list, |clay| {
        for (idx, setting) in settings.iter().enumerate() {
            match setting {
                Setting::Bool { name, description, value } => {
                    bool_setting(clay, state, idx, name, description, *value, res);
                }
                Setting::Float { name, description, value, min, max, decimals } => {
                    float_setting(clay, state, idx, name, description, *value, *min, *max, *decimals, res);
                }
                Setting::Int { name, description, value, min, max } => {
                    int_setting(clay, state, idx, name, description, *value, *min, *max, res);
                }
                Setting::Enum { name, description, value, options } => {
                    enum_setting(clay, state, idx, name, description, *value, options, res);
                }
                Setting::String { name, description: _, value: _, placeholder: _ } => {
                    let mut row = Declaration::new();
                    row.id(clay.id_index("SettingString", idx as u32))
                        .layout()
                        .direction(LayoutDirection::LeftToRight)
                        .width(grow!())
                        .height(fixed!(s.f(ScaleType::Y, SETTING_ITEM_H)))
                        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
                        .end();

                    clay.with(&row, |clay| {
                        clay.text(name, text_cfg(s, FONT_MD, theme::TEXT_SECONDARY));
                    });
                }
            }
        }
    });
}

fn bool_setting<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    idx: usize,
    name: &str,
    _desc: &str,
    value: bool,
    res: &mut SettingsPanelResult,
) {
    let s       = state.scales;
    let clicked = state.mouse_clicked();

    let mut row = Declaration::new();
    row.id(clay.id_index("SettingBool", idx as u32))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, SETTING_ITEM_H)))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .child_gap(s.u(ScaleType::X, GAP_MD))
        .end();

    clay.with(&row, |clay| {
        let mut label = Declaration::new();
        label
            .id(clay.id_index_local("BoolLabel", idx as u32))
            .layout()
            .width(grow!())
            .height(grow!())
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end();

        clay.with(&label, |clay| {
            clay.text(name, text_cfg(s, FONT_MD, theme::TEXT_SECONDARY));
        });

        let toggle_id = clay.id_index_local("BoolToggle", idx as u32);
        let handle_id = clay.id_index_local("BoolHandle", idx as u32);
        let hovered   = clay.pointer_over(toggle_id) || clay.pointer_over(handle_id);

        if hovered && clicked {
            res.changes.push((idx, SettingChange::Bool(!value)));
        }

        let toggle_w  = s.f(ScaleType::X, TOGGLE_W);
        let toggle_h  = s.f(ScaleType::Y, TOGGLE_H);
        let handle_sz = toggle_h - 4.0;

        let bg = if value {
            if hovered { theme::TOGGLE_HOVER } else { theme::TOGGLE_ENABLED }
        } else {
            if hovered { theme::BG_HOVER } else { theme::BG_INACTIVE }
        };

        let mut toggle = Declaration::new();
        toggle
            .id(toggle_id)
            .layout()
            .width(fixed!(toggle_w))
            .height(fixed!(toggle_h))
            .end()
            .background_color(bg)
            .corner_radius()
            .all(toggle_h / 2.0)
            .end();

        clay.with(&toggle, |clay| {
            let handle_x = if value { toggle_w - handle_sz - 2.0 } else { 2.0 };

            let mut handle = Declaration::new();
            handle
                .id(handle_id)
                .floating()
                .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
                .attach_points(
                    clay_layout::elements::FloatingAttachPointType::LeftTop,
                    clay_layout::elements::FloatingAttachPointType::LeftTop,
                )
                .offset(Vector2::new(handle_x, 2.0))
                .end()
                .layout()
                .width(fixed!(handle_sz))
                .height(fixed!(handle_sz))
                .end()
                .background_color(if value { theme::BG_MAIN } else { theme::TEXT_MUTED })
                .corner_radius()
                .all(handle_sz / 2.0)
                .end();

            clay.with(&handle, |_| {});
        });
    });
}

fn float_setting<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    idx: usize,
    name: &str,
    _desc: &str,
    value: f32,
    min: f32,
    max: f32,
    _decimals: u8,
    res: &mut SettingsPanelResult,
) {
    let s = state.scales;

    let mut row = Declaration::new();
    row.id(clay.id_index("SettingFloat", idx as u32))
        .layout()
        .direction(LayoutDirection::TopToBottom)
        .width(grow!())
        .child_gap(s.u(ScaleType::Y, GAP_XS))
        .end();

    clay.with(&row, |clay| {
        let mut label_row = Declaration::new();
        label_row
            .id(clay.id_index_local("FloatLabelRow", idx as u32))
            .layout()
            .direction(LayoutDirection::LeftToRight)
            .width(grow!())
            .height(fixed!(s.f(ScaleType::Y, 20.0)))
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end();

        clay.with(&label_row, |clay| {
            let mut label = Declaration::new();
            label
                .id(clay.id_index_local("FloatLabel", idx as u32))
                .layout()
                .width(grow!())
                .height(grow!())
                .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
                .end();

            clay.with(&label, |clay| {
                clay.text(name, text_cfg(s, FONT_MD, theme::TEXT_SECONDARY));
            });
        });

        let slider_id = clay.id_index_local("FloatSlider", idx as u32);
        let handle_id = clay.id_index_local("FloatHandle", idx as u32);
        let hovered   = clay.pointer_over(slider_id) || clay.pointer_over(handle_id);
        let slider_h  = s.f(ScaleType::Y, SLIDER_H);
        let handle_sz = s.f(ScaleType::Square, SLIDER_HANDLE);

        if hovered && state.mouse_clicked() {
            state.drag_slider = Some(idx);
        }

        let mut v = value;
        if state.drag_slider == Some(idx) && state.mouse_down {
            if let Some(bb) = clay.bounding_box(slider_id) {
                let x = (state.mouse.x - bb.x).clamp(0.0, bb.width);
                let t = if bb.width > 0.0 { x / bb.width } else { 0.0 };
                v = min + t * (max - min);
                res.changes.push((idx, SettingChange::Float(v)));
            }
        }

        let mut norm = (v - min) / (max - min);
        if norm < 0.0 { norm = 0.0; }
        if norm > 1.0 { norm = 1.0; }

        let mut slider_bg = Declaration::new();
        slider_bg
            .id(slider_id)
            .layout()
            .width(grow!())
            .height(fixed!(slider_h + handle_sz))
            .end();

        clay.with(&slider_bg, |clay| {
            let slider_w = clay.bounding_box(slider_id).map(|bb| bb.width).unwrap_or(1.0);
            let handle_x = (slider_w - handle_sz).max(0.0) * norm;
            let fill_w   = handle_x + handle_sz * 0.5;

            let mut track = Declaration::new();
            track
                .id(clay.id_index_local("FloatTrack", idx as u32))
                .floating()
                .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
                .attach_points(
                    clay_layout::elements::FloatingAttachPointType::LeftCenter,
                    clay_layout::elements::FloatingAttachPointType::LeftCenter,
                )
                .offset(Vector2::new(0.0, 0.0))
                .end()
                .layout()
                .width(grow!())
                .height(fixed!(slider_h))
                .end()
                .background_color(theme::SLIDER_BG)
                .corner_radius()
                .all(slider_h / 2.0)
                .end();

            clay.with(&track, |_| {});

            let mut fill = Declaration::new();
            fill
                .id(clay.id_index_local("FloatFill", idx as u32))
                .floating()
                .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
                .attach_points(
                    clay_layout::elements::FloatingAttachPointType::LeftCenter,
                    clay_layout::elements::FloatingAttachPointType::LeftCenter,
                )
                .offset(Vector2::new(0.0, 0.0))
                .end()
                .layout()
                .width(fixed!(fill_w))
                .height(fixed!(slider_h))
                .end()
                .background_color(theme::SLIDER_FILL)
                .corner_radius()
                .all(slider_h / 2.0)
                .end();

            clay.with(&fill, |_| {});

            let mut handle = Declaration::new();
            handle
                .id(handle_id)
                .floating()
                .attach_to(clay_layout::elements::FloatingAttachToElement::Parent)
                .attach_points(
                    clay_layout::elements::FloatingAttachPointType::LeftCenter,
                    clay_layout::elements::FloatingAttachPointType::LeftCenter,
                )
                .offset(Vector2::new(handle_x, 0.0))
                .end()
                .layout()
                .width(fixed!(handle_sz))
                .height(fixed!(handle_sz))
                .end()
                .background_color(theme::SLIDER_HANDLE)
                .corner_radius()
                .all(handle_sz / 2.0)
                .end();

            clay.with(&handle, |_| {});
        });
    });
}

fn int_setting<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    idx: usize,
    name: &str,
    _desc: &str,
    _value: i32,
    _min: i32,
    _max: i32,
    _res: &mut SettingsPanelResult,
) {
    let s = state.scales;

    let mut row = Declaration::new();
    row.id(clay.id_index("SettingInt", idx as u32))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, SETTING_ITEM_H)))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .child_gap(s.u(ScaleType::X, GAP_MD))
        .end();

    clay.with(&row, |clay| {
        let mut label = Declaration::new();
        label
            .id(clay.id_index_local("IntLabel", idx as u32))
            .layout()
            .width(grow!())
            .height(grow!())
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end();

        clay.with(&label, |clay| {
            clay.text(name, text_cfg(s, FONT_MD, theme::TEXT_SECONDARY));
        });
    });
}

fn enum_setting<'a>(
    clay: &mut Layout<'a>,
    state: &mut UiState,
    idx: usize,
    name: &str,
    _desc: &str,
    value: usize,
    options: &[&str],
    res: &mut SettingsPanelResult,
) {
    let s       = state.scales;
    let clicked = state.mouse_clicked();

    let mut row = Declaration::new();
    row.id(clay.id_index("SettingEnum", idx as u32))
        .layout()
        .direction(LayoutDirection::LeftToRight)
        .width(grow!())
        .height(fixed!(s.f(ScaleType::Y, SETTING_ITEM_H)))
        .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
        .child_gap(s.u(ScaleType::X, GAP_MD))
        .end();

    clay.with(&row, |clay| {
        let mut label = Declaration::new();
        label
            .id(clay.id_index_local("EnumLabel", idx as u32))
            .layout()
            .width(grow!())
            .height(grow!())
            .child_alignment(Alignment::new(LayoutAlignmentX::Left, LayoutAlignmentY::Center))
            .end();

        clay.with(&label, |clay| {
            clay.text(name, text_cfg(s, FONT_MD, theme::TEXT_SECONDARY));
        });

        let value_id = clay.id_index_local("EnumValue", idx as u32);
        let hovered  = clay.pointer_over(value_id);

        if hovered && clicked {
            let new_value = (value + 1) % options.len();
            res.changes.push((idx, SettingChange::Enum(new_value)));
        }

        let current = options.get(value).copied().unwrap_or("Unknown");

        let mut value_btn = Declaration::new();
        value_btn
            .id(value_id)
            .layout()
            .height(fixed!(s.f(ScaleType::Y, 24.0)))
            .padding(s.pad(PAD_MD, PAD_MD, PAD_XS, PAD_XS))
            .child_alignment(Alignment::new(LayoutAlignmentX::Center, LayoutAlignmentY::Center))
            .end()
            .background_color(if hovered { theme::BG_HOVER } else { theme::BG_INACTIVE })
            .corner_radius()
            .all(s.f(ScaleType::Square, RADIUS_SM))
            .end();

        clay.with(&value_btn, |clay| {
            clay.text(current, text_cfg(s, FONT_MD, theme::TEXT_PRIMARY));
        });
    });
}
