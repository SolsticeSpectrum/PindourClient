mod ui;
pub mod modules;

use clay_layout::{
    id::Id,
    math::{Dimensions, Vector2},
    Clay,
};
use robusta_jni::bridge;
use robusta_jni::convert::{Signature, TryIntoJavaValue};
use robusta_jni::jni::{
    errors::Result as JniResult,
    objects::{JObject, JValue},
    JNIEnv,
};

use std::sync::Mutex;

use modules::{Minecraft, Modules, Render3Cmd, Render3d};
use ui::{TextMeasureState, UiState};

static MODULES: Mutex<Option<Modules>> = Mutex::new(None);

fn get_or_init_modules() -> std::sync::MutexGuard<'static, Option<Modules>> {
    let mut guard = MODULES.lock().unwrap();
    if guard.is_none() {
        *guard = Some(Modules::new());
    }

    guard
}

struct Instance {
    clay:     Clay,
    ui_state: UiState,
}

#[derive(Clone)]
struct RenderCmd {
    x:        f32,
    y:        f32,
    w:        f32,
    h:        f32,
    r:        f32,
    g:        f32,
    b:        f32,
    a:        f32,
    rtl:      f32,
    rtr:      f32,
    rbl:      f32,
    rbr:      f32,
    border_w: f32,
    typ:      u8,
    text:     String,
    font_id:  u16,
    font_sz:  u16,
    line_h:   u16,
    img_id:   i32,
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

impl Signature for Render3Cmd {
    const SIG_TYPE: &'static str = "Lclub/pindour/render/RenderCmd3d;";
}

impl<'env> TryIntoJavaValue<'env> for Render3Cmd {
    type Target = JObject<'env>;

    fn try_into(self, env: &JNIEnv<'env>) -> JniResult<Self::Target> {
        env.new_object(
            "club/pindour/render/RenderCmd3d",
            "(IFFFFFFIIIIZ)V",
            &[
                JValue::Int(self.typ as i32),
                JValue::Float(self.x1), JValue::Float(self.y1), JValue::Float(self.z1),
                JValue::Float(self.x2), JValue::Float(self.y2), JValue::Float(self.z2),
                JValue::Int(self.r as i32), JValue::Int(self.g as i32),
                JValue::Int(self.b as i32), JValue::Int(self.a as i32),
                JValue::Bool(self.depth.into()),
            ],
        )
    }
}

fn convert_commands<'a>(
    cmds: impl Iterator<Item = clay_layout::render_commands::RenderCommand<'a, ui::ImageAsset, ()>>,
) -> Vec<RenderCmd> {
    use clay_layout::render_commands::{CornerRadii, RenderCommandConfig};

    cmds.map(|cmd| {
        let mut text    = String::new();
        let mut font_id = 0u16;
        let mut font_sz = 0u16;
        let mut line_h  = 0u16;
        let mut img_id  = 0i32;

        let zero_radii = CornerRadii {
            top_left:     0.0,
            top_right:    0.0,
            bottom_left:  0.0,
            bottom_right: 0.0,
        };

        let (typ, color, radii, border_w) = match &cmd.config {
            RenderCommandConfig::Rectangle(r) => (1, r.color, r.corner_radii.clone(), 0.0),
            RenderCommandConfig::Border(b) => {
                let max_border = (b.width.left as f32)
                    .max(b.width.right as f32)
                    .max(b.width.top as f32)
                    .max(b.width.bottom as f32);
                (2, b.color, b.corner_radii.clone(), max_border)
            }

            RenderCommandConfig::Text(t) => {
                text    = t.text.to_string();
                font_id = t.font_id;
                font_sz = t.font_size;
                line_h  = t.line_height;
                (6, t.color, zero_radii.clone(), 0.0)
            }

            RenderCommandConfig::Image(i) => {
                img_id = i.data.id;
                (3, i.background_color, i.corner_radii.clone(), 0.0)
            }

            RenderCommandConfig::ScissorStart() => (
                4,
                clay_layout::Color::rgb(0.0, 0.0, 0.0),
                zero_radii.clone(),
                0.0,
            ),
            RenderCommandConfig::ScissorEnd() => (
                5,
                clay_layout::Color::rgb(0.0, 0.0, 0.0),
                zero_radii.clone(),
                0.0,
            ),
            _ => (
                0,
                clay_layout::Color::rgb(0.0, 0.0, 0.0),
                zero_radii,
                0.0,
            ),
        };

        RenderCmd {
            x:        cmd.bounding_box.x,
            y:        cmd.bounding_box.y,
            w:        cmd.bounding_box.width,
            h:        cmd.bounding_box.height,
            r:        color.r / 255.0,
            g:        color.g / 255.0,
            b:        color.b / 255.0,
            a:        color.a / 255.0,
            rtl:      radii.top_left,
            rtr:      radii.top_right,
            rbl:      radii.bottom_left,
            rbr:      radii.bottom_right,
            border_w,
            typ,
            text,
            font_id,
            font_sz,
            line_h,
            img_id,
        }
    }).collect()
}

#[bridge]
mod jni {
    use super::*;

    #[derive(Signature)]
    #[package(club.pindour.ui.bridge)]
    struct NativeBridge;

    impl NativeBridge {
        pub extern "jni" fn nativeInit(width: i32, height: i32) -> i64 {
            let mut clay = Clay::new(Dimensions::new(width as f32, height as f32));
            let measure_state = TextMeasureState::new();
            clay.set_measure_text_function_user_data(measure_state, |text, config, state| {
                state.measurer.measure(text, config)
            });

            Box::into_raw(Box::new(Instance { clay, ui_state: UiState::default() })) as i64
        }

        pub extern "jni" fn nativeRenderAndGetCommands(
            inst: i64,
            width: i32,
            height: i32,
            mouse_x: f32,
            mouse_y: f32,
            mouse_down: bool,
            scroll_y: f32,
            delta_time: f32,
        ) -> Vec<RenderCmd> {
            let inst = unsafe { &mut *(inst as *mut Instance) };
            let screen_w = width as f32;
            let screen_h = height as f32;

            use ui::sizing::*;
            let scale = (screen_w / BASE_WIDTH).min(screen_h / BASE_HEIGHT).min(1.0);
            let min_w = (MIN_WIDTH_RATIO * scale).clamp(MIN_WIDTH_ABS, screen_w);
            let min_h = (MIN_HEIGHT_RATIO * scale).clamp(MIN_HEIGHT_ABS, screen_h);

            inst.ui_state.update_input(mouse_x, mouse_y, mouse_down);
            inst.ui_state.init_window(screen_w, screen_h, min_w, min_h);
            inst.ui_state.release_interaction();

            let interacting = inst.ui_state.detect_interaction(|id_opt| {
                id_opt.map(|id| inst.clay.pointer_over(Id { id })).unwrap_or(false)
            });

            inst.ui_state.process_drag();
            inst.ui_state.process_resize(min_w, min_h, screen_w, screen_h);
            inst.ui_state.clamp_to_screen(min_w, min_h, screen_w, screen_h);
            inst.ui_state.update_scales();

            let scroll = &mut inst.ui_state.scroll;
            if mouse_down && !scroll.drag && !interacting {
                if let (Some(handle_id), Some(scroll_id)) = (scroll.handle_id, scroll.cont_id) {
                    if inst.clay.pointer_over(Id { id: handle_id }) {
                        if let Some(data) = inst.clay.scroll_container_data(Id { id: scroll_id }) {
                            scroll.drag_pos   = inst.ui_state.mouse;
                            scroll.scroll_pos = unsafe { (*data.scrollPosition).into() };
                            scroll.drag       = true;
                        }
                    }
                }
            }

            if scroll.drag {
                if let Some(scroll_id) = scroll.cont_id {
                    if let Some(data) = inst.clay.scroll_container_data(Id { id: scroll_id }) {
                        let ratio = data.contentDimensions.height
                                  / data.scrollContainerDimensions.height;
                        unsafe {
                            (*data.scrollPosition).y = scroll.scroll_pos.y
                                + (scroll.drag_pos.y - inst.ui_state.mouse.y) * ratio;
                        }
                    }
                }
            }

            inst.clay.set_layout_dimensions(Dimensions::new(screen_w, screen_h));
            inst.clay.pointer_state(
                inst.ui_state.mouse,
                mouse_down && !inst.ui_state.scroll.drag && !interacting,
            );
            inst.clay.update_scroll_containers(true, Vector2::new(0.0, scroll_y), delta_time);

            let render_cmds = {
                let mut clay = inst.clay.begin::<ui::ImageAsset, ()>();

                let mut modules_guard = get_or_init_modules();
                if let Some(ref mut modules) = *modules_guard {
                    ui::build_ui_with_modules(&mut clay, &mut inst.ui_state, modules.all_mut());
                } else {
                    ui::build_ui(&mut clay, &mut inst.ui_state);
                }
                drop(modules_guard);

                convert_commands(clay.end())
            };

            if let Some(scroll_id) = inst.ui_state.scroll.cont_id {
                if let Some(data) = inst.clay.scroll_container_data(Id { id: scroll_id }) {
                    let offset = unsafe { *data.scrollPosition };
                    inst.ui_state.scroll.off_y     = offset.y;
                    inst.ui_state.scroll.content_h = data.contentDimensions.height;
                    inst.ui_state.scroll.view_h    = data.scrollContainerDimensions.height;
                }
            }

            render_cmds
        }

        pub extern "jni" fn nativeDestroy(inst: i64) {
            let _ = unsafe { Box::from_raw(inst as *mut Instance) };
        }

        pub extern "jni" fn nativeGetFontData() -> Box<[u8]> {
            ui::FONT_BYTES.to_vec().into_boxed_slice()
        }

        pub extern "jni" fn nativeGetImageCount() -> i32 {
            6
        }

        pub extern "jni" fn nativeGetImageData(img_id: i32) -> Box<[u8]> {
            let svg: &[u8] = match img_id {
                1 => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/combat.svg")),
                2 => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/player.svg")),
                3 => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/movement.svg")),
                4 => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/render.svg")),
                5 => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/world.svg")),
                6 => include_bytes!(concat!(env!("CARGO_MANIFEST_DIR"), "/assets/icons/misc.svg")),
                _ => return Box::new([]),
            };
            svg.to_vec().into_boxed_slice()
        }
    }

    #[derive(Signature)]
    #[package(club.pindour.event)]
    struct EventBridge;

    impl EventBridge {
        pub extern "jni" fn nativeOnTick<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
        ) {
            let mc = Minecraft::new(env, &player, &world, &options);

            if let Some(ref mut modules) = *get_or_init_modules() {
                modules.on_tick(&mc);
            }
        }

        pub extern "jni" fn nativeOnRender3d<'env>(
            env: &JNIEnv<'env>,
            player: JObject<'env>,
            world: JObject<'env>,
            options: JObject<'env>,
            _tick_delta: f32,
        ) -> Vec<Render3Cmd> {
            let mc = Minecraft::new(env, &player, &world, &options);
            let mut cmds = Vec::new();

            if let Some(ref mut modules) = *get_or_init_modules() {
                let mut r = Render3d::new(&mut cmds);
                modules.on_render3d(&mc, &mut r);
            }

            cmds
        }
    }

}
