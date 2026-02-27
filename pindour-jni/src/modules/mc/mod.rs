mod player;
mod world;
mod input;
mod chunk;

pub use input::Input;
pub use player::Player;
pub use world::{World, EntityData};
pub use chunk::Chunk;

use robusta_jni::jni::{JNIEnv, objects::JObject, sys::jobject};

pub struct Minecraft {
    env:         JNIEnv<'static>,
    player_ptr:  jobject,
    world_ptr:   jobject,
    options_ptr: jobject,
}

impl Minecraft {
    pub fn new(
        env: &JNIEnv,
        player: &JObject,
        world: &JObject,
        options: &JObject,
    ) -> Self {
        let env_static: JNIEnv<'static> = unsafe { std::mem::transmute_copy(env) };
        Self {
            env:         env_static,
            player_ptr:  player.into_inner(),
            world_ptr:   world.into_inner(),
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
