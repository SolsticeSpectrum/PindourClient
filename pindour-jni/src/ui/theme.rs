// ─── Colors ───────────────────────────────────────────────────────────────────
pub const BG:         (u8,u8,u8,u8) = (18,  20,  26,  245);
pub const SIDEBAR_BG: (u8,u8,u8,u8) = (22,  24,  30,  255);
pub const HEADER_BG:  (u8,u8,u8,u8) = (26,  28,  34,  255);
pub const DIVIDER:    (u8,u8,u8,u8) = (37,  39,  48,  255);
pub const ACCENT:     (u8,u8,u8,u8) = (232, 145, 44,  255);
pub const ACCENT_A:   (u8,u8,u8,u8) = (232, 145, 44,  30);
pub const TXT:        (u8,u8,u8,u8) = (224, 224, 224, 255);
pub const TXT_DIM:    (u8,u8,u8,u8) = (136, 136, 136, 255);
pub const TXT_MUT:    (u8,u8,u8,u8) = (80,  80,  88,  255);
pub const TOGGLE_OFF: (u8,u8,u8,u8) = (45,  48,  58,  255);
pub const ROW_ALT:    (u8,u8,u8,u8) = (14,  16,  22,  120);
pub const HOVER_TINT: (u8,u8,u8,u8) = (255, 255, 255, 8);

// ─── Layout ───────────────────────────────────────────────────────────────────
pub const SIDEBAR_W: i32 = 140;
pub const LOGO_H:    i32 = 50;
pub const HEADER_H:  i32 = 36;
pub const CAT_H:     i32 = 34;
pub const MOD_H:     i32 = 30;
pub const SET_H:     i32 = 26;
pub const TGL_W:     i32 = 34;
pub const TGL_H:     i32 = 17;
pub const CR:        f32 = 8.0;
pub const CR_SM:     f32 = 4.0;
pub const INIT_W:    i32 = 600;
pub const INIT_H:    i32 = 420;
pub const MIN_W:     i32 = 300;
pub const MIN_H:     i32 = 220;
pub const RESIZE_HIT: i32 = 8;
pub const RESIZE_CORNER: i32 = 16;

/// Convert a u8 RGBA tuple to f32 components (0.0–1.0).
#[allow(dead_code)]
#[inline]
pub fn rgba(c: (u8,u8,u8,u8)) -> (f32,f32,f32,f32) {
    (c.0 as f32/255.0, c.1 as f32/255.0, c.2 as f32/255.0, c.3 as f32/255.0)
}
