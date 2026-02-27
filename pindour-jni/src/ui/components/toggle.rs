use crate::ui::nvg_surface::NvgSurface;
use crate::ui::theme;

pub fn paint_toggle(s: &mut NvgSurface, x: i32, y: i32, w: i32, h: i32, on: bool) {
    let (r, g, b, _) = if on { theme::ACCENT } else { theme::TOGGLE_OFF };
    let (r, g, b) = (r as f32/255.0, g as f32/255.0, b as f32/255.0);
    let hr = h as f32 * 0.5;
    s.push_rounded_rect(x, y, x+w, y+h, hr, hr, hr, hr, r, g, b, 1.0);

    let ks = h - 4;
    let kx = if on { x + w - h/2 - ks/2 } else { x + h/2 - ks/2 };
    let ky = y + 2;
    let kr = ks as f32 * 0.5;
    s.push_rounded_rect(kx, ky, kx+ks, ky+ks, kr, kr, kr, kr, 1.0, 1.0, 1.0, 0.92);
}
