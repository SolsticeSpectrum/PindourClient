use clay_layout::{Declaration, grow};

use super::{Layout, UiState};
use super::components::window_frame;

/// Main page layout - the entry point for UI rendering
pub fn main_page<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let scale_x = state.layout_scale_x;
    let scale_y = state.layout_scale_y;
    let scale_text = state.layout_scale_text;
    let scale_square = state.layout_scale_square;
    let window_size = state.window_size;

    let mut root = Declaration::new();
    root.id(clay.id("Root"))
        .layout()
        .width(grow!())
        .height(grow!())
        .end();

    clay.with(&root, |clay| {
        window_frame(clay, state, scale_x, scale_y, scale_text, scale_square, window_size);
    });
}
