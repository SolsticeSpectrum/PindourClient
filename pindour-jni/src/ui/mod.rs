mod components;
pub mod layout;
pub mod sizing;
pub mod utils;
pub mod theme;

use clay_layout::{ClayLayoutScope, bindings::Clay_ElementId, math::Vector2};
use sizing::Scales;
use utils::TextMeasurer;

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
    pub users:                      Vec<User>,
    pub selected_user:              usize,
    pub mouse_down:                 bool,
    pub mouse_down_prev:            bool,
    pub mouse_pos:                  Vector2,
    pub scroll:                     ScrollState,
    pub scales:                     Scales,
    pub window_initialized:         bool,
    pub window_pos:                 Vector2,
    pub window_size:                Vector2,
    pub window_dragging:            bool,
    pub window_drag_origin:         Vector2,
    pub window_pos_origin:          Vector2,
    pub window_resize_mode:         ResizeMode,
    pub window_resize_origin_pos:   Vector2,
    pub window_resize_origin_size:  Vector2,
    pub window_resize_origin_mouse: Vector2,
    pub window_title_id:            Option<Clay_ElementId>,
    pub window_resize_left_id:      Option<Clay_ElementId>,
    pub window_resize_right_id:     Option<Clay_ElementId>,
    pub window_resize_top_id:       Option<Clay_ElementId>,
    pub window_resize_bottom_id:    Option<Clay_ElementId>,
    pub window_resize_tl_id:        Option<Clay_ElementId>,
    pub window_resize_tr_id:        Option<Clay_ElementId>,
    pub window_resize_bl_id:        Option<Clay_ElementId>,
    pub window_resize_br_id:        Option<Clay_ElementId>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            users:                      default_users(),
            selected_user:              0,
            mouse_down:                 false,
            mouse_down_prev:            false,
            mouse_pos:                  Vector2::new(0.0, 0.0),
            scroll:                     ScrollState::default(),
            scales:                     Scales::new(1.0, 1.0, 1.0, 1.0),
            window_initialized:         false,
            window_pos:                 Vector2::new(0.0, 0.0),
            window_size:                Vector2::new(0.0, 0.0),
            window_dragging:            false,
            window_drag_origin:         Vector2::new(0.0, 0.0),
            window_pos_origin:          Vector2::new(0.0, 0.0),
            window_resize_mode:         ResizeMode::None,
            window_resize_origin_pos:   Vector2::new(0.0, 0.0),
            window_resize_origin_size:  Vector2::new(0.0, 0.0),
            window_resize_origin_mouse: Vector2::new(0.0, 0.0),
            window_title_id:            None,
            window_resize_left_id:      None,
            window_resize_right_id:     None,
            window_resize_top_id:       None,
            window_resize_bottom_id:    None,
            window_resize_tl_id:        None,
            window_resize_tr_id:        None,
            window_resize_bl_id:        None,
            window_resize_br_id:        None,
        }
    }
}

impl UiState {
    pub fn mouse_clicked(&self) -> bool {
        !self.mouse_down_prev && self.mouse_down
    }

    pub fn update_input(&mut self, mouse_x: f32, mouse_y: f32, mouse_down: bool) {
        self.mouse_down_prev = self.mouse_down;
        self.mouse_down      = mouse_down;
        self.mouse_pos       = Vector2::new(mouse_x, mouse_y);
    }

    pub fn init_window(&mut self, screen_w: f32, screen_h: f32, min_w: f32, min_h: f32) {
        if self.window_initialized {
            return;
        }

        let scale  = (screen_w / 640.0).min(screen_h / 480.0).min(1.0);
        let margin = (24.0 * scale).max(8.0);

        let w = (screen_w - margin * 2.0).clamp(min_w, screen_w);
        let h = (screen_h - margin * 2.0).clamp(min_h, screen_h);

        self.window_size = Vector2::new(w, h);
        self.window_pos = Vector2::new((screen_w - w) * 0.5, (screen_h - h) * 0.5);
        self.window_initialized = true;
    }

    pub fn is_interacting(&self) -> bool {
        self.window_dragging || self.window_resize_mode != ResizeMode::None
    }

    pub fn release_interaction(&mut self) {
        if !self.mouse_down {
            self.scroll.dragging    = false;
            self.window_dragging    = false;
            self.window_resize_mode = ResizeMode::None;
        }
    }

    fn start_resize(&mut self, mode: ResizeMode) {
        self.window_resize_mode        = mode;
        self.window_resize_origin_pos  = self.window_pos;
        self.window_resize_origin_size = self.window_size;
        self.window_resize_origin_mouse = self.mouse_pos;
    }

    pub fn detect_interaction<F>(&mut self, pointer_over: F) -> bool
    where
        F: Fn(Option<clay_layout::bindings::Clay_ElementId>) -> bool,
    {
        if !self.mouse_down || self.is_interacting() {
            return self.is_interacting();
        }

        if pointer_over(self.window_resize_tl_id) {
            self.start_resize(ResizeMode::TopLeft);
        } else if pointer_over(self.window_resize_tr_id) {
            self.start_resize(ResizeMode::TopRight);
        } else if pointer_over(self.window_resize_bl_id) {
            self.start_resize(ResizeMode::BottomLeft);
        } else if pointer_over(self.window_resize_br_id) {
            self.start_resize(ResizeMode::BottomRight);
        } else if pointer_over(self.window_resize_left_id) {
            self.start_resize(ResizeMode::Left);
        } else if pointer_over(self.window_resize_right_id) {
            self.start_resize(ResizeMode::Right);
        } else if pointer_over(self.window_resize_top_id) {
            self.start_resize(ResizeMode::Top);
        } else if pointer_over(self.window_resize_bottom_id) {
            self.start_resize(ResizeMode::Bottom);
        } else if pointer_over(self.window_title_id) {
            self.window_dragging  = true;
            self.window_drag_origin = self.mouse_pos;
            self.window_pos_origin  = self.window_pos;
        }

        self.is_interacting()
    }

    pub fn process_drag(&mut self) {
        if !self.window_dragging {
            return;
        }

        let dx = self.mouse_pos.x - self.window_drag_origin.x;
        let dy = self.mouse_pos.y - self.window_drag_origin.y;

        self.window_pos = Vector2::new(self.window_pos_origin.x + dx, self.window_pos_origin.y + dy);
    }

    pub fn process_resize(&mut self, min_w: f32, min_h: f32, screen_w: f32, screen_h: f32) {
        if self.window_resize_mode == ResizeMode::None {
            return;
        }

        let delta = Vector2::new(
            self.mouse_pos.x - self.window_resize_origin_mouse.x,
            self.mouse_pos.y - self.window_resize_origin_mouse.y,
        );

        let mut pos  = self.window_resize_origin_pos;
        let mut size = self.window_resize_origin_size;

        if matches!(self.window_resize_mode, ResizeMode::Left | ResizeMode::TopLeft | ResizeMode::BottomLeft) {
            let new_w = (size.x - delta.x).max(min_w);
            let new_x = (pos.x + size.x - new_w).max(0.0);

            size.x = pos.x + size.x - new_x;
            pos.x  = new_x;
        }

        if matches!(self.window_resize_mode, ResizeMode::Right | ResizeMode::TopRight | ResizeMode::BottomRight) {
            size.x = (size.x + delta.x).clamp(min_w, screen_w - pos.x);
        }

        if matches!(self.window_resize_mode, ResizeMode::Top | ResizeMode::TopLeft | ResizeMode::TopRight) {
            let new_h = (size.y - delta.y).max(min_h);
            let new_y = (pos.y + size.y - new_h).max(0.0);

            size.y = pos.y + size.y - new_y;
            pos.y  = new_y;
        }

        if matches!(self.window_resize_mode, ResizeMode::Bottom | ResizeMode::BottomLeft | ResizeMode::BottomRight) {
            size.y = (size.y + delta.y).clamp(min_h, screen_h - pos.y);
        }

        self.window_pos  = pos;
        self.window_size = size;
    }

    pub fn clamp_to_screen(&mut self, min_w: f32, min_h: f32, screen_w: f32, screen_h: f32) {
        self.window_size.x = self.window_size.x.clamp(min_w.min(screen_w), screen_w);
        self.window_size.y = self.window_size.y.clamp(min_h.min(screen_h), screen_h);
        self.window_pos.x  = self.window_pos.x.clamp(0.0, (screen_w - self.window_size.x).max(0.0));
        self.window_pos.y  = self.window_pos.y.clamp(0.0, (screen_h - self.window_size.y).max(0.0));
    }

    pub fn update_scales(&mut self) {
        use sizing::{BASE_WIDTH, BASE_HEIGHT};

        let w = self.window_size.x;
        let h = self.window_size.y;

        let scale_w = (w / BASE_WIDTH).clamp(0.5, 1.0);
        let scale_h = (h / BASE_HEIGHT).clamp(0.5, 1.0);
        let unified = (scale_w.min(scale_h) * 0.80).clamp(0.4, 1.0);

        self.scales = Scales::new(scale_w, scale_h, unified, unified);
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImageAsset {
    pub id: i32,
}

pub const AVATARS: [ImageAsset; 8] = [
    ImageAsset { id: 1 },
    ImageAsset { id: 2 },
    ImageAsset { id: 3 },
    ImageAsset { id: 4 },
    ImageAsset { id: 5 },
    ImageAsset { id: 6 },
    ImageAsset { id: 7 },
    ImageAsset { id: 8 },
];

#[derive(Clone, Debug)]
pub struct UserStats {
    pub sessions_text: String,
    pub commits_text:  String,
    pub streak_text:   String,
}

#[derive(Clone, Debug)]
pub struct User {
    pub name:         &'static str,
    pub role:         &'static str,
    pub status:       &'static str,
    pub location:     &'static str,
    pub bio:          &'static str,
    pub avatar_index: usize,
    pub stats:        UserStats,
}

pub struct TextMeasureState {
    pub measurer: TextMeasurer,
}

impl TextMeasureState {
    pub fn new() -> Self {
        Self {
            measurer: TextMeasurer::new(),
        }
    }
}

pub type Layout<'a> = ClayLayoutScope<'a, 'a, ImageAsset, ()>;

#[derive(Clone, Debug, Default)]
pub struct ScrollState {
    pub container_id:   Option<Clay_ElementId>,
    pub handle_id:      Option<Clay_ElementId>,
    pub content_height: f32,
    pub view_height:    f32,
    pub offset_y:       f32,
    pub dragging:       bool,
    pub drag_origin:    Vector2,
    pub scroll_origin:  Vector2,
}

impl ScrollState {
    pub fn is_active(&self) -> bool {
        self.container_id.is_some() && self.content_height > self.view_height
    }
}

pub fn build_ui<'a>(clay: &mut Layout<'a>, state: &'a mut UiState) {
    layout::main_layout(clay, state);
}

pub const FONT_BYTES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/Roboto-Regular.ttf"
));

pub const AVATAR_BYTES: [&[u8]; 8] = [
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_01.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_02.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_03.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_04.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_05.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_06.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_07.png"
    )),
    include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/assets/avatars/avatar_08.png"
    )),
];

pub fn avatar_count() -> usize {
    AVATAR_BYTES.len()
}

pub fn avatar_bytes(image_id: i32) -> Option<&'static [u8]> {
    if image_id <= 0 {
        return None;
    }

    let idx = (image_id - 1) as usize;
    AVATAR_BYTES.get(idx).copied()
}

fn default_users() -> Vec<User> {
    let data = [
        ("Ari Vega",   "UI Lead",    "Online",     "Portland, OR", "Designs bold interfaces and keeps the UI sharp.",    (38, 214, 9 )),
        ("Jun Park",   "Graphics",   "In Studio" , "Seoul",        "Optimizes pipelines and keeps frames buttery.",      (24, 167, 5 )),
        ("Mira Salas", "Systems",    "Heads Down", "Valencia",     "Builds the data layer and hunts edge cases.",        (19, 143, 11)),
        ("Oren Hal",   "Tools",      "Available",  "Tel Aviv",     "Ships internal tooling and automation polish.",      (27, 96,  7 )),
        ("Sana Ito",   "Gameplay",   "In Review",  "Osaka",        "Balances combat systems and playtests daily.",       (32, 181, 12)),
        ("Theo Marin", "Networking", "Focus",      "Athens",       "Keeps packets clean and latency low.",               (21, 155, 4 )),
        ("Vale Quinn", "QA",         "Monitoring", "Dublin",       "Breaks things before players ever can.",             (41, 202, 16)),
        ("Zed Nuri",   "Audio",      "Mixing",     "Casablanca",   "Crafts soundscapes and cinematic stings.",           (16, 88,  6 )),
    ];

    data.iter()
        .enumerate()
        .map(|(idx, entry)| {
            let sessions = entry.5.0;
            let commits  = entry.5.1;
            let streak   = entry.5.2;

            User {
                name:         entry.0,
                role:         entry.1,
                status:       entry.2,
                location:     entry.3,
                bio:          entry.4,
                avatar_index: idx,
                stats: UserStats {
                    sessions_text: sessions.to_string(),
                    commits_text:  commits.to_string(),
                    streak_text:   streak.to_string(),
                },
            }
        })
        .collect()
}
