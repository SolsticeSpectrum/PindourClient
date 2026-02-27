use crate::modules::{Minecraft, Module};
use robusta_jni::bridge;

pub struct TickEvent<'a> {
    pub mc: &'a Minecraft,
}

impl<'a> TickEvent<'a> {
    pub fn new(mc: &'a Minecraft) -> Self {
        Self { mc }
    }

    pub fn dispatch(mc: &'a Minecraft, modules: &mut [Box<dyn Module>]) {
        let event = Self::new(mc);
        for module in modules.iter_mut() {
            if module.is_enabled() {
                module.on_tick(&event);
            }
        }
    }
}

#[bridge]
mod jni {
    use robusta_jni::convert::Signature;
    use robusta_jni::jni::{objects::JObject, JNIEnv};
    use crate::modules::{self, Minecraft};
    use super::TickEvent;

    #[derive(Signature)]
    #[package(club.pindour.event.world)]
    struct TickBridge;

    impl TickBridge {
        pub extern "jni" fn nativeOnTick<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
        ) {
            let mc = Minecraft::new(env, &player, &world, &options);

            if let Some(ref mut mods) = *modules::get_or_init() {
                mods.update_all(&mc);
                TickEvent::dispatch(&mc, mods.all_mut());
            }
        }
    }
}
