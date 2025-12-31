use clay_layout::layout::Padding;

pub const BASE_WIDTH:  f32 = 640.0;
pub const BASE_HEIGHT: f32 = 480.0;

pub const MIN_WIDTH_RATIO:  f32 = 520.0;
pub const MIN_HEIGHT_RATIO: f32 = 360.0;
pub const MIN_WIDTH_ABS:    f32 = 300.0;
pub const MIN_HEIGHT_ABS:   f32 = 250.0;

pub const RADIUS_SM: f32 = 4.0;
pub const RADIUS_MD: f32 = 6.0;
pub const RADIUS_LG: f32 = 8.0;

pub const TITLE_BAR_H:        f32 = 32.0;
pub const MODULE_LIST_W:      f32 = 180.0;
pub const MODULE_ITEM_H:      f32 = 36.0;
pub const SETTING_ITEM_H:     f32 = 32.0;
pub const TOGGLE_W:           f32 = 40.0;
pub const TOGGLE_H:           f32 = 20.0;
pub const SLIDER_H:           f32 = 6.0;
pub const SLIDER_HANDLE:      f32 = 14.0;

pub const PAD_XS:  u16 = 2;
pub const PAD_SM:  u16 = 4;
pub const PAD_MD:  u16 = 8;
pub const PAD_LG:  u16 = 12;

pub const GAP_XS: u16 = 4;
pub const GAP_SM: u16 = 6;
pub const GAP_MD: u16 = 10;

pub const FONT_SM:    u16 = 12;
pub const FONT_MD:    u16 = 14;
pub const FONT_XL:    u16 = 18;

#[derive(Clone, Copy, Debug)]
pub struct Scales {
    pub x:      f32,
    pub y:      f32,
    pub text:   f32,
    pub square: f32,
}

impl Scales {
    pub fn new(x: f32, y: f32, text: f32, square: f32) -> Self {
        Self { x, y, text, square }
    }

    #[inline]
    pub fn f(&self, scale_type: ScaleType, value: f32) -> f32 {
        value * self.get(scale_type)
    }

    #[inline]
    pub fn u(&self, scale_type: ScaleType, value: u16) -> u16 {
        ((value as f32) * self.get(scale_type)).round().max(1.0) as u16
    }

    #[inline]
    fn get(&self, t: ScaleType) -> f32 {
        match t {
            ScaleType::X      => self.x,
            ScaleType::Y      => self.y,
            ScaleType::Text   => self.text,
            ScaleType::Square => self.square,
        }
    }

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
