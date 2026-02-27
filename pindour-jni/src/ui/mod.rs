mod ui;
mod components;
pub mod layout;
pub mod sizing;
pub mod theme;
pub mod utils;

use clay_layout::{bindings::Clay_ElementId, math::Vector2, ClayLayoutScope};
use sizing::Scales;
use utils::TextMeasurer;

use crate::modules::{Category, Module};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeMode {
    None,
    Left, Right,
    Top, Bottom,
    TopLeft, TopRight,
    BottomLeft, BottomRight,
}

#[derive(Clone, Debug)]
pub struct UiState {
    pub sel_cat:    Category,
    pub sel_mod:    Option<usize>,
    pub mouse_down: bool,
    pub mouse_prev: bool,
    pub mouse:      Vector2,
    pub scroll:     ScrollState,
    pub scales:     Scales,

    pub win_init:       bool,
    pub win_pos:        Vector2,
    pub win_size:       Vector2,
    pub win_drag:       bool,
    pub win_drag_pos:   Vector2,
    pub win_pos0:       Vector2,
    pub win_rsz:        ResizeMode,
    pub win_rsz_pos0:   Vector2,
    pub win_rsz_size0:  Vector2,
    pub win_rsz_mouse0: Vector2,

    pub title_id:  Option<Clay_ElementId>,
    pub rsz_l_id:  Option<Clay_ElementId>,
    pub rsz_r_id:  Option<Clay_ElementId>,
    pub rsz_t_id:  Option<Clay_ElementId>,
    pub rsz_b_id:  Option<Clay_ElementId>,
    pub rsz_tl_id: Option<Clay_ElementId>,
    pub rsz_tr_id: Option<Clay_ElementId>,
    pub rsz_bl_id: Option<Clay_ElementId>,
    pub rsz_br_id: Option<Clay_ElementId>,

    pub drag_slider: Option<usize>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            sel_cat:        Category::Movement,
            sel_mod:        None,
            mouse_down:     false,
            mouse_prev:     false,
            mouse:          Vector2::new(0.0, 0.0),
            scroll:         ScrollState::default(),
            scales:         Scales::new(1.0, 1.0, 1.0, 1.0),
            win_init:       false,
            win_pos:        Vector2::new(0.0, 0.0),
            win_size:       Vector2::new(0.0, 0.0),
            win_drag:       false,
            win_drag_pos:   Vector2::new(0.0, 0.0),
            win_pos0:       Vector2::new(0.0, 0.0),
            win_rsz:        ResizeMode::None,
            win_rsz_pos0:   Vector2::new(0.0, 0.0),
            win_rsz_size0:  Vector2::new(0.0, 0.0),
            win_rsz_mouse0: Vector2::new(0.0, 0.0),
            title_id:       None,
            rsz_l_id:       None,
            rsz_r_id:       None,
            rsz_t_id:       None,
            rsz_b_id:       None,
            rsz_tl_id:      None,
            rsz_tr_id:      None,
            rsz_bl_id:      None,
            rsz_br_id:      None,
            drag_slider:    None,
        }
    }
}

impl UiState {
    pub fn mouse_clicked(&self) -> bool {
        !self.mouse_prev && self.mouse_down
    }

    pub fn update_input(&mut self, mouse_x: f32, mouse_y: f32, mouse_down: bool) {
        self.mouse_prev = self.mouse_down;
        self.mouse_down = mouse_down;
        self.mouse      = Vector2::new(mouse_x, mouse_y);
    }

    pub fn init_window(&mut self, screen_w: f32, screen_h: f32, min_w: f32, min_h: f32) {
        if self.win_init { return; }

        let scale  = (screen_w / 640.0).min(screen_h / 480.0).min(1.0);
        let margin = (24.0 * scale).max(8.0);

        let w = (screen_w - margin * 2.0).clamp(min_w, screen_w);
        let h = (screen_h - margin * 2.0).clamp(min_h, screen_h);

        self.win_size = Vector2::new(w, h);
        self.win_pos  = Vector2::new((screen_w - w) * 0.5, (screen_h - h) * 0.5);
        self.win_init = true;
    }

    pub fn is_interacting(&self) -> bool {
        self.win_drag || self.win_rsz != ResizeMode::None
    }

    pub fn release_interaction(&mut self) {
        if !self.mouse_down {
            self.scroll.drag = false;
            self.win_drag    = false;
            self.win_rsz     = ResizeMode::None;
            self.drag_slider = None;
        }
    }

    fn start_resize(&mut self, mode: ResizeMode) {
        self.win_rsz        = mode;
        self.win_rsz_pos0   = self.win_pos;
        self.win_rsz_size0  = self.win_size;
        self.win_rsz_mouse0 = self.mouse;
    }

    pub fn detect_interaction<F>(&mut self, pointer_over: F) -> bool
    where
        F: Fn(Option<clay_layout::bindings::Clay_ElementId>) -> bool,
    {
        if !self.mouse_down || self.is_interacting() {
            return self.is_interacting();
        }

        if pointer_over(self.rsz_tl_id) {
            self.start_resize(ResizeMode::TopLeft);
        } else if pointer_over(self.rsz_tr_id) {
            self.start_resize(ResizeMode::TopRight);
        } else if pointer_over(self.rsz_bl_id) {
            self.start_resize(ResizeMode::BottomLeft);
        } else if pointer_over(self.rsz_br_id) {
            self.start_resize(ResizeMode::BottomRight);
        } else if pointer_over(self.rsz_l_id) {
            self.start_resize(ResizeMode::Left);
        } else if pointer_over(self.rsz_r_id) {
            self.start_resize(ResizeMode::Right);
        } else if pointer_over(self.rsz_t_id) {
            self.start_resize(ResizeMode::Top);
        } else if pointer_over(self.rsz_b_id) {
            self.start_resize(ResizeMode::Bottom);
        } else if pointer_over(self.title_id) {
            self.win_drag     = true;
            self.win_drag_pos = self.mouse;
            self.win_pos0     = self.win_pos;
        }

        self.is_interacting()
    }

    pub fn process_drag(&mut self) {
        if !self.win_drag { return; }

        let dx = self.mouse.x - self.win_drag_pos.x;
        let dy = self.mouse.y - self.win_drag_pos.y;

        self.win_pos = Vector2::new(self.win_pos0.x + dx, self.win_pos0.y + dy);
    }

    pub fn process_resize(&mut self, min_w: f32, min_h: f32, screen_w: f32, screen_h: f32) {
        if self.win_rsz == ResizeMode::None { return; }

        let delta = Vector2::new(
            self.mouse.x - self.win_rsz_mouse0.x,
            self.mouse.y - self.win_rsz_mouse0.y,
        );

        let mut pos  = self.win_rsz_pos0;
        let mut size = self.win_rsz_size0;

        if matches!(self.win_rsz, ResizeMode::Left | ResizeMode::TopLeft | ResizeMode::BottomLeft) {
            let new_w = (size.x - delta.x).max(min_w);
            let new_x = (pos.x + size.x - new_w).max(0.0);

            size.x = pos.x + size.x - new_x;
            pos.x  = new_x;
        }

        if matches!(self.win_rsz, ResizeMode::Right | ResizeMode::TopRight | ResizeMode::BottomRight) {
            let max_w = (screen_w - pos.x).max(min_w);
            size.x = (size.x + delta.x).clamp(min_w, max_w);
        }

        if matches!(self.win_rsz, ResizeMode::Top | ResizeMode::TopLeft | ResizeMode::TopRight) {
            let new_h = (size.y - delta.y).max(min_h);
            let new_y = (pos.y + size.y - new_h).max(0.0);

            size.y = pos.y + size.y - new_y;
            pos.y  = new_y;
        }

        if matches!(self.win_rsz, ResizeMode::Bottom | ResizeMode::BottomLeft | ResizeMode::BottomRight) {
            let max_h = (screen_h - pos.y).max(min_h);
            size.y = (size.y + delta.y).clamp(min_h, max_h);
        }

        self.win_pos  = pos;
        self.win_size = size;
    }

    pub fn clamp_to_screen(&mut self, min_w: f32, min_h: f32, screen_w: f32, screen_h: f32) {
        self.win_size.x = self.win_size.x.clamp(min_w.min(screen_w), screen_w);
        self.win_size.y = self.win_size.y.clamp(min_h.min(screen_h), screen_h);
        self.win_pos.x  = self.win_pos.x.clamp(0.0, (screen_w - self.win_size.x).max(0.0));
        self.win_pos.y  = self.win_pos.y.clamp(0.0, (screen_h - self.win_size.y).max(0.0));
    }

    pub fn update_scales(&mut self) {
        use sizing::{BASE_HEIGHT, BASE_WIDTH};

        let w = self.win_size.x;
        let h = self.win_size.y;

        let scale_w = (w / BASE_WIDTH).clamp(0.5, 1.0);
        let scale_h = (h / BASE_HEIGHT).clamp(0.5, 1.0);
        let uni     = (scale_w.min(scale_h) * 0.80).clamp(0.4, 1.0);

        self.scales = Scales::new(scale_w, scale_h, uni, uni);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImageAsset {
    pub id: i32,
}

pub struct TextMeasureState {
    pub measurer: TextMeasurer,
}

impl TextMeasureState {
    pub fn new() -> Self {
        Self {
            measurer: TextMeasurer::new(FONT_BYTES),
        }
    }
}

pub type Layout<'a> = ClayLayoutScope<'a, 'a, ImageAsset, ()>;

#[derive(Clone, Debug, Default)]
pub struct ScrollState {
    pub cont_id:    Option<Clay_ElementId>,
    pub handle_id:  Option<Clay_ElementId>,
    pub content_h:  f32,
    pub view_h:     f32,
    pub off_y:      f32,
    pub drag:       bool,
    pub drag_pos:   Vector2,
    pub scroll_pos: Vector2,
}

impl ScrollState {
}

pub fn build_ui<'a>(clay: &mut Layout<'a>, state: &'a mut UiState) {
    let empty: &mut [Box<dyn Module>] = &mut [];
    layout::main_layout(clay, state, empty);
}

pub fn build_ui_with_modules<'a>(
    clay: &mut Layout<'a>,
    state: &'a mut UiState,
    modules: &mut [Box<dyn Module>],
) {
    layout::main_layout(clay, state, modules);
}

pub const FONT_BYTES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/Roboto-Regular.ttf"
));
