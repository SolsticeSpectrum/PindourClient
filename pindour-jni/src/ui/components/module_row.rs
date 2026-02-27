use crate::ui::nvg_surface::NvgSurface;
use crate::ui::theme::{self, MOD_H, TGL_W, TGL_H};
use super::toggle::paint_toggle;

pub fn paint_module_row(
    s: &mut NvgSurface,
    cx: i32, cw: i32, ry: i32,
    name: &str,
    enabled: bool,
    expanded: bool,
    hovered: bool,
    row_idx: usize,
) {
    // Row background
    if expanded {
        let (r,g,b,a) = theme::HEADER_BG;
        s.push_rounded_rect(cx, ry, cx+cw, ry+MOD_H, 0.0, 0.0, 0.0, 0.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
    } else if hovered {
        let (r,g,b,a) = theme::HOVER_TINT;
        s.push_rounded_rect(cx, ry, cx+cw, ry+MOD_H, 0.0, 0.0, 0.0, 0.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
    } else if row_idx % 2 == 0 {
        let (r,g,b,a) = theme::ROW_ALT;
        s.push_rounded_rect(cx, ry, cx+cw, ry+MOD_H, 0.0, 0.0, 0.0, 0.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
    }

    // Enabled accent bar
    if enabled {
        let (r,g,b,a) = theme::ACCENT;
        s.push_rounded_rect(cx, ry+6, cx+3, ry+MOD_H-6, 0.0, 2.0, 0.0, 2.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
    }

    // Module name
    let (tr, tg, tb, _) = if enabled { theme::TXT } else { theme::TXT_DIM };
    s.push_text_abs((cx+12) as f32, ry as f32,
        (cw - TGL_W - 24) as f32, MOD_H as f32,
        12, tr as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, name);

    // Toggle
    let tgl_x = cx + cw - TGL_W - 8;
    let tgl_y = ry + (MOD_H - TGL_H) / 2;
    paint_toggle(s, tgl_x, tgl_y, TGL_W, TGL_H, enabled);

    // Row separator
    s.push_rounded_rect(cx+8, ry+MOD_H-1, cx+cw-8, ry+MOD_H,
        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.25);
}
