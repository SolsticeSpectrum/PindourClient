use crate::modules::Category;
use crate::ui::nvg_surface::{NvgSurface, RenderCmd};
use crate::ui::theme::{self, SIDEBAR_W, LOGO_H, CAT_H, CR, CR_SM};

/// img_id for each category (1-indexed, matching nativeGetImageData).
fn cat_icon_id(cat: Category) -> i32 {
    match cat {
        Category::Combat   => 1,
        Category::Player   => 2,
        Category::Movement => 3,
        Category::Render   => 4,
        Category::World    => 5,
        Category::Misc     => 6,
    }
}

pub fn paint_sidebar(
    s: &mut NvgSurface,
    px: i32, py: i32, ph: i32,
    sel_cat: usize,
    scroll: i32,
    mx: i32, my: i32,
) {
    // Sidebar background
    let (r,g,b,a) = theme::SIDEBAR_BG;
    s.push_rounded_rect(px, py, px+SIDEBAR_W, py+ph,
        CR, 0.0, CR, 0.0,
        r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);

    // Logo (fixed, not scrolled)
    let (r,g,b,_) = theme::ACCENT;
    s.push_text_abs(px as f32+14.0, py as f32+12.0, 120.0, 20.0, 15,
        r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0, "PINDOUR");
    let (r,g,b,_) = theme::TXT_MUT;
    s.push_text_abs(px as f32+14.0, py as f32+32.0, 60.0, 14.0, 10,
        r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0, "v0.1");

    // Divider below logo
    let (r,g,b,a) = theme::DIVIDER;
    s.push_rounded_rect(px+10, py+LOGO_H, px+SIDEBAR_W-10, py+LOGO_H+1,
        0.0, 0.0, 0.0, 0.0,
        r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);

    // Scissor category list area
    let list_top = py + LOGO_H + 1;
    let list_h   = ph - LOGO_H - 1;
    s.cmds.push(RenderCmd::scissor_start(
        px as f32, list_top as f32, SIDEBAR_W as f32, list_h as f32));

    // Category items (scroll offset applied)
    for (ci, cat) in Category::ALL.iter().enumerate() {
        let iy = py + LOGO_H + 4 + ci as i32 * CAT_H - scroll;
        let selected = ci == sel_cat;
        // Hover only counts if within the visible list area
        let hovered  = mx >= px && mx < px+SIDEBAR_W && my >= iy && my < iy+CAT_H
                       && my >= list_top && my < list_top+list_h;

        if selected {
            let (r,g,b,a) = theme::ACCENT_A;
            s.push_rounded_rect(px+4, iy+2, px+SIDEBAR_W-4, iy+CAT_H-2,
                CR_SM, CR_SM, CR_SM, CR_SM,
                r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
            // Accent indicator bar
            let (r,g,b,a) = theme::ACCENT;
            s.push_rounded_rect(px+4, iy+6, px+7, iy+CAT_H-6,
                2.0, 2.0, 2.0, 2.0,
                r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
        } else if hovered {
            let (r,g,b,a) = theme::HOVER_TINT;
            s.push_rounded_rect(px+4, iy+2, px+SIDEBAR_W-4, iy+CAT_H-2,
                CR_SM, CR_SM, CR_SM, CR_SM,
                r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);
        }

        // Icon
        let icon_sz = 16i32;
        let icon_x  = px + 12;
        let icon_y  = iy + (CAT_H - icon_sz) / 2;
        let (ir, ig, ib, _) = if selected { theme::ACCENT } else { theme::TXT_DIM };
        let ia = if selected { 1.0f32 } else if hovered { 0.85 } else { 0.6 };
        s.push_image(icon_x, icon_y, icon_sz, icon_sz,
            cat_icon_id(*cat), ir as f32/255.0, ig as f32/255.0, ib as f32/255.0, ia);

        // Label
        let (tr, tg, tb) = if selected {
            (theme::ACCENT.0, theme::ACCENT.1, theme::ACCENT.2)
        } else if hovered {
            (theme::TXT.0, theme::TXT.1, theme::TXT.2)
        } else {
            (theme::TXT_DIM.0, theme::TXT_DIM.1, theme::TXT_DIM.2)
        };
        s.push_text_abs((px + 16 + icon_sz + 4) as f32, iy as f32,
            (SIDEBAR_W - 20 - icon_sz - 4) as f32, CAT_H as f32,
            12, tr as f32/255.0, tg as f32/255.0, tb as f32/255.0, 1.0, cat.name());
    }

    s.cmds.push(RenderCmd::scissor_end());

    // Scrollbar
    let total_cat_h = CAT_H * Category::ALL.len() as i32;
    if total_cat_h > list_h {
        let sb_w    = 3;
        let sb_x    = px + SIDEBAR_W - sb_w - 2;
        let ratio   = list_h as f32 / total_cat_h as f32;
        let thumb_h = ((list_h as f32 * ratio) as i32).max(16);
        let max_scroll = (total_cat_h - list_h).max(1);
        let thumb_y = list_top + (scroll as f32 / max_scroll as f32 * (list_h - thumb_h) as f32) as i32;
        let (r,g,b,_) = theme::ACCENT;
        s.push_rounded_rect(sb_x, thumb_y, sb_x+sb_w, thumb_y+thumb_h,
            2.0, 2.0, 2.0, 2.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, 0.5);
    }
}
