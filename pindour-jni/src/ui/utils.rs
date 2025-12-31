use clay_layout::{math::Dimensions, text::TextConfig};

pub struct TextMeasurer {
    avg_w: f32,
}

impl TextMeasurer {
    pub fn new(_font_bytes: &[u8]) -> Self {
        Self { avg_w: 0.52 }
    }

    pub fn measure(&self, text: &str, cfg: &TextConfig) -> Dimensions {
        let font_sz = if cfg.font_size == 0 { 16.0 } else { cfg.font_size as f32 };
        let line_h  = if cfg.line_height == 0 {
            (font_sz * 1.2).ceil()
        } else {
            cfg.line_height as f32
        };

        let len = text.len();
        if len == 0 {
            return Dimensions::new(0.0, 0.0);
        }

        let base_w   = font_sz * self.avg_w;
        let letter  = cfg.letter_spacing as f32;

        let mut max_w  = 0.0f32;
        let mut line_w = 0.0f32;
        let mut lines  = 1usize;
        let mut line_chars = 0usize;

        for &byte in text.as_bytes() {
            if byte == b'\n' {
                if line_chars > 0 && letter > 0.0 {
                    line_w -= letter;
                }
                max_w = max_w.max(line_w);
                line_w = 0.0;
                lines += 1;
                line_chars = 0;
                continue;
            }

            if byte < 0x20 || (byte >= 0x80 && byte < 0xC0) {
                continue;
            }

            let w = if byte == b' ' {
                base_w * 0.5
            } else if byte >= b'a' && byte <= b'z' {
                match byte {
                    b'i' | b'l' | b'j' | b't' | b'f' => base_w * 0.55,
                    b'm' | b'w' => base_w * 1.5,
                    _ => base_w,
                }
            } else if byte >= b'A' && byte <= b'Z' {
                match byte {
                    b'I' => base_w * 0.55,
                    b'M' | b'W' => base_w * 1.5,
                    _ => base_w * 1.15,
                }
            } else if byte >= b'0' && byte <= b'9' {
                base_w
            } else if byte >= 0xC0 {
                base_w
            } else {
                base_w * 0.7
            };

            line_w += w + letter;
            line_chars += 1;
        }

        if line_chars > 0 && letter > 0.0 {
            line_w -= letter;
        }
        max_w = max_w.max(line_w);

        Dimensions::new(max_w.ceil(), (line_h * lines as f32).ceil())
    }
}
