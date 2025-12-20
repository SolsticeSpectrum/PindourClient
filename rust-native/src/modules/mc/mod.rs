//! Minecraft JNI wrappers - direct access to game objects.

mod player;
mod world;
mod input;

pub use player::Player;
pub use world::World;
pub use input::Input;

use jni::JNIEnv;
use jni::objects::JObject;
use jni::sys::{jobject, JNIEnv as RawJNIEnv};

/// Game context passed to modules - provides access to MC objects.
/// Uses raw pointers to avoid JNIEnv lifetime invariance issues.
pub struct Minecraft {
    env_ptr: *mut RawJNIEnv,
    player_ptr: jobject,
    world_ptr: jobject,
    options_ptr: jobject,
}

impl Minecraft {
    pub fn new(
        env: &mut JNIEnv<'_>,
        player: &JObject<'_>,
        world: &JObject<'_>,
        options: &JObject<'_>,
    ) -> Self {
        Self {
            env_ptr: env.get_raw(),
            player_ptr: player.as_raw(),
            world_ptr: world.as_raw(),
            options_ptr: options.as_raw(),
        }
    }

    /// Get a fresh JNIEnv from the raw pointer.
    /// Safety: Only valid during the native call that created this Minecraft.
    fn env(&self) -> JNIEnv<'_> {
        unsafe { JNIEnv::from_raw(self.env_ptr).expect("Invalid JNIEnv pointer") }
    }

    pub fn player(&self) -> Player {
        Player::new(self.env_ptr, self.player_ptr)
    }

    pub fn world(&self) -> World {
        World::new(self.env_ptr, self.world_ptr)
    }

    pub fn input(&self) -> Input {
        Input::new(self.env_ptr, self.options_ptr)
    }
}
