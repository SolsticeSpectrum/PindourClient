use crate::events::TickEvent;
use crate::modules::{Category, Minecraft, Module, Setting};

#[derive(Debug)]
pub struct Fly {
    enabled:   bool,
    prev_on:   bool,
    speed_val: f64,
    settings:  Vec<Setting>,
}

impl Fly {
    pub fn new() -> Self {
        Self {
            enabled:   false,
            prev_on:   false,
            speed_val: 1.2,
            settings: vec![
                Setting::float("Speed", "Flight speed multiplier", 1.2, 0.1, 10.0, 1),
                Setting::bool("Rotation Snap", "Snap movement to 90 degree angles", false),
            ],
        }
    }

    fn speed(&self) -> f64 {
        self.settings[0].get_float().unwrap_or(1.2) as f64
    }

    fn rot_snap(&self) -> bool {
        self.settings[1].get_bool().unwrap_or(false)
    }
}

impl Module for Fly {
    fn name(&self) -> &'static str { "Fly" }
    fn description(&self) -> &'static str { "Allows you to fly." }
    fn category(&self) -> Category { Category::Movement }

    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }

    fn settings(&self) -> &[Setting] { &self.settings }
    fn settings_mut(&mut self) -> &mut [Setting] { &mut self.settings }

    fn on_enable(&mut self) {
        self.speed_val = self.speed();
    }

    fn on_disable(&mut self) {}

    fn update(&mut self, mc: &Minecraft) {
        if self.prev_on && !self.enabled {
            let player = mc.player();
            player.set_flying(false);
        }
        self.prev_on = self.enabled;
    }

    fn on_tick(&mut self, event: &TickEvent) {
        self.speed_val = self.speed();
        let speed = self.speed_val;
        let snap  = self.rot_snap();

        let player = event.mc.player();
        let age = player.get_age();
        let on_ground = player.is_on_ground();
        let yaw = player.get_yaw() as f64;
        let (x, y, z) = player.get_pos();

        if !on_ground {
            player.set_flying(true);
        }

        let mut kick_vel = 0.0;
        if age % 20 == 0 {
            let by = (y - 0.069).floor() as i32;
            let world = event.mc.world();
            if world.is_block_replaceable(x.floor() as i32, by, z.floor() as i32)
                && !world.is_block_liquid(x.floor() as i32, by, z.floor() as i32)
            {
                kick_vel = -0.069;
            }
        }

        player.set_velocity(0.0, kick_vel, 0.0);

        let yaw_eff = if snap { (yaw / 90.0).round() * 90.0 } else { yaw };

        let yaw_rad    = -yaw_eff.to_radians();
        let forward_x  = speed * yaw_rad.sin();
        let forward_z  = speed * yaw_rad.cos();
        let strafe_rad = yaw_rad + std::f64::consts::FRAC_PI_2;
        let strafe_x   = speed * strafe_rad.sin();
        let strafe_z   = speed * strafe_rad.cos();

        let input = event.mc.input();

        if input.jump()  { player.add_velocity(0.0,  speed, 0.0); }
        if input.sneak() { player.add_velocity(0.0, -speed, 0.0); }

        let fwd = if input.forward() { 1.0 } else if input.backward() { -1.0 } else { 0.0 };
        let str = if input.left() { 1.0 } else if input.right() { -1.0 } else { 0.0 };

        if snap {
            if fwd != 0.0 {
                player.add_velocity(forward_x * fwd, 0.0, forward_z * fwd);
            } else if str != 0.0 {
                player.add_velocity(strafe_x * str, 0.0, strafe_z * str);
            }
        } else {
            if fwd != 0.0 { player.add_velocity(forward_x * fwd, 0.0, forward_z * fwd); }
            if str != 0.0 { player.add_velocity(strafe_x * str, 0.0, strafe_z * str); }
        }
    }
}

impl Default for Fly {
    fn default() -> Self { Self::new() }
}
