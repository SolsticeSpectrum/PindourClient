use clay_layout::{text::TextConfig, Color};

use crate::ui::sizing::*;

pub fn text_cfg(s: Scales, size: u16, color: Color) -> clay_layout::text::TextElementConfig {
    let mut cfg = TextConfig::new();
    cfg.font_id(0)
        .font_size(s.u(ScaleType::Text, size))
        .line_height(s.u(ScaleType::Text, size.saturating_add(GAP_SM)))
        .color(color);
    cfg.end()
}
