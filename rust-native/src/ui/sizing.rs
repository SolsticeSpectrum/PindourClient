//! Sizing constants and scaling utilities for the UI.

use clay_layout::layout::Padding;

/// Reference dimensions for scaling (base design size)
pub const BASE_WIDTH: f32 = 640.0;
pub const BASE_HEIGHT: f32 = 480.0;

/// Minimum window dimensions
pub const MIN_WIDTH_RATIO: f32 = 520.0;
pub const MIN_HEIGHT_RATIO: f32 = 360.0;
pub const MIN_WIDTH_ABS: f32 = 240.0;
pub const MIN_HEIGHT_ABS: f32 = 200.0;

/// Corner radii
pub const RADIUS_SM: f32 = 8.0;
pub const RADIUS_MD: f32 = 12.0;
pub const RADIUS_LG: f32 = 14.0;
pub const RADIUS_XL: f32 = 16.0;

/// Common heights
pub const TITLE_BAR_H: f32 = 36.0;
pub const PILL_H: f32 = 24.0;
pub const LIST_ITEM_H: f32 = 48.0;
pub const PROFILE_CARD_H: f32 = 130.0;
pub const DETAIL_HEADER_H: f32 = 120.0;
pub const STAT_CARD_H: f32 = 92.0;

/// Common paddings/gaps
pub const PAD_SM: u16 = 4;
pub const PAD_MD: u16 = 8;
pub const PAD_LG: u16 = 12;
pub const PAD_XL: u16 = 16;
pub const PAD_XXL: u16 = 20;
pub const GAP_SM: u16 = 6;
pub const GAP_MD: u16 = 12;
pub const GAP_LG: u16 = 16;
pub const GAP_XL: u16 = 24;

/// Avatar sizes
pub const AVATAR_SM: f32 = 32.0;
pub const AVATAR_MD: f32 = 72.0;
pub const AVATAR_LG: f32 = 80.0;

/// Font sizes
pub const FONT_SM: u16 = 12;
pub const FONT_MD: u16 = 14;
pub const FONT_LG: u16 = 16;
pub const FONT_XL: u16 = 18;
pub const FONT_XXL: u16 = 20;
pub const FONT_TITLE: u16 = 22;

/// Collected scale factors for the current frame
#[derive(Clone, Copy, Debug)]
pub struct Scales {
    pub x: f32,
    pub y: f32,
    pub text: f32,
    pub square: f32,
}

impl Scales {
    pub fn new(x: f32, y: f32, text: f32, square: f32) -> Self {
        Self { x, y, text, square }
    }

    /// Scale a float value (general purpose)
    #[inline]
    pub fn f(&self, scale_type: ScaleType, value: f32) -> f32 {
        value * self.get(scale_type)
    }

    /// Scale a u16 value with min of 1
    #[inline]
    pub fn u(&self, scale_type: ScaleType, value: u16) -> u16 {
        ((value as f32) * self.get(scale_type)).round().max(1.0) as u16
    }

    #[inline]
    fn get(&self, t: ScaleType) -> f32 {
        match t {
            ScaleType::X => self.x,
            ScaleType::Y => self.y,
            ScaleType::Text => self.text,
            ScaleType::Square => self.square,
        }
    }

    /// Create uniform padding
    pub fn pad_all(&self, value: u16) -> Padding {
        Padding::new(
            self.u(ScaleType::X, value),
            self.u(ScaleType::X, value),
            self.u(ScaleType::Y, value),
            self.u(ScaleType::Y, value),
        )
    }

    /// Create padding with different values for each side
    pub fn pad(&self, left: u16, right: u16, top: u16, bottom: u16) -> Padding {
        Padding::new(
            self.u(ScaleType::X, left),
            self.u(ScaleType::X, right),
            self.u(ScaleType::Y, top),
            self.u(ScaleType::Y, bottom),
        )
    }
}

#[derive(Clone, Copy)]
pub enum ScaleType {
    X,
    Y,
    Text,
    Square,
}
