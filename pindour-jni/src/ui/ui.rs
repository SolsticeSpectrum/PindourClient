use robusta_jni::bridge;
use robusta_jni::convert::{Signature, TryIntoJavaValue};
use robusta_jni::jni::{
    errors::Result as JniResult,
    objects::{JObject, JValue},
    JNIEnv,
};

use super::{ClickGui, NvgSurface, RenderCmd, FONT_BYTES};
use crate::ui::theme::{INIT_W, INIT_H};

struct Instance {
    gui:            Box<ClickGui>,
    surface:        Box<NvgSurface>,
    mouse_was_down: bool,
}

impl Signature for RenderCmd {
    const SIG_TYPE: &'static str = "Lclub/pindour/ui/RenderCmd;";
}

impl<'env> TryIntoJavaValue<'env> for RenderCmd {
    type Target = JObject<'env>;

    fn try_into(self, env: &JNIEnv<'env>) -> JniResult<Self::Target> {
        let jtext = env.new_string(self.text)?;
        env.new_object(
            "club/pindour/ui/RenderCmd",
            "(FFFFFFFFFFFFFILjava/lang/String;IIII)V",
            &[
                JValue::Float(self.x),   JValue::Float(self.y),
                JValue::Float(self.w),   JValue::Float(self.h),
                JValue::Float(self.r),   JValue::Float(self.g),
                JValue::Float(self.b),   JValue::Float(self.a),
                JValue::Float(self.rtl), JValue::Float(self.rtr),
                JValue::Float(self.rbl), JValue::Float(self.rbr),
                JValue::Float(self.border_w),
                JValue::Int(self.typ as i32),
                JValue::Object(JObject::from(jtext)),
                JValue::Int(self.font_id as i32),
                JValue::Int(self.font_sz as i32),
                JValue::Int(self.line_h as i32),
                JValue::Int(self.img_id),
            ],
        )
    }
}

#[bridge]
mod jni {
    use super::*;

    #[derive(Signature)]
    #[package(club.pindour.ui)]
    struct UiBridge;

    impl UiBridge {
        pub extern "jni" fn nativeInit(width: i32, height: i32) -> i64 {
            let pw = INIT_W.min(width);
            let ph = INIT_H.min(height);
            let px = ((width  - pw) / 2).max(0);
            let py = ((height - ph) / 2).max(0);

            let gui     = ClickGui::new(px, py, pw, ph);
            let surface = Box::new(NvgSurface::new(width as f32, height as f32));

            Box::into_raw(Box::new(Instance {
                gui,
                surface,
                mouse_was_down: false,
            })) as i64
        }

        pub extern "jni" fn nativeRenderAndGetCommands(
            inst: i64,
            width: i32,
            height: i32,
            mouse_x: f32,
            mouse_y: f32,
            mouse_down: bool,
            scroll_y: f32,
            _delta_time: f32,
        ) -> Vec<RenderCmd> {
            let inst = unsafe { &mut *(inst as *mut Instance) };

            inst.surface.screen_w = width as f32;
            inst.surface.screen_h = height as f32;

            let mx = mouse_x as i32;
            let my = mouse_y as i32;
            let pressed = mouse_down && !inst.mouse_was_down;

            // Drag / resize (no module access needed)
            inst.gui.handle_mouse(mx, my, mouse_down, inst.mouse_was_down, width, height);

            // Click (press edge) — needs module access for toggle/settings
            if pressed {
                let mut modules_guard = crate::modules::get_or_init();
                if let Some(ref mut modules) = *modules_guard {
                    inst.gui.handle_click(mx, my, modules.all_mut());
                }
                drop(modules_guard);
            }

            // Slider drag (held)
            if mouse_down {
                let mut modules_guard = crate::modules::get_or_init();
                if let Some(ref mut modules) = *modules_guard {
                    inst.gui.handle_slider_drag(mx, modules.all_mut());
                }
                drop(modules_guard);
            }

            // Scroll
            if scroll_y != 0.0 {
                let modules_guard = crate::modules::get_or_init();
                if let Some(ref modules) = *modules_guard {
                    inst.gui.handle_scroll(mx, scroll_y as i32, modules.all());
                }
                drop(modules_guard);
            }

            inst.mouse_was_down = mouse_down;

            // Render
            inst.surface.begin_frame();
            {
                let mut modules_guard = crate::modules::get_or_init();
                if let Some(ref mut modules) = *modules_guard {
                    inst.gui.paint_nvg(&mut inst.surface, modules.all_mut(), mx, my);
                }
                drop(modules_guard);
            }

            inst.surface.cmds.clone()
        }

        pub extern "jni" fn nativeGetCursorType(inst: i64, mouse_x: f32, mouse_y: f32) -> i32 {
            let inst = unsafe { &*(inst as *const Instance) };
            inst.gui.cursor_type(mouse_x as i32, mouse_y as i32)
        }

        pub extern "jni" fn nativeDestroy(inst: i64) {
            unsafe { drop(Box::from_raw(inst as *mut Instance)); }
        }

        pub extern "jni" fn nativeGetFontData() -> Box<[u8]> {
            FONT_BYTES.to_vec().into_boxed_slice()
        }

        pub extern "jni" fn nativeGetImageCount() -> i32 {
            6
        }

        pub extern "jni" fn nativeGetImageData(img_id: i32) -> Box<[u8]> {
            let data: &[u8] = match img_id {
                1 => include_bytes!("../../assets/icons/combat.svg"),
                2 => include_bytes!("../../assets/icons/player.svg"),
                3 => include_bytes!("../../assets/icons/movement.svg"),
                4 => include_bytes!("../../assets/icons/render.svg"),
                5 => include_bytes!("../../assets/icons/world.svg"),
                6 => include_bytes!("../../assets/icons/misc.svg"),
                _ => &[],
            };
            data.to_vec().into_boxed_slice()
        }
    }
}
