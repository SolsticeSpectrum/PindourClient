use crate::modules::{Minecraft, Module};
use crate::render::Render3d;
use robusta_jni::bridge;

pub struct Render3dEvent<'a> {
    pub mc:         &'a Minecraft,
    pub tick_delta: f32,
}

impl<'a> Render3dEvent<'a> {
    pub fn new(mc: &'a Minecraft, tick_delta: f32) -> Self {
        Self { mc, tick_delta }
    }

    pub fn dispatch(mc: &'a Minecraft, tick_delta: f32, modules: &mut [Box<dyn Module>], r: &mut Render3d) {
        let event = Self::new(mc, tick_delta);
        for module in modules.iter_mut() {
            if module.is_enabled() {
                module.on_render3d(&event, r);
            }
        }
    }
}

#[bridge]
mod jni {
    use robusta_jni::convert::Signature;
    use robusta_jni::jni::{objects::JObject, JNIEnv};
    use crate::modules::{self, Minecraft};
    use crate::render::{Render3d, pack_render3d};
    use super::Render3dEvent;

    #[derive(Signature)]
    #[package(club.pindour.event.render)]
    struct RenderBridge;

    impl RenderBridge {
        pub extern "jni" fn nativeOnRender3d<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
            tick_delta: f32,
        ) -> Box<[u8]> {
            let mc = Minecraft::new(env, &player, &world, &options);
            let mut cmds = Vec::new();

            if let Some(ref mut mods) = *modules::get_or_init() {
                let mut r = Render3d::new(&mut cmds);
                Render3dEvent::dispatch(&mc, tick_delta, mods.all_mut(), &mut r);
            }

            pack_render3d(&cmds)
        }
    }
}
