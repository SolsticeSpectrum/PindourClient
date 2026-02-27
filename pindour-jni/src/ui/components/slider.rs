use crate::ui::nvg_surface::NvgSurface;
use crate::ui::theme;

pub fn paint_slider(s: &mut NvgSurface, x: i32, y: i32, w: i32, t: f32) {
    let (r, g, b, _) = theme::TOGGLE_OFF;
    s.push_rounded_rect(x, y, x+w, y+4, 2.0, 2.0, 2.0, 2.0,
        r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0);

    let fw = (w as f32 * t) as i32;
    if fw > 0 {
        let (r, g, b, _) = theme::ACCENT;
        s.push_rounded_rect(x, y, x+fw, y+4, 2.0, 2.0, 2.0, 2.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0);
    }

    let tr = 5i32;
    let tx = x + fw - tr;
    let ty = y + 2 - tr;
    let (r, g, b, _) = theme::ACCENT;
    s.push_rounded_rect(tx, ty, tx+tr*2, ty+tr*2,
        tr as f32, tr as f32, tr as f32, tr as f32,
        r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0);
}
