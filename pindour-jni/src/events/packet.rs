use super::Cancellable;
use crate::modules::{Minecraft, Module};
use robusta_jni::bridge;

pub struct PacketReceiveEvent<'a> {
    pub mc: &'a Minecraft,
    pub packet_class: &'a str,
    cancelled: bool,
}

impl<'a> PacketReceiveEvent<'a> {
    pub fn new(mc: &'a Minecraft, packet_class: &'a str) -> Self {
        Self { mc, packet_class, cancelled: false }
    }

    pub fn dispatch(mc: &'a Minecraft, packet_class: &'a str, modules: &mut [Box<dyn Module>]) -> bool {
        let mut event = Self::new(mc, packet_class);
        for module in modules.iter_mut().filter(|m| m.is_enabled()) {
            module.on_packet_receive(&mut event);
            if event.cancelled() { return true; }
        }
        
        false
    }
}

impl Cancellable for PacketReceiveEvent<'_> {
    fn cancelled(&self) -> bool { self.cancelled }
    fn set_cancelled(&mut self, cancelled: bool) { self.cancelled = cancelled; }
}

pub struct PacketSendEvent<'a> {
    pub mc: &'a Minecraft,
    pub packet_class: &'a str,
    cancelled: bool,
}

impl<'a> PacketSendEvent<'a> {
    pub fn new(mc: &'a Minecraft, packet_class: &'a str) -> Self {
        Self { mc, packet_class, cancelled: false }
    }

    pub fn dispatch(mc: &'a Minecraft, packet_class: &'a str, modules: &mut [Box<dyn Module>]) -> bool {
        let mut event = Self::new(mc, packet_class);
        for module in modules.iter_mut().filter(|m| m.is_enabled()) {
            module.on_packet_send(&mut event);
            if event.cancelled() { return true; }
        }

        false
    }
}

impl Cancellable for PacketSendEvent<'_> {
    fn cancelled(&self) -> bool { self.cancelled }
    fn set_cancelled(&mut self, cancelled: bool) { self.cancelled = cancelled; }
}

#[bridge]
mod jni {
    use robusta_jni::convert::Signature;
    use robusta_jni::jni::{objects::{JObject, JString}, JNIEnv};
    use crate::modules::{self, Minecraft};
    use super::{PacketReceiveEvent, PacketSendEvent};

    #[derive(Signature)]
    #[package(club.pindour.event.packet)]
    struct PacketBridge;

    impl PacketBridge {
        pub extern "jni" fn nativeOnPacketReceive<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
            packet_class: JString<'env>,
        ) -> bool {
            let class_name: String = env.get_string(packet_class)
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();

            let mc = Minecraft::new(env, &player, &world, &options);

            if let Some(ref mut mods) = *modules::get_or_init() {
                return PacketReceiveEvent::dispatch(&mc, &class_name, mods.all_mut());
            }

            false
        }

        pub extern "jni" fn nativeOnPacketSend<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
            packet_class: JString<'env>,
        ) -> bool {
            let class_name: String = env.get_string(packet_class)
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_default();

            let mc = Minecraft::new(env, &player, &world, &options);

            if let Some(ref mut mods) = *modules::get_or_init() {
                return PacketSendEvent::dispatch(&mc, &class_name, mods.all_mut());
            }

            false
        }
    }
}
