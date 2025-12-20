use clay_layout::{Declaration, grow};

use super::{components::window_frame, Layout, UiState};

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
