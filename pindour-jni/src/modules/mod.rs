pub mod mc;
pub mod movement;
pub mod render;

pub use mc::Minecraft;
pub use movement::Fly;
pub use render::{Esp, SculkEsp};

use crate::events::{PacketReceiveEvent, PacketSendEvent, Render3dEvent, Render2dEvent, TickEvent};
use crate::render::{Render3d, Render2d};
use std::fmt::Debug;
use std::sync::Mutex;

static MODULES: Mutex<Option<Modules>> = Mutex::new(None);

pub fn get_or_init() -> std::sync::MutexGuard<'static, Option<Modules>> {
    let mut guard = MODULES.lock().unwrap();
    if guard.is_none() {
        *guard = Some(Modules::new());
    }
    guard
}

#[derive(Debug, Clone)]
pub enum Setting {
    Bool {
        name: &'static str,
        description: &'static str,
        value: bool,
    },
    Int {
        name: &'static str,
        description: &'static str,
        value: i32,
        min: i32,
        max: i32,
    },
    Float {
        name: &'static str,
        description: &'static str,
        value: f32,
        min: f32,
        max: f32,
        decimals: u8,
    },
    String {
        name: &'static str,
        description: &'static str,
        value: std::string::String,
        placeholder: &'static str,
    },
    Enum {
        name: &'static str,
        description: &'static str,
        value: usize,
        options: &'static [&'static str],
    },
    Dropdown {
        name: &'static str,
        description: &'static str,
        value: usize,
        options: &'static [&'static str],
    },
}

impl Setting {
    pub fn bool(name: &'static str, description: &'static str, default: bool) -> Self {
        Setting::Bool { name, description, value: default }
    }

    pub fn int(
        name: &'static str,
        description: &'static str,
        default: i32,
        min: i32,
        max: i32,
    ) -> Self {
        Setting::Int { name, description, value: default, min, max }
    }

    pub fn float(
        name: &'static str,
        description: &'static str,
        default: f32,
        min: f32,
        max: f32,
        decimals: u8,
    ) -> Self {
        Setting::Float { name, description, value: default, min, max, decimals }
    }

    pub fn string(
        name: &'static str,
        description: &'static str,
        default: &str,
        placeholder: &'static str,
    ) -> Self {
        Setting::String { name, description, value: default.to_string(), placeholder }
    }

    pub fn enum_setting(
        name: &'static str,
        description: &'static str,
        default: usize,
        options: &'static [&'static str],
    ) -> Self {
        Setting::Enum { name, description, value: default, options }
    }

    pub fn dropdown(
        name: &'static str,
        description: &'static str,
        default: usize,
        options: &'static [&'static str],
    ) -> Self {
        Setting::Dropdown { name, description, value: default, options }
    }

    pub fn name(&self) -> &'static str {
        match self {
            Setting::Bool { name, .. }      => name,
            Setting::Int { name, .. }       => name,
            Setting::Float { name, .. }     => name,
            Setting::String { name, .. }    => name,
            Setting::Enum { name, .. }      => name,
            Setting::Dropdown { name, .. }  => name,
        }
    }

    pub fn description(&self) -> &'static str {
        match self {
            Setting::Bool { description, .. }      => description,
            Setting::Int { description, .. }       => description,
            Setting::Float { description, .. }     => description,
            Setting::String { description, .. }    => description,
            Setting::Enum { description, .. }      => description,
            Setting::Dropdown { description, .. }  => description,
        }
    }

    pub fn get_bool(&self) -> Option<bool> {
        match self {
            Setting::Bool { value, .. } => Some(*value),
            _ => None,
        }
    }

    pub fn get_int(&self) -> Option<i32> {
        match self {
            Setting::Int { value, .. } => Some(*value),
            _ => None,
        }
    }

    pub fn get_float(&self) -> Option<f32> {
        match self {
            Setting::Float { value, .. } => Some(*value),
            _ => None,
        }
    }

    pub fn get_string(&self) -> Option<&str> {
        match self {
            Setting::String { value, .. } => Some(value.as_str()),
            _ => None,
        }
    }

    pub fn get_enum(&self) -> Option<usize> {
        match self {
            Setting::Enum { value, .. }     => Some(*value),
            Setting::Dropdown { value, .. } => Some(*value),
            _ => None,
        }
    }

    pub fn get_enum_str(&self) -> Option<&'static str> {
        match self {
            Setting::Enum { value, options, .. }     => options.get(*value).copied(),
            Setting::Dropdown { value, options, .. } => options.get(*value).copied(),
            _ => None,
        }
    }

    pub fn set_bool(&mut self, new_value: bool) {
        if let Setting::Bool { value, .. } = self {
            *value = new_value;
        }
    }

    pub fn set_int(&mut self, new_value: i32) {
        if let Setting::Int { value, min, max, .. } = self {
            *value = new_value.clamp(*min, *max);
        }
    }

    pub fn set_float(&mut self, new_value: f32) {
        if let Setting::Float { value, min, max, .. } = self {
            *value = new_value.clamp(*min, *max);
        }
    }

    pub fn set_string(&mut self, new_value: String) {
        if let Setting::String { value, .. } = self {
            *value = new_value;
        }
    }

    pub fn set_enum(&mut self, new_value: usize) {
        match self {
            Setting::Enum { value, options, .. } => {
                if new_value < options.len() { *value = new_value; }
            }
            Setting::Dropdown { value, options, .. } => {
                if new_value < options.len() { *value = new_value; }
            }
            _ => {}
        }
    }

    pub fn toggle_bool(&mut self) {
        if let Setting::Bool { value, .. } = self {
            *value = !*value;
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Category {
    Combat,
    Player,
    Movement,
    Render,
    World,
    Misc,
}

impl Category {
    pub const ALL: [Category; 6] = [
        Category::Combat,
        Category::Player,
        Category::Movement,
        Category::Render,
        Category::World,
        Category::Misc,
    ];

    pub fn name(&self) -> &'static str {
        match self {
            Category::Combat   => "Combat",
            Category::Player   => "Player",
            Category::Movement => "Movement",
            Category::Render   => "Render",
            Category::World    => "World",
            Category::Misc     => "Misc",
        }
    }

    pub fn icon(&self) -> &'static str {
        match self {
            Category::Combat   => "combat",
            Category::Player   => "player",
            Category::Movement => "movement",
            Category::Render   => "render",
            Category::World    => "world",
            Category::Misc     => "misc",
        }
    }
}

pub trait Module: Debug + Send + Sync {
    fn name(&self) -> &'static str;
    fn description(&self) -> &'static str { "" }
    fn category(&self) -> Category { Category::Misc }

    fn is_enabled(&self) -> bool;
    fn set_enabled(&mut self, enabled: bool);

    fn toggle(&mut self) {
        let enabled = !self.is_enabled();
        self.set_enabled(enabled);
        if enabled { self.on_enable(); }
        else { self.on_disable(); }
    }

    fn settings(&self) -> &[Setting] { &[] }
    fn settings_mut(&mut self) -> &mut [Setting] { &mut [] }

    fn on_enable(&mut self) {}
    fn on_disable(&mut self) {}

    fn update(&mut self, _mc: &Minecraft) {}
    fn on_tick(&mut self, event: &TickEvent);
    fn on_render3d(&mut self, _event: &Render3dEvent, _r: &mut Render3d) {}
    fn on_render2d(&mut self, _event: &Render2dEvent, _r: &mut Render2d) {}
    fn on_packet_receive(&mut self, _event: &mut PacketReceiveEvent) {}
    fn on_packet_send(&mut self, _event: &mut PacketSendEvent) {}
}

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
        self.register(Fly::new());
        self.register(Esp::new());
        self.register(SculkEsp::new());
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

    pub fn by_category(&self, category: Category) -> Vec<&dyn Module> {
        self.modules.iter()
            .filter(|m| m.category() == category)
            .map(|m| m.as_ref())
            .collect()
    }

    pub fn update_all(&mut self, mc: &Minecraft) {
        for module in &mut self.modules {
            module.update(mc);
        }
    }

    pub fn all(&self) -> &[Box<dyn Module>] { &self.modules }
    pub fn all_mut(&mut self) -> &mut [Box<dyn Module>] { &mut self.modules }

    pub fn toggle_module(&mut self, name: &str) {
        if let Some(module) = self.get_mut(name) {
            module.toggle();
        }
    }
}

impl Default for Modules {
    fn default() -> Self { Self::new() }
}
