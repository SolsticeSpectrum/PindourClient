use crate::events::{Render3dEvent, Render2dEvent};
use crate::modules::{Category, Module, Setting};
use crate::render::{Color, Render3d, Render2d};

const TYPE_SHEEP:   u8 = 1;
const TYPE_PIG:     u8 = 2;
const TYPE_CREEPER: u8 = 3;
const TYPE_ZOMBIE:  u8 = 4;

fn color_for_type(type_id: u8) -> Color {
    match type_id {
        TYPE_SHEEP   => Color::rgba(255, 255, 255, 180),
        TYPE_PIG     => Color::rgba(255, 150, 150, 180),
        TYPE_CREEPER => Color::rgba(0,   255, 0,   180),
        TYPE_ZOMBIE  => Color::rgba(0,   150, 0,   180),
        _            => Color::rgba(200, 200, 200, 180),
    }
}

#[derive(Debug)]
pub struct Esp {
    enabled:  bool,
    settings: Vec<Setting>,
}

impl Esp {
    pub fn new() -> Self {
        Self {
            enabled: false,
            settings: vec![
                Setting::enum_setting("Mode", "Render mode", 0, &["3D", "2D"]),
                Setting::bool("Sheep",   "Show sheep",    true),
                Setting::bool("Pig",     "Show pigs",     true),
                Setting::bool("Creeper", "Show creepers",  true),
                Setting::bool("Zombie",  "Show zombies",   true),
            ],
        }
    }

    fn mode(&self) -> usize {
        self.settings[0].get_enum().unwrap_or(0)
    }

    fn type_enabled(&self, type_id: u8) -> bool {
        let idx = match type_id {
            TYPE_SHEEP   => 1,
            TYPE_PIG     => 2,
            TYPE_CREEPER => 3,
            TYPE_ZOMBIE  => 4,
            _ => return false,
        };
        self.settings.get(idx).and_then(|s| s.get_bool()).unwrap_or(false)
    }
}

impl Module for Esp {
    fn name(&self) -> &'static str { "ESP" }
    fn description(&self) -> &'static str { "Highlights entities through walls" }
    fn category(&self) -> Category { Category::Render }

    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }

    fn settings(&self) -> &[Setting] { &self.settings }
    fn settings_mut(&mut self) -> &mut [Setting] { &mut self.settings }

    fn on_tick(&mut self, _event: &crate::events::TickEvent) {}

    fn on_render3d(&mut self, event: &Render3dEvent, r: &mut Render3d) {
        if self.mode() != 0 { return; }

        let entities = event.mc.world().entities();

        for entity in &entities {
            if !self.type_enabled(entity.type_id) { continue; }

            let (x, y, z) = entity.lerp_pos(event.tick_delta);
            let hw = entity.bb_width as f64 / 2.0;
            let bh = entity.bb_height as f64;

            let color = color_for_type(entity.type_id);

            r.box_outline(
                (x - hw) as f32, y as f32,        (z - hw) as f32,
                (x + hw) as f32, (y + bh) as f32, (z + hw) as f32,
                color,
            );
        }
    }

    fn on_render2d(&mut self, event: &Render2dEvent, r: &mut Render2d) {
        if self.mode() != 1 { return; }

        let entities = event.mc.world().entities();

        for entity in &entities {
            if !self.type_enabled(entity.type_id) { continue; }

            let (x, y, z) = entity.lerp_pos(event.tick_delta);
            let hw = entity.bb_width as f64 / 2.0;
            let bh = entity.bb_height as f64;

            // 8 aabb corners
            let corners = [
                (x - hw, y,      z - hw),
                (x + hw, y,      z - hw),
                (x + hw, y,      z + hw),
                (x - hw, y,      z + hw),
                (x - hw, y + bh, z - hw),
                (x + hw, y + bh, z - hw),
                (x + hw, y + bh, z + hw),
                (x - hw, y + bh, z + hw),
            ];

            let mut min_sx = f32::MAX;
            let mut min_sy = f32::MAX;
            let mut max_sx = f32::MIN;
            let mut max_sy = f32::MIN;
            let mut visible = true;

            for &(cx, cy, cz) in &corners {
                match event.project(cx, cy, cz) {
                    Some((sx, sy)) => {
                        min_sx = min_sx.min(sx);
                        min_sy = min_sy.min(sy);
                        max_sx = max_sx.max(sx);
                        max_sy = max_sy.max(sy);
                    }
                    None => {
                        visible = false;
                        break;
                    }
                }
            }

            if !visible { continue; }

            let w = max_sx - min_sx;
            let h = max_sy - min_sy;
            if w < 1.0 || h < 1.0 { continue; }

            let color = color_for_type(entity.type_id);
            r.quad_outline(min_sx, min_sy, w, h, color);
        }
    }
}
