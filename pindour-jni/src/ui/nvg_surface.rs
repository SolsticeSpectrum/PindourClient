/// Mirrors club.pindour.ui.RenderCmd on the Rust side.
#[derive(Clone)]
pub struct RenderCmd {
    pub x: f32, pub y: f32, pub w: f32, pub h: f32,
    pub r: f32, pub g: f32, pub b: f32, pub a: f32,
    /// corner radii: top-left, top-right, bottom-left, bottom-right
    pub rtl: f32, pub rtr: f32, pub rbl: f32, pub rbr: f32,
    pub border_w: f32,
    pub typ: u8,
    pub text: String,
    pub font_id: u16,
    pub font_sz: u16,
    pub line_h: u16,
    pub img_id: i32,
}

impl RenderCmd {
    pub fn filled(x: f32, y: f32, w: f32, h: f32,
                  rtl: f32, rtr: f32, rbl: f32, rbr: f32,
                  r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { x, y, w, h, r, g, b, a, rtl, rtr, rbl, rbr,
               border_w: 0.0, typ: 1, text: String::new(),
               font_id: 0, font_sz: 0, line_h: 0, img_id: 0 }
    }

    pub fn image(x: f32, y: f32, w: f32, h: f32, img_id: i32,
                 r: f32, g: f32, b: f32, a: f32) -> Self {
        Self { x, y, w, h, r, g, b, a,
               rtl: 0.0, rtr: 0.0, rbl: 0.0, rbr: 0.0,
               border_w: 0.0, typ: 3, text: String::new(),
               font_id: 0, font_sz: 0, line_h: 0, img_id }
    }

    pub fn text_cmd(x: f32, y: f32, w: f32, h: f32, sz: u16,
                    r: f32, g: f32, b: f32, a: f32, s: &str) -> Self {
        Self { x, y, w, h, r, g, b, a, rtl: 0.0, rtr: 0.0, rbl: 0.0, rbr: 0.0,
               border_w: 0.0, typ: 6, text: s.to_string(),
               font_id: 0, font_sz: sz, line_h: sz, img_id: 0 }
    }

    pub fn scissor_start(x: f32, y: f32, w: f32, h: f32) -> Self {
        Self { x, y, w, h, r: 0.0, g: 0.0, b: 0.0, a: 0.0,
               rtl: 0.0, rtr: 0.0, rbl: 0.0, rbr: 0.0,
               border_w: 0.0, typ: 4, text: String::new(),
               font_id: 0, font_sz: 0, line_h: 0, img_id: 0 }
    }

    pub fn scissor_end() -> Self {
        let mut c = Self::scissor_start(0.0, 0.0, 0.0, 0.0);
        c.typ = 5;
        c
    }
}

/// Plain NanoVG surface — collects RenderCmds for Java to draw.
pub struct NvgSurface {
    pub cmds:     Vec<RenderCmd>,
    pub screen_w: f32,
    pub screen_h: f32,
}

impl NvgSurface {
    pub fn new(screen_w: f32, screen_h: f32) -> Self {
        Self { cmds: Vec::new(), screen_w, screen_h }
    }

    pub fn begin_frame(&mut self) {
        self.cmds.clear();
    }

    /// Filled rounded rect. w/h must be positive.
    pub fn push_rounded_rect(&mut self,
                              x0: i32, y0: i32, x1: i32, y1: i32,
                              tl: f32, tr: f32, bl: f32, br: f32,
                              r: f32, g: f32, b: f32, a: f32) {
        let w = (x1 - x0) as f32;
        let h = (y1 - y0) as f32;
        if w <= 0.0 || h <= 0.0 { return; }
        self.cmds.push(RenderCmd::filled(
            x0 as f32, y0 as f32, w, h,
            tl, tr, bl, br, r, g, b, a));
    }

    /// Text drawn inside a bounding box, vertically centered by NanoVG.
    pub fn push_text_abs(&mut self, x: f32, y: f32, w: f32, h: f32,
                         sz: u16, r: f32, g: f32, b: f32, a: f32, text: &str) {
        if text.is_empty() { return; }
        self.cmds.push(RenderCmd::text_cmd(x, y, w, h, sz, r, g, b, a, text));
    }

    /// SVG/image drawn tinted with (r,g,b) via `currentColor` substitution in Java.
    pub fn push_image(&mut self, x: i32, y: i32, w: i32, h: i32,
                      img_id: i32, r: f32, g: f32, b: f32, a: f32) {
        self.cmds.push(RenderCmd::image(
            x as f32, y as f32, w as f32, h as f32,
            img_id, r, g, b, a));
    }
}
