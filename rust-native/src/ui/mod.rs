mod components;
pub mod pages;
pub mod text;
pub mod theme;

use clay_layout::{ClayLayoutScope, bindings::Clay_ElementId, math::{BoundingBox, Vector2}};
use text::TextMeasurer;

#[derive(Clone, Copy, Debug)]
pub enum Page {
    Main,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResizeMode {
    None,
    Left,
    Right,
    Top,
    Bottom,
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
}

#[derive(Clone, Debug)]
pub struct UiState {
    pub page: Page,
    pub users: Vec<User>,
    pub selected_user: usize,
    pub mouse_down: bool,
    pub mouse_down_prev: bool,
    pub mouse_pos: Vector2,
    pub scrollbar_dragging: bool,
    pub scrollbar_click_origin: Vector2,
    pub scrollbar_pos_origin: Vector2,
    pub scroll_container_id: Option<Clay_ElementId>,
    pub scroll_handle_id: Option<Clay_ElementId>,
    pub scroll_metrics: ScrollMetrics,
    pub layout_scale_x: f32,
    pub layout_scale_y: f32,
    pub layout_scale_text: f32,
    pub layout_scale_square: f32,
    pub window_initialized: bool,
    pub window_pos: Vector2,
    pub window_size: Vector2,
    pub window_dragging: bool,
    pub window_drag_origin: Vector2,
    pub window_pos_origin: Vector2,
    pub window_resize_mode: ResizeMode,
    pub window_resize_origin_pos: Vector2,
    pub window_resize_origin_size: Vector2,
    pub window_resize_origin_mouse: Vector2,
    pub window_title_id: Option<Clay_ElementId>,
    pub window_resize_left_id: Option<Clay_ElementId>,
    pub window_resize_right_id: Option<Clay_ElementId>,
    pub window_resize_top_id: Option<Clay_ElementId>,
    pub window_resize_bottom_id: Option<Clay_ElementId>,
    pub window_resize_tl_id: Option<Clay_ElementId>,
    pub window_resize_tr_id: Option<Clay_ElementId>,
    pub window_resize_bl_id: Option<Clay_ElementId>,
    pub window_resize_br_id: Option<Clay_ElementId>,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            page: Page::Main,
            users: default_users(),
            selected_user: 0,
            mouse_down: false,
            mouse_down_prev: false,
            mouse_pos: Vector2::new(0.0, 0.0),
            scrollbar_dragging: false,
            scrollbar_click_origin: Vector2::new(0.0, 0.0),
            scrollbar_pos_origin: Vector2::new(0.0, 0.0),
            scroll_container_id: None,
            scroll_handle_id: None,
            scroll_metrics: ScrollMetrics::default(),
            layout_scale_x: 1.0,
            layout_scale_y: 1.0,
            layout_scale_text: 1.0,
            layout_scale_square: 1.0,
            window_initialized: false,
            window_pos: Vector2::new(0.0, 0.0),
            window_size: Vector2::new(0.0, 0.0),
            window_dragging: false,
            window_drag_origin: Vector2::new(0.0, 0.0),
            window_pos_origin: Vector2::new(0.0, 0.0),
            window_resize_mode: ResizeMode::None,
            window_resize_origin_pos: Vector2::new(0.0, 0.0),
            window_resize_origin_size: Vector2::new(0.0, 0.0),
            window_resize_origin_mouse: Vector2::new(0.0, 0.0),
            window_title_id: None,
            window_resize_left_id: None,
            window_resize_right_id: None,
            window_resize_top_id: None,
            window_resize_bottom_id: None,
            window_resize_tl_id: None,
            window_resize_tr_id: None,
            window_resize_bl_id: None,
            window_resize_br_id: None,
        }
    }
}

impl UiState {
    pub fn mouse_clicked(&self) -> bool {
        !self.mouse_down_prev && self.mouse_down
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
    pub commits_text: String,
    pub streak_text: String,
}

#[derive(Clone, Debug)]
pub struct User {
    pub name: &'static str,
    pub role: &'static str,
    pub status: &'static str,
    pub location: &'static str,
    pub bio: &'static str,
    pub avatar_index: usize,
    pub stats: UserStats,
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
pub struct ScrollMetrics {
    pub container: BoundingBox,
    pub content_height: f32,
    pub offset_y: f32,
    pub view_height: f32,
    pub active: bool,
}

pub fn build_ui<'a>(clay: &mut Layout<'a>, state: &'a mut UiState) {
    match state.page {
        Page::Main => pages::main_page(clay, state),
    }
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
        ("Ari Vega", "UI Lead", "Online", "Portland, OR", "Designs bold interfaces and keeps the UI sharp.", (38, 214, 9)),
        ("Jun Park", "Graphics", "In Studio", "Seoul", "Optimizes pipelines and keeps frames buttery.", (24, 167, 5)),
        ("Mira Salas", "Systems", "Heads Down", "Valencia", "Builds the data layer and hunts edge cases.", (19, 143, 11)),
        ("Oren Hal", "Tools", "Available", "Tel Aviv", "Ships internal tooling and automation polish.", (27, 96, 7)),
        ("Sana Ito", "Gameplay", "In Review", "Osaka", "Balances combat systems and playtests daily.", (32, 181, 12)),
        ("Theo Marin", "Networking", "Focus", "Athens", "Keeps packets clean and latency low.", (21, 155, 4)),
        ("Vale Quinn", "QA", "Monitoring", "Dublin", "Breaks things before players ever can.", (41, 202, 16)),
        ("Zed Nuri", "Audio", "Mixing", "Casablanca", "Crafts soundscapes and cinematic stings.", (16, 88, 6)),
    ];

    data.iter()
        .enumerate()
        .map(|(idx, entry)| {
            let sessions = entry.5.0;
            let commits = entry.5.1;
            let streak = entry.5.2;

            User {
                name: entry.0,
                role: entry.1,
                status: entry.2,
                location: entry.3,
                bio: entry.4,
                avatar_index: idx,
                stats: UserStats {
                    sessions_text: sessions.to_string(),
                    commits_text: commits.to_string(),
                    streak_text: streak.to_string(),
                },
            }
        })
        .collect()
}
