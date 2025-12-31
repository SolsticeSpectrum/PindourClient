use clay_layout::{Declaration, grow};

use crate::modules::Module;
use super::{components::window_frame_with_modules, Layout, UiState};

pub fn main_layout<'a>(clay: &mut Layout<'a>, state: &mut UiState, modules: &mut [Box<dyn Module>]) {
    let mut root = Declaration::new();
    root.id(clay.id("Root"))
        .layout()
        .width(grow!())
        .height(grow!())
        .end();

    clay.with(&root, |clay| {
        window_frame_with_modules(clay, state, modules);
    });
}
