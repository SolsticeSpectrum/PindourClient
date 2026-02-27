use crate::modules::Setting;
use crate::ui::nvg_surface::NvgSurface;
use crate::ui::theme::{self, TGL_W, TGL_H, CR_SM, SET_H};
use super::{toggle::paint_toggle, slider::paint_slider};

pub fn paint_setting(s: &mut NvgSurface, cx: i32, cw: i32, sy: i32, sh: i32, setting: &Setting) {
    let label_w = (cw as f32 * 0.55) as i32;
    let (td, tg, tb, _) = theme::TXT_DIM;
    let (ta, tga, tba, _) = theme::ACCENT;
    let (tt, ttg, ttb, _) = theme::TXT;

    match setting {
        Setting::Bool { name, value, .. } => {
            s.push_text_abs((cx+12) as f32, sy as f32, label_w as f32, sh as f32,
                11, td as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);
            let tgl_x = cx + cw - TGL_W - 8;
            let tgl_y = sy + (sh - TGL_H) / 2;
            paint_toggle(s, tgl_x, tgl_y, TGL_W, TGL_H, *value);
        }
        Setting::Float { name, value, min, max, decimals, .. } => {
            s.push_text_abs((cx+12) as f32, sy as f32, label_w as f32, (sh-8) as f32,
                11, td as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);
            let val_str = format!("{:.prec$}", value, prec = *decimals as usize);
            s.push_text_abs((cx+cw-52) as f32, sy as f32, 46.0, (sh-8) as f32,
                10, ta as f32/255.0, tga as f32/255.0, tba as f32/255.0, 1.0, &val_str);
            let slx = cx + 8;
            let slw = cw - 16;
            let t = if max > min { (value - min) / (max - min) } else { 0.0 };
            paint_slider(s, slx, sy + sh - 9, slw, t);
        }
        Setting::Int { name, value, min, max, .. } => {
            s.push_text_abs((cx+12) as f32, sy as f32, label_w as f32, (sh-8) as f32,
                11, td as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);
            s.push_text_abs((cx+cw-52) as f32, sy as f32, 46.0, (sh-8) as f32,
                10, ta as f32/255.0, tga as f32/255.0, tba as f32/255.0, 1.0, &value.to_string());
            let slx = cx + 8;
            let slw = cw - 16;
            let t = if max > min { (*value - *min) as f32 / (*max - *min) as f32 } else { 0.0 };
            paint_slider(s, slx, sy + sh - 9, slw, t);
        }
        Setting::Enum { name, value, options, .. } => {
            s.push_text_abs((cx+12) as f32, sy as f32, (cw as f32 * 0.38) as f32, sh as f32,
                11, td as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);
            let pill_start = cx + (cw as f32 * 0.42) as i32;
            let pill_total = cx + cw - 8 - pill_start;
            let n = options.len() as i32;
            let pill_w = ((pill_total / n) - 2).max(20);
            for (oi, opt) in options.iter().enumerate() {
                let px2 = pill_start + oi as i32 * (pill_w + 2);
                let py2 = sy + 4;
                let ph  = sh - 8;
                let (r, g, b) = if oi == *value {
                    (theme::ACCENT.0, theme::ACCENT.1, theme::ACCENT.2)
                } else {
                    (theme::TOGGLE_OFF.0, theme::TOGGLE_OFF.1, theme::TOGGLE_OFF.2)
                };
                s.push_rounded_rect(px2, py2, px2+pill_w, py2+ph,
                    CR_SM, CR_SM, CR_SM, CR_SM,
                    r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0);
                let (tr, tg2, tb2) = if oi == *value { (0u8, 0u8, 0u8) } else { (td, tg, tb) };
                s.push_text_abs(px2 as f32, py2 as f32, pill_w as f32, ph as f32,
                    10, tr as f32/255.0, tg2 as f32/255.0, tb2 as f32/255.0, 1.0, opt);
            }
        }
        Setting::String { name, value, .. } => {
            s.push_text_abs((cx+12) as f32, sy as f32, label_w as f32, sh as f32,
                11, td as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);
            s.push_text_abs(cx as f32 + cw as f32 * 0.45, sy as f32,
                cw as f32 * 0.5, sh as f32,
                11, tt as f32/255.0, ttg as f32/255.0, ttb as f32/255.0, 1.0, value);
        }
        Setting::Dropdown { .. } => {
            // Render collapsed header only; open state is painted by clickgui after scissor
            paint_dropdown(s, cx, cw, sy, sh, setting, false);
        }
    }
}

/// Paint a dropdown setting.
/// `is_open=false`: render collapsed header row only.
/// `is_open=true`: render collapsed header PLUS the floating options list below.
pub fn paint_dropdown(
    s: &mut NvgSurface,
    cx: i32, cw: i32,
    sy: i32, sh: i32,
    setting: &Setting,
    is_open: bool,
) {
    let Setting::Dropdown { name, value, options, .. } = setting else { return; };

    let (td, tg, tb, _) = theme::TXT_DIM;
    let (ta, tga, tba, _) = theme::ACCENT;
    let label_w = (cw as f32 * 0.55) as i32;

    // Label
    s.push_text_abs((cx+12) as f32, sy as f32, label_w as f32, sh as f32,
        11, td as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);

    // Current value button with chevron
    let btn_w = (cw as f32 * 0.38) as i32;
    let btn_x = cx + cw - btn_w - 8;
    let btn_y = sy + 4;
    let btn_h = sh - 8;

    let (br, bg, bb, _) = theme::TOGGLE_OFF;
    s.push_rounded_rect(btn_x, btn_y, btn_x+btn_w, btn_y+btn_h,
        CR_SM, CR_SM, CR_SM, CR_SM,
        br as f32/255.0, bg as f32/255.0, bb as f32/255.0, 1.0);

    let cur_label = options.get(*value).copied().unwrap_or("");
    let chevron = if is_open { "▴" } else { "▾" };
    let display = format!("{} {}", cur_label, chevron);
    s.push_text_abs(btn_x as f32, btn_y as f32, btn_w as f32, btn_h as f32,
        10, ta as f32/255.0, tga as f32/255.0, tba as f32/255.0, 1.0, &display);

    if is_open {
        // Floating options panel below the header row
        let panel_y = sy + sh;
        let panel_h = options.len() as i32 * SET_H;
        let (pr, pg, pb, _) = theme::HEADER_BG;
        s.push_rounded_rect(cx+8, panel_y, cx+cw-8, panel_y+panel_h,
            0.0, 0.0, CR_SM, CR_SM,
            pr as f32/255.0, pg as f32/255.0, pb as f32/255.0, 1.0);

        for (oi, opt) in options.iter().enumerate() {
            let oy = panel_y + oi as i32 * SET_H;
            let selected = oi == *value;
            let (tr, tg2, tb2) = if selected {
                (ta, tga, tba)
            } else {
                (td, tg, tb)
            };
            s.push_text_abs((cx+16) as f32, oy as f32, (cw-24) as f32, SET_H as f32,
                11, tr as f32/255.0, tg2 as f32/255.0, tb2 as f32/255.0, 1.0, opt);
        }
    }
}
