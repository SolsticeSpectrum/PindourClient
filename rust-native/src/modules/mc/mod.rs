//! Minecraft JNI wrappers - direct access to game objects.

mod player;
mod world;
mod input;

pub use player::Player;
pub use world::World;
pub use input::Input;

use robusta_jni::jni::JNIEnv;
use robusta_jni::jni::objects::JObject;
use robusta_jni::jni::sys::jobject;

/// Game context passed to modules - provides access to MC objects.
pub struct Minecraft {
    env: JNIEnv<'static>,
    player_ptr: jobject,
    world_ptr: jobject,
    options_ptr: jobject,
}

impl Minecraft {
    /// Create from robusta_jni JNIEnv and JObjects
    /// Safety: Only valid during the native call
    pub fn new(
        env: &JNIEnv,
        player: &JObject,
        world: &JObject,
        options: &JObject,
    ) -> Self {
        // Transmute to 'static - safe because we only use during this call
        let env_static: JNIEnv<'static> = unsafe { std::mem::transmute_copy(env) };
        Self {
            env: env_static,
            player_ptr: player.into_inner(),
            world_ptr: world.into_inner(),
            options_ptr: options.into_inner(),
        }
    }

    pub fn player(&self) -> Player<'_> {
        Player::new(&self.env, self.player_ptr)
    }

    pub fn world(&self) -> World<'_> {
        World::new(&self.env, self.world_ptr)
    }

    pub fn input(&self) -> Input<'_> {
        Input::new(&self.env, self.options_ptr)
    }
}
