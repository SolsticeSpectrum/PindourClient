//! Module system - Rust modules with direct game access.

pub mod mc;
mod betterfly;

pub use betterfly::BetterFly;
pub use mc::Minecraft;

use std::fmt::Debug;

/// Module setting types
#[derive(Debug, Clone)]
pub enum Setting {
    Toggle { name: &'static str, value: bool },
    Slider { name: &'static str, value: f32, min: f32, max: f32 },
}

impl Setting {
    pub fn name(&self) -> &'static str {
        match self {
            Setting::Toggle { name, .. } => name,
            Setting::Slider { name, .. } => name,
        }
    }

    pub fn get_bool(&self) -> Option<bool> {
        match self {
            Setting::Toggle { value, .. } => Some(*value),
            _ => None,
        }
    }

    pub fn get_f32(&self) -> Option<f32> {
        match self {
            Setting::Slider { value, .. } => Some(*value),
            _ => None,
        }
    }

    pub fn set_bool(&mut self, new_value: bool) {
        if let Setting::Toggle { value, .. } = self {
            *value = new_value;
        }
    }

    pub fn set_f32(&mut self, new_value: f32) {
        if let Setting::Slider { value, min, max, .. } = self {
            *value = new_value.clamp(*min, *max);
        }
    }
}

/// Module category
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Movement,
    Combat,
    Render,
    Player,
    World,
    Misc,
}

/// Trait for all modules
pub trait Module: Debug + Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str { "" }
    fn category(&self) -> Category { Category::Misc }

    fn is_enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);

    fn toggle(&mut self) {
        let enabled = !self.is_enabled();
        self.set_enabled(enabled);
        if enabled {
            self.on_enable();
        } else {
            self.on_disable();
        }
    }

    fn settings(&self) -> &[Setting] { &[] }
    fn settings_mut(&mut self) -> &mut [Setting] { &mut [] }

    fn on_enable(&mut self) {}
    fn on_disable(&mut self) {}

    /// Called every tick - module has direct access to game via Minecraft
    fn on_tick(&mut self, mc: &Minecraft);
}

/// Module registry
pub struct Modules {
    modules: Vec<Box<dyn Module>>,
}

impl Modules {
    pub fn new() -> Self {
        let mut modules = Self { modules: Vec::new() };
        modules.init();
        modules
    }

    fn init(&mut self) {
        self.register(BetterFly::new());
    }

    pub fn register<M: Module + 'static>(&mut self, module: M) {
        self.modules.push(Box::new(module));
    }

    pub fn get(&self, name: &str) -> Option<&dyn Module> {
        self.modules.iter()
            .find(|m| m.name() == name)
            .map(|m| m.as_ref())
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut dyn Module> {
        for module in &mut self.modules {
            if module.name() == name {
                return Some(module.as_mut());
            }
        }
        None
    }

    /// Process a tick - dispatch to all enabled modules
    pub fn on_tick(&mut self, mc: &Minecraft) {
        for module in &mut self.modules {
            if module.is_enabled() {
                module.on_tick(mc);
            }
        }
    }

    pub fn all(&self) -> &[Box<dyn Module>] {
        &self.modules
    }
}

impl Default for Modules {
    fn default() -> Self {
        Self::new()
    }
}
