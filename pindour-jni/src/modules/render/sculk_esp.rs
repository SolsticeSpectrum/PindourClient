use std::collections::HashSet;

use robusta_jni::jni::objects::JObject;

use crate::events::{Render3dEvent, TickEvent};
use crate::modules::{Category, Minecraft, Module, Setting};
use crate::render::{Color, Render3d};

const SCAN_INTERVAL: i32 = 60;
const BLOCKS_PER_TICK: usize = 512;

#[derive(Clone, Copy, Debug, Default, Eq, Hash, PartialEq)]
struct Pos {
    x: i32,
    y: i32,
    z: i32,
}

impl Pos {
    fn new(x: i32, y: i32, z: i32) -> Self {
        Self { x, y, z }
    }
}

#[derive(Clone, Copy, Debug)]
struct Sensor {
    pos:   Pos,
    range: i32,
}

#[derive(Debug)]
struct ScanState {
    sens:      Vec<Sensor>,
    shrks:     Vec<Pos>,
    shrk_id:   i32,
    sens_idx:  usize,
    block_off: usize,
    pending:   HashSet<Pos>,
}

#[derive(Debug)]
pub struct SculkEsp {
    enabled:  bool,
    settings: Vec<Setting>,
    tick:     i32,
    spots:    HashSet<Pos>,
    scan:     Option<ScanState>,
}

impl SculkEsp {
    pub fn new() -> Self {
        Self {
            enabled:  false,
            settings: vec![Setting::float("Radius", "Scan radius", 64.0, 0.0, 256.0, 0)],
            tick:     0,
            spots:    HashSet::new(),
            scan:     None,
        }
    }

    fn radius(&self) -> i32 {
        self.settings[0].get_float().unwrap_or(64.0).round() as i32
    }

    fn sens_range(calib: bool) -> i32 {
        if calib { 16 } else { 8 }
    }

    fn in_range(a: Pos, b: Pos, range: i32) -> bool {
        let dx = a.x - b.x;
        let dy = a.y - b.y;
        let dz = a.z - b.z;
        dx * dx + dy * dy + dz * dz <= range * range
    }

    fn has_red_out(world: &crate::modules::mc::World<'_>, pos: Pos) -> bool {
        let env = world.env();
        let wire_id = world.block_id_of("REDSTONE_WIRE");
        let comp_cls = env.find_class("net/minecraft/world/level/block/ComparatorBlock").ok();
        let obs_cls = env.find_class("net/minecraft/world/level/block/ObserverBlock").ok();

        for (dx, dy, dz) in [(1, 0, 0), (-1, 0, 0), (0, 1, 0), (0, -1, 0), (0, 0, 1), (0, 0, -1)] {
            let ax = pos.x + dx;
            let ay = pos.y + dy;
            let az = pos.z + dz;

            let state = match world.block_state_obj(ax, ay, az) {
                Some(s) => s,
                None => continue,
            };

            let block = match env.call_method(
                state,
                "getBlock",
                "()Lnet/minecraft/world/level/block/Block;",
                &[],
            ).and_then(|v| v.l()) {
                Ok(b) => b,
                Err(_) => continue,
            };

            if world.block_id(ax, ay, az) == wire_id {
                return true;
            }

            if let Some(cls) = comp_cls {
                if env.is_instance_of(block, cls).unwrap_or(false) {
                    if let Ok(p) = env.get_static_field(
                        cls,
                        "FACING",
                        "Lnet/minecraft/world/level/block/state/properties/DirectionProperty;",
                    ).and_then(|v| v.l()) {
                        if let Ok(f) = env.call_method(
                            state,
                            "getValue",
                            "(Lnet/minecraft/world/level/block/state/properties/Property;)Ljava/lang/Comparable;",
                            &[robusta_jni::jni::objects::JValue::Object(p)],
                        ).and_then(|v| v.l()) {
                            let fx = env.call_method(f, "getStepX", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                            let fy = env.call_method(f, "getStepY", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                            let fz = env.call_method(f, "getStepZ", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                            if fx == dx && fy == dy && fz == dz {
                                return true;
                            }
                        }
                    }
                }
            }

            if let Some(cls) = obs_cls {
                if env.is_instance_of(block, cls).unwrap_or(false) {
                    if let Ok(p) = env.get_static_field(
                        cls,
                        "FACING",
                        "Lnet/minecraft/world/level/block/state/properties/DirectionProperty;",
                    ).and_then(|v| v.l()) {
                        if let Ok(f) = env.call_method(
                            state,
                            "getValue",
                            "(Lnet/minecraft/world/level/block/state/properties/Property;)Ljava/lang/Comparable;",
                            &[robusta_jni::jni::objects::JValue::Object(p)],
                        ).and_then(|v| v.l()) {
                            let fx = env.call_method(f, "getStepX", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                            let fy = env.call_method(f, "getStepY", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                            let fz = env.call_method(f, "getStepZ", "()I", &[]).and_then(|v| v.i()).unwrap_or(0);
                            if fx == -dx && fy == -dy && fz == -dz {
                                return true;
                            }
                        }
                    }
                }
            }
        }

        false
    }

    fn block_count(range: i32) -> usize {
        let d = (range * 2 + 1) as usize;
        d * d * d
    }

    fn off_to_pos(sensor: &Sensor, offset: usize) -> (i32, i32, i32) {
        let range = sensor.range;
        let d = (range * 2 + 1) as usize;
        let o = offset;
        let dz = (o % d) as i32 - range;
        let dy = ((o / d) % d) as i32 - range;
        let dx = (o / (d * d)) as i32 - range;
        (sensor.pos.x + dx, sensor.pos.y + dy, sensor.pos.z + dz)
    }

    fn chk_block(
        world: &crate::modules::mc::World<'_>,
        sensor: &Sensor,
        x: i32,
        y: i32,
        z: i32,
        shrk_id: i32,
    ) -> Option<Pos> {
        let range = sensor.range;
        let dx = x - sensor.pos.x;
        let dy = y - sensor.pos.y;
        let dz = z - sensor.pos.z;
        if dx * dx + dy * dy + dz * dz > range * range { return None; }

        if !world.is_in_bounds(x, y, z) { return None; }
        if world.is_air(x, y, z) { return None; }
        if !world.is_air(x, y + 1, z) { return None; }
        if world.block_id(x, y, z) == shrk_id { return None; }

        let mut fy = y;
        let full = world.is_face_full_up(x, y, z);
        let solid = world.is_solid_render(x, y, z);
        if !full || !solid {
            let down = y - 1;
            if !world.is_in_bounds(x, down, z) { return None; }
            if world.block_id(x, down, z) == world.block_id(x, y, z) { return None; }
            fy = down;
        }

        let sx = sensor.pos.x as f64 + 0.5;
        let sy = sensor.pos.y as f64 + 0.5;
        let sz = sensor.pos.z as f64 + 0.5;
        let tx = x as f64 + 0.5;
        let ty = fy as f64 + 0.5;
        let tz = z as f64 + 0.5;

        if world.is_vibration_occluded(sx, sy, sz, tx, ty, tz) { return None; }

        Some(Pos::new(x, fy, z))
    }

    fn start_scan(&mut self, mc: &Minecraft) {
        let world = mc.world();
        let env = world.env();

        let sens_cls = match env.find_class("net/minecraft/world/level/block/entity/SculkSensorBlockEntity") {
            Ok(c) => c,
            Err(_) => return,
        };
        let calib_cls = match env.find_class(
            "net/minecraft/world/level/block/entity/CalibratedSculkSensorBlockEntity",
        ) {
            Ok(c) => c,
            Err(_) => return,
        };
        let shrk_cls = match env.find_class("net/minecraft/world/level/block/entity/SculkShriekerBlockEntity") {
            Ok(c) => c,
            Err(_) => return,
        };

        let radius = self.radius();
        let scan_r = radius + 16;
        let scan_r2 = scan_r * scan_r;
        let (px, py, pz) = mc.player().get_pos();
        let px = px.floor() as i32;
        let py = py.floor() as i32;
        let pz = pz.floor() as i32;

        let mut shrks: Vec<Pos> = Vec::new();
        let mut sens: Vec<Sensor> = Vec::new();

        for chunk in world.loaded_chunks() {
            for be in chunk.block_entities() {
                let be_obj = JObject::from(be);

                if env.is_instance_of(be_obj, shrk_cls).unwrap_or(false) {
                    if let Some(p) = world.block_entity_pos(be) {
                        shrks.push(Pos::new(p.0, p.1, p.2));
                    }
                    continue;
                }

                let calib = env.is_instance_of(be_obj, calib_cls).unwrap_or(false);
                let is_sens = calib || env.is_instance_of(be_obj, sens_cls).unwrap_or(false);

                if is_sens {
                    if let Some(p) = world.block_entity_pos(be) {
                        let dx = p.0 - px;
                        let dy = p.1 - py;
                        let dz = p.2 - pz;
                        if dx * dx + dy * dy + dz * dz > scan_r2 { continue; }

                        sens.push(Sensor {
                            pos:   Pos::new(p.0, p.1, p.2),
                            range: Self::sens_range(calib),
                        });
                    }
                }
            }
        }

        let shrk_id = world.block_id_of("SCULK_SHRIEKER");

        self.scan = Some(ScanState {
            sens,
            shrks,
            shrk_id,
            sens_idx:  0,
            block_off: 0,
            pending:   HashSet::new(),
        });
    }

    fn cont_scan(&mut self, mc: &Minecraft) {
        let scan = match &mut self.scan {
            Some(s) => s,
            None => return,
        };

        let world = mc.world();
        let shrk_id = scan.shrk_id;
        let mut budget = BLOCKS_PER_TICK;

        while budget > 0 {
            if scan.sens_idx >= scan.sens.len() {
                self.spots = std::mem::take(&mut scan.pending);
                self.scan = None;
                return;
            }

            let sensor = &scan.sens[scan.sens_idx];
            let total_block = Self::block_count(sensor.range);

            if scan.block_off == 0 {
                let has_shrk = scan.shrks.iter().any(|s| Self::in_range(sensor.pos, *s, sensor.range));
                if !has_shrk {
                    scan.sens_idx += 1;
                    continue;
                }

                if Self::has_red_out(&world, sensor.pos) {
                    scan.sens_idx += 1;
                    continue;
                }
            }

            while scan.block_off < total_block && budget > 0 {
                let (x, y, z) = Self::off_to_pos(sensor, scan.block_off);
                scan.block_off += 1;
                budget -= 1;

                if let Some(pos) = Self::chk_block(&world, sensor, x, y, z, shrk_id) {
                    scan.pending.insert(pos);
                }
            }

            if scan.block_off >= total_block {
                scan.sens_idx += 1;
                scan.block_off = 0;
            }
        }
    }
}

impl Module for SculkEsp {
    fn name(&self) -> &'static str { "Sculk Esp" }
    fn description(&self) -> &'static str { "Shows sculk sensor danger spots" }
    fn category(&self) -> Category { Category::Render }

    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }

    fn settings(&self) -> &[Setting] { &self.settings }
    fn settings_mut(&mut self) -> &mut [Setting] { &mut self.settings }

    fn on_enable(&mut self) {
        self.tick = 0;
        self.spots.clear();
        self.scan = None;
    }

    fn on_disable(&mut self) {
        self.spots.clear();
        self.scan = None;
    }

    fn on_tick(&mut self, event: &TickEvent) {
        self.tick = self.tick.wrapping_add(1);

        if self.scan.is_some() {
            self.cont_scan(event.mc);
            return;
        }

        if self.tick % SCAN_INTERVAL == 0 {
            self.start_scan(event.mc);
            self.cont_scan(event.mc);
        }
    }

    fn on_render3d(&mut self, event: &Render3dEvent, r: &mut Render3d) {
        let color = Color::rgba(255, 255, 255, 100);
        let radius = self.radius();
        let r2 = radius * radius;
        let (px, py, pz) = event.mc.player().get_pos();
        let px = px.floor() as i32;
        let py = py.floor() as i32;
        let pz = pz.floor() as i32;

        for pos in &self.spots {
            let dx = pos.x - px;
            let dy = pos.y - py;
            let dz = pos.z - pz;
            if dx * dx + dy * dy + dz * dz > r2 { continue; }

            let x1 = pos.x as f32;
            let y1 = pos.y as f32 + 1.0075;
            let z1 = pos.z as f32;
            let x2 = x1 + 1.0;
            let z2 = z1 + 1.0;

            r.line(x1, y1, z1, x2, y1, z1, color);
            r.line(x1, y1, z1, x1, y1, z2, color);
            r.line(x2, y1, z1, x2, y1, z2, color);
            r.line(x2, y1, z2, x1, y1, z2, color);
            r.line(x2, y1, z2, x1, y1, z1, color);
        }
    }
}
