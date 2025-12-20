use clay_layout::math::Dimensions;
use clay_layout::text::TextConfig;
use fontdue::{Font, FontSettings};

pub struct TextMeasurer {
    font: Font,
}

impl TextMeasurer {
    pub fn new() -> Self {
        let bytes = include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/Roboto-Regular.ttf"));
        let font = Font::from_bytes(bytes.as_slice(), FontSettings::default())
            .expect("Failed to load Roboto-Regular.ttf");
        Self { font }
    }

    pub fn measure(&mut self, text: &str, config: &TextConfig) -> Dimensions {
        let font_size = if config.font_size == 0 { 16 } else { config.font_size } as f32;
        let letter_spacing = config.letter_spacing as f32;
        let line_height = if config.line_height == 0 {
            font_size
        } else {
            config.line_height as f32
        };

        let mut max_width = 0.0f32;
        let mut line_width = 0.0f32;
        let mut lines = 1usize;

        for ch in text.chars() {
            if ch == '\n' {
                if line_width > max_width {
                    max_width = line_width;
                }
                line_width = 0.0;
                lines += 1;
                continue;
            }

            let metrics = self.font.metrics(ch, font_size);
            line_width += metrics.advance_width;
            if letter_spacing > 0.0 {
                line_width += letter_spacing;
            }
        }

        if line_width > 0.0 && letter_spacing > 0.0 {
            line_width -= letter_spacing;
        }
        if line_width > max_width {
            max_width = line_width;
        }

        Dimensions::new(max_width, line_height * lines as f32)
    }
}
