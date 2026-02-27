use crate::modules::{Minecraft, Module};
use crate::render::{Render2d, project};
use robusta_jni::bridge;

pub struct Render2dEvent<'a> {
    pub mc:         &'a Minecraft,
    pub tick_delta: f32,
    pub proj:       [f32; 16],
    pub model_view: [f32; 16],
    pub cam_x:      f64,
    pub cam_y:      f64,
    pub cam_z:      f64,
    pub screen_w:   f32,
    pub screen_h:   f32,
}

impl<'a> Render2dEvent<'a> {
    pub fn project(&self, x: f64, y: f64, z: f64) -> Option<(f32, f32)> {
        project(
            x, y, z,
            &self.proj, &self.model_view,
            self.cam_x, self.cam_y, self.cam_z,
            self.screen_w, self.screen_h,
        )
    }

    pub fn dispatch(
        mc: &'a Minecraft,
        tick_delta: f32,
        proj: [f32; 16],
        model_view: [f32; 16],
        cam_x: f64, cam_y: f64, cam_z: f64,
        screen_w: f32,
        screen_h: f32,
        modules: &mut [Box<dyn Module>],
        r: &mut Render2d,
    ) {
        let event = Self {
            mc, tick_delta, proj, model_view,
            cam_x, cam_y, cam_z,
            screen_w, screen_h,
        };
        for module in modules.iter_mut() {
            if module.is_enabled() {
                module.on_render2d(&event, r);
            }
        }
    }
}

fn parse_mat4(data: &[u8]) -> [f32; 16] {
    let mut m = [0.0f32; 16];
    for i in 0..16 {
        let off = i * 4;
        m[i] = f32::from_le_bytes([data[off], data[off + 1], data[off + 2], data[off + 3]]);
    }
    
    m
}

fn parse_f64(data: &[u8], off: usize) -> f64 {
    f64::from_le_bytes(data[off..off + 8].try_into().unwrap())
}

#[bridge]
mod jni {
    use robusta_jni::convert::Signature;
    use robusta_jni::jni::{objects::JObject, JNIEnv};
    use crate::modules::{self, Minecraft};
    use crate::render::{Render2d, pack_render2d};
    use super::{Render2dEvent, parse_mat4, parse_f64};

    #[derive(Signature)]
    #[package(club.pindour.event.render)]
    struct RenderBridge;

    impl RenderBridge {
        pub extern "jni" fn nativeOnRender2d<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
            tick_delta: f32,
            matrices: Box<[u8]>,
            screen_w: i32,
            screen_h: i32,
        ) -> Box<[u8]> {
            if matrices.len() < 152 {
                return Box::new([]);
            }

            let proj = parse_mat4(&matrices[0..64]);
            let model_view = parse_mat4(&matrices[64..128]);
            let cam_x = parse_f64(&matrices, 128);
            let cam_y = parse_f64(&matrices, 136);
            let cam_z = parse_f64(&matrices, 144);

            let mc = Minecraft::new(env, &player, &world, &options);
            let mut cmds = Vec::new();

            if let Some(ref mut mods) = *modules::get_or_init() {
                let mut r = Render2d::new(&mut cmds);
                Render2dEvent::dispatch(
                    &mc, tick_delta,
                    proj, model_view,
                    cam_x, cam_y, cam_z,
                    screen_w as f32, screen_h as f32,
                    mods.all_mut(), &mut r,
                );
            }

            pack_render2d(&cmds)
        }
    }
}
