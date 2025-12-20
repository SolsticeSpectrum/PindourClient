use super::{Category, Minecraft, Module, Setting};

#[derive(Debug)]
pub struct Fly {
    enabled:  bool,
    settings: [Setting; 2],
}

impl Fly {
    pub fn new() -> Self {
        Self {
            enabled: true,
            settings: [
                Setting::Toggle { name: "Rotation Snap", value: false },
                Setting::Slider { name: "Speed", value: 1.2, min: 0.1, max: 5.0 },
            ],
        }
    }

    fn rotation_snap(&self) -> bool {
        self.settings[0].get_bool().unwrap_or(false)
    }

    fn speed(&self) -> f64 {
        self.settings[1].get_f32().unwrap_or(1.2) as f64
    }
}

impl Module for Fly {
    fn name(&self) -> &'static str { "Fly" }
    fn description(&self) -> &'static str { "Smooth creative-style flight" }
    fn category(&self) -> Category { Category::Movement }

    fn is_enabled(&self) -> bool { self.enabled }
    fn set_enabled(&mut self, enabled: bool) { self.enabled = enabled; }

    fn settings(&self) -> &[Setting] { &self.settings }
    fn settings_mut(&mut self) -> &mut [Setting] { &mut self.settings }

    fn on_disable(&mut self) {
        // handled on the java side
    }

    fn on_tick(&mut self, mc: &Minecraft) {
        let speed         = self.speed();
        let rotation_snap = self.rotation_snap();

        let player       = mc.player();
        let age          = player.get_age();
        let is_on_ground = player.is_on_ground();
        let yaw          = player.get_yaw() as f64;
        let (x, y, z)    = player.get_pos();

        if !is_on_ground {
            player.set_flying(true);
        }

        let mut anti_kick_vel = 0.0;
        if age % 20 == 0 {
            let block_y = (y - 0.069).floor() as i32;
            let world = mc.world();
            if world.is_block_replaceable(x.floor() as i32, block_y, z.floor() as i32)
                && !world.is_block_liquid(x.floor() as i32, block_y, z.floor() as i32)
            {
                anti_kick_vel = -0.069;
            }
        }

        player.set_velocity(0.0, anti_kick_vel, 0.0);

        let yaw_eff = if rotation_snap {
            (yaw / 90.0).round() * 90.0
        } else {
            yaw
        };

        let yaw_rad    = -yaw_eff.to_radians();
        let forward_x  = speed * yaw_rad.sin();
        let forward_z  = speed * yaw_rad.cos();
        let strafe_rad = yaw_rad + std::f64::consts::FRAC_PI_2;
        let strafe_x   = speed * strafe_rad.sin();
        let strafe_z   = speed * strafe_rad.cos();

        let input = mc.input();

        if input.jump() {
            player.add_velocity(0.0, speed, 0.0);
        }
        if input.sneak() {
            player.add_velocity(0.0, -speed, 0.0);
        }

        if input.forward() {
            player.add_velocity(forward_x, 0.0, forward_z);
        }
        if input.backward() {
            player.add_velocity(-forward_x, 0.0, -forward_z);
        }
        if input.left() {
            player.add_velocity(strafe_x, 0.0, strafe_z);
        }
        if input.right() {
            player.add_velocity(-strafe_x, 0.0, -strafe_z);
        }
    }
}

impl Default for Fly {
    fn default() -> Self {
        Self::new()
    }
}
