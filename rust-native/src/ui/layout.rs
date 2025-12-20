use clay_layout::{Declaration, grow};

use super::{Layout, UiState};
use super::components::window_frame;

/// Main layout - entry point for UI rendering
pub fn main_layout<'a>(clay: &mut Layout<'a>, state: &mut UiState) {
    let mut root = Declaration::new();
    root.id(clay.id("Root"))
        .layout()
        .width(grow!())
        .height(grow!())
        .end();

    clay.with(&root, |clay| {
        window_frame(clay, state);
    });
}
