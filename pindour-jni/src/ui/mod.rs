pub mod nvg_surface;
pub mod theme;
pub mod clickgui;
pub mod components;
pub mod ui;

pub use nvg_surface::{NvgSurface, RenderCmd};
pub use clickgui::ClickGui;

pub const FONT_BYTES: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/assets/Roboto-Regular.ttf"
));
