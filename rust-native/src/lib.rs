mod ui;

use clay_layout::{Clay, id::Id, math::{Dimensions, Vector2}};
use robusta_jni::bridge;
use robusta_jni::convert::{Signature, TryIntoJavaValue};
use robusta_jni::jni::{JNIEnv, errors::Result as JniResult, objects::{JObject, JValue}};
use ui::{TextMeasureState, UiState};

struct Instance {
    clay: Clay,
    ui_state: UiState,
}

#[derive(Clone)]
struct RenderCmd {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    r: f32,
    g: f32,
    b: f32,
    a: f32,
    rtl: f32,
    rtr: f32,
    rbl: f32,
    rbr: f32,
    bl: f32,
    br: f32,
    bt: f32,
    bb: f32,
    cmd_type: u8,
    text: String,
    font_id: u16,
    font_size: u16,
    letter_spacing: u16,
    line_height: u16,
    image_id: i32,
}

impl Signature for RenderCmd {
    const SIG_TYPE: &'static str = "Lcom/claymod/ClayRenderCmd;";
}

impl<'env> TryIntoJavaValue<'env> for RenderCmd {
    type Target = JObject<'env>;

    fn try_into(self, env: &JNIEnv<'env>) -> JniResult<Self::Target> {
        let jtext = env.new_string(self.text)?;
        let obj = env.new_object(
            "com/claymod/ClayRenderCmd",
            "(FFFFFFFFFFFFFFFFILjava/lang/String;IIIII)V",
            &[
                JValue::Float(self.x),
                JValue::Float(self.y),
                JValue::Float(self.w),
                JValue::Float(self.h),
                JValue::Float(self.r),
                JValue::Float(self.g),
                JValue::Float(self.b),
                JValue::Float(self.a),
                JValue::Float(self.rtl),
                JValue::Float(self.rtr),
                JValue::Float(self.rbl),
                JValue::Float(self.rbr),
                JValue::Float(self.bl),
                JValue::Float(self.br),
                JValue::Float(self.bt),
                JValue::Float(self.bb),
                JValue::Int(self.cmd_type as i32),
                JValue::Object(JObject::from(jtext)),
                JValue::Int(self.font_id as i32),
                JValue::Int(self.font_size as i32),
                JValue::Int(self.letter_spacing as i32),
                JValue::Int(self.line_height as i32),
                JValue::Int(self.image_id),
            ],
        )?;

        Ok(obj)
    }
}

#[bridge]
mod jni {
    use super::*;

    #[derive(Signature)]
    #[package(com.claymod)]
    struct ClayRenderer;

    impl ClayRenderer {
        pub extern "jni" fn nativeInit(width: i32, height: i32) -> i64 {
            let mut clay = Clay::new(Dimensions::new(width as f32, height as f32));
            let measure_state = TextMeasureState::new();
            clay.set_measure_text_function_user_data(measure_state, |text, config, state| {
                state.measurer.measure(text, config)
            });
            let ui_state = UiState::default();
            Box::into_raw(Box::new(Instance { clay, ui_state })) as i64
        }

        pub extern "jni" fn nativeRenderAndGetCommands(
            instance_ptr: i64,
            width: i32,
            height: i32,
            mouse_x: f32,
            mouse_y: f32,
            mouse_down: bool,
            scroll_x: f32,
            scroll_y: f32,
            delta_time: f32,
        ) -> Vec<RenderCmd> {
            let inst = unsafe { &mut *(instance_ptr as *mut Instance) };
            inst.ui_state.mouse_down_prev = inst.ui_state.mouse_down;
            inst.ui_state.mouse_down = mouse_down;

            inst.clay.set_layout_dimensions(Dimensions::new(width as f32, height as f32));
            inst.clay.pointer_state(Vector2::new(mouse_x, mouse_y), mouse_down);
            inst.clay.update_scroll_containers(true, Vector2::new(scroll_x, scroll_y), delta_time);

            let render_cmds = {
                let mut clay = inst.clay.begin::<ui::ImageAsset, ()>();
                ui::build_ui(&mut clay, &mut inst.ui_state);
                clay.end()
                    .map(|cmd| {
                        let mut text = String::new();
                        let mut font_id = 0;
                        let mut font_size = 0;
                        let mut letter_spacing = 0;
                        let mut line_height = 0;
                        let mut image_id = 0;

                        let (cmd_type, color, corner_radii, border_widths) = match &cmd.config {
                            clay_layout::render_commands::RenderCommandConfig::Rectangle(rect) => {
                                (1u8, rect.color, rect.corner_radii.clone(), (0., 0., 0., 0.))
                            }
                            clay_layout::render_commands::RenderCommandConfig::Border(border) => {
                                (2u8, border.color, border.corner_radii.clone(),
                                 (border.width.left as f32, border.width.right as f32, border.width.top as f32, border.width.bottom as f32))
                            }
                            clay_layout::render_commands::RenderCommandConfig::Text(text_cfg) => {
                                text = text_cfg.text.to_string();
                                font_id = text_cfg.font_id;
                                font_size = text_cfg.font_size;
                                letter_spacing = text_cfg.letter_spacing;
                                line_height = text_cfg.line_height;
                                (6u8, text_cfg.color, clay_layout::render_commands::CornerRadii { top_left: 0., top_right: 0., bottom_left: 0., bottom_right: 0. }, (0., 0., 0., 0.))
                            }
                            clay_layout::render_commands::RenderCommandConfig::Image(image) => {
                                image_id = image.data.id;
                                (3u8, image.background_color, image.corner_radii.clone(), (0., 0., 0., 0.))
                            }
                            clay_layout::render_commands::RenderCommandConfig::ScissorStart() => {
                                (4u8, clay_layout::Color::rgb(0., 0., 0.),
                                 clay_layout::render_commands::CornerRadii { top_left: 0., top_right: 0., bottom_left: 0., bottom_right: 0. },
                                 (0., 0., 0., 0.))
                            }
                            clay_layout::render_commands::RenderCommandConfig::ScissorEnd() => {
                                (5u8, clay_layout::Color::rgb(0., 0., 0.),
                                 clay_layout::render_commands::CornerRadii { top_left: 0., top_right: 0., bottom_left: 0., bottom_right: 0. },
                                 (0., 0., 0., 0.))
                            }
                            _ => (0u8, clay_layout::Color::rgb(0., 0., 0.),
                                  clay_layout::render_commands::CornerRadii { top_left: 0., top_right: 0., bottom_left: 0., bottom_right: 0. },
                                  (0., 0., 0., 0.))
                        };

                        RenderCmd {
                            x: cmd.bounding_box.x,
                            y: cmd.bounding_box.y,
                            w: cmd.bounding_box.width,
                            h: cmd.bounding_box.height,
                            cmd_type,
                            r: color.r / 255.0,
                            g: color.g / 255.0,
                            b: color.b / 255.0,
                            a: color.a / 255.0,
                            rtl: corner_radii.top_left,
                            rtr: corner_radii.top_right,
                            rbl: corner_radii.bottom_left,
                            rbr: corner_radii.bottom_right,
                            bl: border_widths.0,
                            br: border_widths.1,
                            bt: border_widths.2,
                            bb: border_widths.3,
                            text,
                            font_id,
                            font_size,
                            letter_spacing,
                            line_height,
                            image_id,
                        }
                    })
                    .collect::<Vec<RenderCmd>>()
            };

            if let Some(scroll_id) = inst.ui_state.scroll_container_id {
                let id = Id { id: scroll_id };
                if let Some(scroll_data) = inst.clay.scroll_container_data(id) {
                    let offset = unsafe { *scroll_data.scrollPosition };
                    inst.ui_state.scroll_metrics.active = true;
                    inst.ui_state.scroll_metrics.offset_y = offset.y;
                    inst.ui_state.scroll_metrics.content_height = scroll_data.contentDimensions.height;
                } else {
                    inst.ui_state.scroll_metrics.active = false;
                }

                if let Some(container) = inst.clay.bounding_box(id) {
                    inst.ui_state.scroll_metrics.container = container;
                }
            } else {
                inst.ui_state.scroll_metrics.active = false;
            }

            render_cmds
        }

        pub extern "jni" fn nativeDestroy(instance_ptr: i64) {
            let _ = unsafe { Box::from_raw(instance_ptr as *mut Instance) };
        }
    }
}
