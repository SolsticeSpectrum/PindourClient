pub mod pages;
pub mod text;
pub mod theme;

use clay_layout::ClayLayoutScope;
use text::TextMeasurer;

#[derive(Clone, Copy, Debug)]
pub enum Page {
    Main,
}

#[derive(Clone, Debug)]
pub struct UiState {
    pub page: Page,
    pub images: Images,
}

impl Default for UiState {
    fn default() -> Self {
        Self {
            page: Page::Main,
            images: Images::new(),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct ImageAsset {
    pub id: i32,
}

#[derive(Clone, Debug)]
pub struct Images {
    pub profile: ImageAsset,
}

impl Images {
    pub fn new() -> Self {
        Self {
            profile: ImageAsset { id: 1 },
        }
    }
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

pub type Layout<'clay, 'render> = ClayLayoutScope<'clay, 'render, ImageAsset, ()>;

pub fn build_ui<'clay, 'render>(clay: &mut Layout<'clay, 'render>, state: &UiState) {
    match state.page {
        Page::Main => pages::main_page(clay, state),
    }
}
