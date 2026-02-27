use std::collections::HashSet;
use crate::modules::{Category, Module, Setting};
use crate::ui::nvg_surface::{NvgSurface, RenderCmd};
use crate::ui::theme::{self, *};
use crate::ui::components::{
    sidebar::paint_sidebar,
    module_row::paint_module_row,
    setting::{paint_setting, paint_dropdown},
};

// ─── Resize ───────────────────────────────────────────────────────────────────

#[derive(Clone, Copy, PartialEq)]
enum ResizeEdge { N, S, E, W, NE, NW, SE, SW }

fn hit_resize(mx: i32, my: i32, px: i32, py: i32, pw: i32, ph: i32) -> Option<ResizeEdge> {
    let in_x = mx >= px && mx < px+pw;
    let in_y = my >= py && my < py+ph;
    let on_l = mx >= px && mx < px + RESIZE_HIT;
    let on_r = mx >= px+pw - RESIZE_HIT && mx < px+pw;
    let on_t = my >= py && my < py + RESIZE_HIT;
    let on_b = my >= py+ph - RESIZE_HIT && my < py+ph;
    let cor   = RESIZE_CORNER;
    if mx >= px && mx < px+cor && my >= py && my < py+cor                         { return Some(ResizeEdge::NW); }
    if mx >= px+pw-cor && mx < px+pw && my >= py && my < py+cor                   { return Some(ResizeEdge::NE); }
    if mx >= px && mx < px+cor && my >= py+ph-cor && my < py+ph                   { return Some(ResizeEdge::SW); }
    if mx >= px+pw-cor && mx < px+pw && my >= py+ph-cor && my < py+ph             { return Some(ResizeEdge::SE); }
    if on_t && in_x { return Some(ResizeEdge::N); }
    if on_b && in_x { return Some(ResizeEdge::S); }
    if on_l && in_y { return Some(ResizeEdge::W); }
    if on_r && in_y { return Some(ResizeEdge::E); }
    None
}

fn edge_cursor(edge: ResizeEdge) -> i32 {
    match edge {
        ResizeEdge::N | ResizeEdge::S             => 2, // v-resize
        ResizeEdge::E | ResizeEdge::W             => 1, // h-resize
        ResizeEdge::NW | ResizeEdge::SE           => 3, // diagonal (NWSE)
        ResizeEdge::NE | ResizeEdge::SW           => 3, // diagonal (NESW)
    }
}

// ─── State ────────────────────────────────────────────────────────────────────

pub struct ClickGui {
    pub pos:  [i32; 2],
    pub size: [i32; 2],

    pub sel_cat:      usize,
    pub expanded_mods: HashSet<usize>,
    pub scroll:       i32,
    pub scroll_sidebar: i32,

    // Drag
    drag:     bool,
    drag_mx0: i32, drag_my0: i32,
    drag_px0: i32, drag_py0: i32,

    // Resize
    resize_edge:  Option<ResizeEdge>,
    resize_mx0:   i32, resize_my0: i32,
    resize_rect0: [i32; 4],

    // Slider: (module_idx, setting_idx, slider_x_origin)
    slider_drag: Option<(usize, usize, i32)>,

    // Dropdown: (module_idx, setting_idx)
    open_dropdown: Option<(usize, usize)>,
}

impl ClickGui {
    pub fn new(x: i32, y: i32, w: i32, h: i32) -> Box<Self> {
        Box::new(Self {
            pos:  [x, y],
            size: [w, h],
            sel_cat:       0,
            expanded_mods: HashSet::new(),
            scroll:        0,
            scroll_sidebar: 0,
            drag:     false,
            drag_mx0: 0, drag_my0: 0,
            drag_px0: 0, drag_py0: 0,
            resize_edge:  None,
            resize_mx0:   0, resize_my0: 0,
            resize_rect0: [0; 4],
            slider_drag:   None,
            open_dropdown: None,
        })
    }

    fn cat_modules<'a>(&self, modules: &'a [Box<dyn Module>]) -> Vec<usize> {
        let cat = Category::ALL[self.sel_cat];
        modules.iter().enumerate()
            .filter(|(_, m)| m.category() == cat)
            .map(|(i, _)| i)
            .collect()
    }

    fn content_height(&self, modules: &[Box<dyn Module>]) -> i32 {
        let cat_mods = self.cat_modules(modules);
        let mut h = 0i32;
        for &mi in &cat_mods {
            h += MOD_H;
            if self.expanded_mods.contains(&mi) {
                let n = modules[mi].settings().len() as i32;
                if n > 0 { h += n * SET_H + 8; }
                h += 4;
            }
        }
        h
    }

    // ─── Input ────────────────────────────────────────────────────────────────

    pub fn handle_mouse(
        &mut self,
        mx: i32, my: i32,
        down: bool, prev_down: bool,
        screen_w: i32, screen_h: i32,
    ) {
        let pressed  = down && !prev_down;
        let released = !down && prev_down;

        if released {
            self.drag        = false;
            self.resize_edge = None;
            self.slider_drag = None;
            return;
        }

        if pressed {
            let [px, py] = self.pos;
            let [pw, ph] = self.size;

            if let Some(edge) = hit_resize(mx, my, px, py, pw, ph) {
                self.resize_edge  = Some(edge);
                self.resize_mx0   = mx;
                self.resize_my0   = my;
                self.resize_rect0 = [px, py, pw, ph];
                return;
            }

            if mx >= px && mx < px+pw && my >= py && my < py+HEADER_H {
                self.drag     = true;
                self.drag_mx0 = mx; self.drag_my0 = my;
                self.drag_px0 = px; self.drag_py0 = py;
                return;
            }

            self.handle_click_inner(mx, my);
            return;
        }

        if down {
            let [pw, ph] = self.size;
            if self.drag {
                let dx = mx - self.drag_mx0;
                let dy = my - self.drag_my0;
                self.pos[0] = (self.drag_px0 + dx).clamp(0, screen_w - pw);
                self.pos[1] = (self.drag_py0 + dy).clamp(0, screen_h - ph);
            } else if let Some(edge) = self.resize_edge {
                self.apply_resize(edge, mx, my, screen_w, screen_h);
            }
        }
    }

    fn apply_resize(&mut self, edge: ResizeEdge, mx: i32, my: i32, sw: i32, sh: i32) {
        let dx = mx - self.resize_mx0;
        let dy = my - self.resize_my0;
        let [rx, ry, rw, rh] = self.resize_rect0;
        let (mut nx, mut ny, mut nw, mut nh) = (rx, ry, rw, rh);

        match edge {
            ResizeEdge::E  | ResizeEdge::NE | ResizeEdge::SE => nw = (rw + dx).max(MIN_W),
            ResizeEdge::W  | ResizeEdge::NW | ResizeEdge::SW => {
                nw = (rw - dx).max(MIN_W);
                nx = rx + rw - nw;
            }
            _ => {}
        }
        match edge {
            ResizeEdge::S  | ResizeEdge::SE | ResizeEdge::SW => nh = (rh + dy).max(MIN_H),
            ResizeEdge::N  | ResizeEdge::NE | ResizeEdge::NW => {
                nh = (rh - dy).max(MIN_H);
                ny = ry + rh - nh;
            }
            _ => {}
        }

        nx = nx.clamp(0, sw - nw);
        ny = ny.clamp(0, sh - nh);
        self.pos  = [nx, ny];
        self.size = [nw, nh];
    }

    fn handle_click_inner(&mut self, mx: i32, my: i32) {
        let [px, py] = self.pos;
        let [_, ph] = self.size;
        let list_top = py + LOGO_H + 1;
        let list_bot = py + ph;
        for (ci, _) in Category::ALL.iter().enumerate() {
            let iy = py + LOGO_H + 4 + ci as i32 * CAT_H - self.scroll_sidebar;
            if mx >= px && mx < px+SIDEBAR_W && my >= iy && my < iy+CAT_H
                && my >= list_top && my < list_bot {
                self.sel_cat = ci;
                self.expanded_mods.clear();
                self.scroll  = 0;
                return;
            }
        }
    }

    pub fn handle_click(&mut self, mx: i32, my: i32, modules: &mut [Box<dyn Module>]) {
        let [px, py] = self.pos;
        let [pw, ph] = self.size;
        let cx     = px + SIDEBAR_W;
        let cw     = pw - SIDEBAR_W;
        let list_y = py + HEADER_H;
        let list_h = ph - HEADER_H;

        if mx < cx || mx >= cx+cw { return; }

        // If a dropdown is open, check for option clicks first
        if let Some((dmi, dsi)) = self.open_dropdown {
            let settings = modules[dmi].settings().to_vec();
            if let Some(setting) = settings.get(dsi) {
                if let Setting::Dropdown { options, .. } = setting {
                    // Compute the setting's sy position
                    let cat_mods = self.cat_modules(modules);
                    let mut item_y = list_y - self.scroll;
                    'outer: for &mi in &cat_mods {
                        item_y += MOD_H;
                        if self.expanded_mods.contains(&mi) {
                            let mods_settings = modules[mi].settings().to_vec();
                            for (si, _) in mods_settings.iter().enumerate() {
                                let sy = item_y;
                                if mi == dmi && si == dsi {
                                    // Panel is at sy + SET_H
                                    let panel_y = sy + SET_H;
                                    let panel_h = options.len() as i32 * SET_H;
                                    if mx >= cx+8 && mx < cx+cw-8
                                        && my >= panel_y && my < panel_y+panel_h
                                    {
                                        let oi = ((my - panel_y) / SET_H) as usize;
                                        if oi < options.len() {
                                            modules[dmi].settings_mut()[dsi].set_enum(oi);
                                        }
                                        self.open_dropdown = None;
                                        return;
                                    }
                                    break 'outer;
                                }
                                item_y += SET_H;
                            }
                            let n = mods_settings.len() as i32;
                            if n > 0 { item_y += 8; }
                            item_y += 4;
                        }
                    }
                }
            }
            // Click outside dropdown closes it
            self.open_dropdown = None;
        }

        let cat_mods = self.cat_modules(modules);
        let mut item_y = list_y - self.scroll;

        for &mi in &cat_mods {
            let ry = item_y;

            if my >= list_y && my < list_y+list_h {
                let tgl_x = cx + cw - TGL_W - 8;
                let tgl_y = ry + (MOD_H - TGL_H) / 2;
                if mx >= tgl_x && mx < tgl_x+TGL_W && my >= tgl_y && my < tgl_y+TGL_H {
                    modules[mi].toggle();
                    return;
                }
                if my >= ry && my < ry+MOD_H {
                    if self.expanded_mods.contains(&mi) {
                        self.expanded_mods.remove(&mi);
                    } else {
                        self.expanded_mods.insert(mi);
                    }
                    return;
                }
            }

            item_y += MOD_H;

            if self.expanded_mods.contains(&mi) {
                let settings = modules[mi].settings().to_vec();
                for (si, setting) in settings.iter().enumerate() {
                    let sy = item_y;
                    if my >= list_y && my < list_y+list_h {
                        match setting {
                            Setting::Bool { .. } => {
                                let tgl_x = cx + cw - TGL_W - 8;
                                let tgl_y = sy + (SET_H - TGL_H) / 2;
                                if mx >= tgl_x && mx < tgl_x+TGL_W && my >= tgl_y && my < tgl_y+TGL_H {
                                    modules[mi].settings_mut()[si].toggle_bool();
                                    return;
                                }
                            }
                            Setting::Float { .. } | Setting::Int { .. } => {
                                let slx = cx + 8;
                                let slw = cw - 16;
                                let sly = sy + SET_H - 9;
                                if mx >= slx && mx < slx+slw && my >= sly && my < sly+6 {
                                    self.slider_drag = Some((mi, si, slx));
                                    return;
                                }
                            }
                            Setting::Enum { options, .. } => {
                                let pill_start = cx + (cw as f32 * 0.42) as i32;
                                let pill_total = cx + cw - 8 - pill_start;
                                let n = options.len() as i32;
                                let pill_w = ((pill_total / n) - 2).max(20);
                                for (oi, _) in options.iter().enumerate() {
                                    let px2 = pill_start + oi as i32 * (pill_w + 2);
                                    let py2 = sy + 4;
                                    let ph2 = SET_H - 8;
                                    if mx >= px2 && mx < px2+pill_w && my >= py2 && my < py2+ph2 {
                                        if let Setting::Enum { value: v, .. } = &mut modules[mi].settings_mut()[si] {
                                            *v = oi;
                                        }
                                        return;
                                    }
                                }
                            }
                            Setting::Dropdown { .. } => {
                                // Click on the dropdown header button toggles open state
                                let btn_w = (cw as f32 * 0.38) as i32;
                                let btn_x = cx + cw - btn_w - 8;
                                let btn_y = sy + 4;
                                let btn_h = SET_H - 8;
                                if mx >= btn_x && mx < btn_x+btn_w && my >= btn_y && my < btn_y+btn_h {
                                    if self.open_dropdown == Some((mi, si)) {
                                        self.open_dropdown = None;
                                    } else {
                                        self.open_dropdown = Some((mi, si));
                                    }
                                    return;
                                }
                            }
                            _ => {}
                        }
                    }
                    item_y += SET_H;
                }
                if !settings.is_empty() { item_y += 8; }
                item_y += 4;
            }
        }
    }

    pub fn handle_scroll(&mut self, mx: i32, delta: i32, modules: &[Box<dyn Module>]) {
        let [px, _py] = self.pos;
        let [_pw, ph] = self.size;

        if mx < px + SIDEBAR_W {
            // Scroll sidebar
            let total_cat_h = CAT_H * 6 + LOGO_H + 4;
            let visible_cat_h = ph - LOGO_H - 4;
            let max_scroll = (total_cat_h - visible_cat_h).max(0);
            self.scroll_sidebar = (self.scroll_sidebar - delta * 15).clamp(0, max_scroll);
        } else {
            let list_h   = ph - HEADER_H;
            let total_h  = self.content_height(modules);
            let max_scroll = (total_h - list_h).max(0);
            self.scroll = (self.scroll - delta * 15).clamp(0, max_scroll);
        }
    }

    pub fn handle_slider_drag(&mut self, mx: i32, modules: &mut [Box<dyn Module>]) {
        if let Some((mi, si, slx)) = self.slider_drag {
            let cw = self.size[0] - SIDEBAR_W;
            let slw = cw - 16;
            let t = ((mx - slx) as f32 / slw as f32).clamp(0.0, 1.0);
            let settings = modules[mi].settings_mut();
            if si < settings.len() {
                match &mut settings[si] {
                    Setting::Float { value, min, max, .. } => {
                        *value = *min + t * (*max - *min);
                    }
                    Setting::Int { value, min, max, .. } => {
                        *value = (*min + (t * (*max - *min) as f32) as i32).clamp(*min, *max);
                    }
                    _ => {}
                }
            }
        }
    }

    // ─── Cursor ───────────────────────────────────────────────────────────────

    /// Returns cursor type for current mouse position:
    /// 0=arrow, 1=h-resize, 2=v-resize, 3=crosshair (diagonal corners), 4=move
    pub fn cursor_type(&self, mx: i32, my: i32) -> i32 {
        let [px, py] = self.pos;
        let [pw, ph] = self.size;

        // If already resizing, keep cursor locked to that edge
        if let Some(edge) = self.resize_edge {
            return edge_cursor(edge);
        }

        // Resize zones take priority over header drag
        if let Some(edge) = hit_resize(mx, my, px, py, pw, ph) {
            return edge_cursor(edge);
        }

        // Header drag zone
        if mx >= px && mx < px+pw && my >= py && my < py+HEADER_H {
            return 4;
        }

        0
    }

    // ─── Render ───────────────────────────────────────────────────────────────

    pub fn paint_nvg(&mut self, s: &mut NvgSurface, modules: &mut [Box<dyn Module>], mx: i32, my: i32) {
        let [px, py] = self.pos;
        let [pw, ph] = self.size;
        let cx     = px + SIDEBAR_W;
        let cw     = pw - SIDEBAR_W;
        let list_y = py + HEADER_H;
        let list_h = ph - HEADER_H;

        let cat_mods = self.cat_modules(modules);

        // Outer window background
        let (r,g,b,a) = theme::BG;
        s.push_rounded_rect(px, py, px+pw, py+ph,
            CR, CR, CR, CR,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);

        // Sidebar
        paint_sidebar(s, px, py, ph, self.sel_cat, self.scroll_sidebar, mx, my);

        // Content header
        let (r,g,b,a) = theme::HEADER_BG;
        s.push_rounded_rect(cx, py, cx+cw, py+HEADER_H,
            0.0, CR, 0.0, 0.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);

        let cat_name_upper = Category::ALL[self.sel_cat].name().to_uppercase();
        let (r,g,b,_) = theme::TXT_DIM;
        s.push_text_abs((cx+14) as f32, py as f32, cw as f32-28.0, HEADER_H as f32,
            11, r as f32/255.0, g as f32/255.0, b as f32/255.0, 1.0, &cat_name_upper);

        // Header/content divider
        let (r,g,b,a) = theme::DIVIDER;
        s.push_rounded_rect(cx, py+HEADER_H, cx+cw, py+HEADER_H+1,
            0.0, 0.0, 0.0, 0.0,
            r as f32/255.0, g as f32/255.0, b as f32/255.0, a as f32/255.0);

        // Scissor module list
        s.cmds.push(RenderCmd::scissor_start(cx as f32, list_y as f32, cw as f32, list_h as f32));

        // Track open dropdown position for rendering after scissor (owned clone)
        let mut open_dropdown_pos: Option<(i32, i32, Setting)> = None;
        let open_dd = self.open_dropdown;

        let mut item_y = list_y - self.scroll;
        for (row_idx, &mi) in cat_mods.iter().enumerate() {
            let ry      = item_y;
            let module  = &modules[mi];
            let enabled = module.is_enabled();
            let expanded = self.expanded_mods.contains(&mi);
            let hovered = mx >= cx && mx < cx+cw && my >= ry && my < ry+MOD_H
                          && my >= list_y && my < list_y+list_h;

            paint_module_row(s, cx, cw, ry, module.name(), enabled, expanded, hovered, row_idx);

            item_y += MOD_H;

            if expanded {
                let settings = module.settings().to_vec();
                let n = settings.len() as i32;
                if n > 0 {
                    let sh = n * SET_H + 8;
                    s.push_rounded_rect(cx, item_y, cx+cw, item_y+sh,
                        0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.12);

                    for (si, setting) in settings.iter().enumerate() {
                        let sy = item_y + si as i32 * SET_H;
                        let is_open_dd = open_dd == Some((mi, si));
                        if let Setting::Dropdown { .. } = setting {
                            paint_dropdown(s, cx, cw, sy, SET_H, setting, false);
                            if is_open_dd {
                                open_dropdown_pos = Some((cx, sy, setting.clone()));
                            }
                        } else {
                            paint_setting(s, cx, cw, sy, SET_H, setting);
                        }
                    }
                    item_y += sh;
                }
                item_y += 4;
            }
        }

        s.cmds.push(RenderCmd::scissor_end());

        // Render open dropdown list outside scissor (on top)
        if let Some((ddcx, ddsy, ref setting)) = open_dropdown_pos {
            paint_dropdown(s, ddcx, cw, ddsy, SET_H, setting, true);
        }

        // Scrollbar
        let total_h = self.content_height(modules);
        if total_h > list_h {
            let sb_w   = 3;
            let sb_x   = cx + cw - sb_w - 2;
            let ratio  = list_h as f32 / total_h as f32;
            let thumb_h = ((list_h as f32 * ratio) as i32).max(20);
            let max_scroll = total_h - list_h;
            let thumb_y = list_y + (self.scroll as f32 / max_scroll as f32
                * (list_h - thumb_h) as f32) as i32;
            let (r,g,b,_) = theme::ACCENT;
            s.push_rounded_rect(sb_x, thumb_y, sb_x+sb_w, thumb_y+thumb_h,
                2.0, 2.0, 2.0, 2.0,
                r as f32/255.0, g as f32/255.0, b as f32/255.0, 0.5);
        }
    }
}
