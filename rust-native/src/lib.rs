mod ui;

use clay_layout::{Clay, id::Id, math::{Dimensions, Vector2}};
use robusta_jni::bridge;
use robusta_jni::convert::{Signature, TryIntoJavaValue};
use robusta_jni::jni::{JNIEnv, errors::Result as JniResult, objects::{JObject, JValue}};
use ui::{ResizeMode, TextMeasureState, UiState};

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
            let screen_scale_w = (width as f32 / 640.0).min(1.0);
            let screen_scale_h = (height as f32 / 480.0).min(1.0);
            let screen_w = width as f32;
            let screen_h = height as f32;
            let min_w = (520.0 * screen_scale_w).max(240.0).min(screen_w.max(1.0));
            let min_h = (360.0 * screen_scale_h).max(200.0).min(screen_h.max(1.0));

            if !inst.ui_state.window_initialized {
                let margin = (24.0 * screen_scale_w.min(screen_scale_h)).max(8.0);
                let mut w = screen_w - margin * 2.0;
                let mut h = screen_h - margin * 2.0;
                if w < min_w {
                    w = min_w;
                }
                if h < min_h {
                    h = min_h;
                }
                if w > screen_w {
                    w = screen_w;
                }
                if h > screen_h {
                    h = screen_h;
                }
                inst.ui_state.window_size = Vector2::new(w, h);
                inst.ui_state.window_pos = Vector2::new((screen_w - w) * 0.5, (screen_h - h) * 0.5);
                inst.ui_state.window_initialized = true;
            }

            inst.ui_state.mouse_down_prev = inst.ui_state.mouse_down;
            inst.ui_state.mouse_down = mouse_down;
            inst.ui_state.mouse_pos = Vector2::new(mouse_x, mouse_y);

            inst.clay.set_layout_dimensions(Dimensions::new(width as f32, height as f32));

            if !mouse_down {
                inst.ui_state.scrollbar_dragging = false;
                inst.ui_state.window_dragging = false;
                inst.ui_state.window_resize_mode = ResizeMode::None;
            }

            let mut drag_or_resize =
                inst.ui_state.window_dragging || inst.ui_state.window_resize_mode != ResizeMode::None;

            if mouse_down && !drag_or_resize {
                let mut start_resize = |mode: ResizeMode| {
                    inst.ui_state.window_resize_mode = mode;
                    inst.ui_state.window_resize_origin_pos = inst.ui_state.window_pos;
                    inst.ui_state.window_resize_origin_size = inst.ui_state.window_size;
                    inst.ui_state.window_resize_origin_mouse = inst.ui_state.mouse_pos;
                    drag_or_resize = true;
                };

                let over = |id_opt: Option<clay_layout::bindings::Clay_ElementId>, clay: &Clay| {
                    id_opt.map(|id| clay.pointer_over(Id { id })).unwrap_or(false)
                };

                if over(inst.ui_state.window_resize_tl_id, &inst.clay) {
                    start_resize(ResizeMode::TopLeft);
                } else if over(inst.ui_state.window_resize_tr_id, &inst.clay) {
                    start_resize(ResizeMode::TopRight);
                } else if over(inst.ui_state.window_resize_bl_id, &inst.clay) {
                    start_resize(ResizeMode::BottomLeft);
                } else if over(inst.ui_state.window_resize_br_id, &inst.clay) {
                    start_resize(ResizeMode::BottomRight);
                } else if over(inst.ui_state.window_resize_left_id, &inst.clay) {
                    start_resize(ResizeMode::Left);
                } else if over(inst.ui_state.window_resize_right_id, &inst.clay) {
                    start_resize(ResizeMode::Right);
                } else if over(inst.ui_state.window_resize_top_id, &inst.clay) {
                    start_resize(ResizeMode::Top);
                } else if over(inst.ui_state.window_resize_bottom_id, &inst.clay) {
                    start_resize(ResizeMode::Bottom);
                } else if over(inst.ui_state.window_title_id, &inst.clay) {
                    inst.ui_state.window_dragging = true;
                    inst.ui_state.window_drag_origin = inst.ui_state.mouse_pos;
                    inst.ui_state.window_pos_origin = inst.ui_state.window_pos;
                    drag_or_resize = true;
                }
            }

            if inst.ui_state.window_dragging {
                let dx = inst.ui_state.mouse_pos.x - inst.ui_state.window_drag_origin.x;
                let dy = inst.ui_state.mouse_pos.y - inst.ui_state.window_drag_origin.y;
                inst.ui_state.window_pos = Vector2::new(
                    inst.ui_state.window_pos_origin.x + dx,
                    inst.ui_state.window_pos_origin.y + dy,
                );
            }

            if inst.ui_state.window_resize_mode != ResizeMode::None {
                let delta = Vector2::new(
                    inst.ui_state.mouse_pos.x - inst.ui_state.window_resize_origin_mouse.x,
                    inst.ui_state.mouse_pos.y - inst.ui_state.window_resize_origin_mouse.y,
                );
                let mut pos = inst.ui_state.window_resize_origin_pos;
                let mut size = inst.ui_state.window_resize_origin_size;

                match inst.ui_state.window_resize_mode {
                    ResizeMode::Left | ResizeMode::TopLeft | ResizeMode::BottomLeft => {
                        let new_w = size.x - delta.x;
                        let mut next_w = new_w.max(min_w);
                        let mut next_x = pos.x + (size.x - next_w);
                        if next_x < 0.0 {
                            next_x = 0.0;
                            next_w = pos.x + size.x;
                        }
                        pos.x = next_x;
                        size.x = next_w;
                    }
                    _ => {}
                }

                match inst.ui_state.window_resize_mode {
                    ResizeMode::Right | ResizeMode::TopRight | ResizeMode::BottomRight => {
                        let mut next_w = (size.x + delta.x).max(min_w);
                        let max_w = (screen_w - pos.x).max(min_w);
                        if next_w > max_w {
                            next_w = max_w;
                        }
                        size.x = next_w;
                    }
                    _ => {}
                }

                match inst.ui_state.window_resize_mode {
                    ResizeMode::Top | ResizeMode::TopLeft | ResizeMode::TopRight => {
                        let new_h = size.y - delta.y;
                        let mut next_h = new_h.max(min_h);
                        let mut next_y = pos.y + (size.y - next_h);
                        if next_y < 0.0 {
                            next_y = 0.0;
                            next_h = pos.y + size.y;
                        }
                        pos.y = next_y;
                        size.y = next_h;
                    }
                    _ => {}
                }

                match inst.ui_state.window_resize_mode {
                    ResizeMode::Bottom | ResizeMode::BottomLeft | ResizeMode::BottomRight => {
                        let mut next_h = (size.y + delta.y).max(min_h);
                        let max_h = (screen_h - pos.y).max(min_h);
                        if next_h > max_h {
                            next_h = max_h;
                        }
                        size.y = next_h;
                    }
                    _ => {}
                }

                inst.ui_state.window_pos = pos;
                inst.ui_state.window_size = size;
            }

            if inst.ui_state.window_size.x > screen_w {
                inst.ui_state.window_size.x = screen_w;
            }
            if inst.ui_state.window_size.y > screen_h {
                inst.ui_state.window_size.y = screen_h;
            }
            if inst.ui_state.window_size.x < min_w {
                inst.ui_state.window_size.x = min_w.min(screen_w);
            }
            if inst.ui_state.window_size.y < min_h {
                inst.ui_state.window_size.y = min_h.min(screen_h);
            }
            if inst.ui_state.window_pos.x < 0.0 {
                inst.ui_state.window_pos.x = 0.0;
            }
            if inst.ui_state.window_pos.y < 0.0 {
                inst.ui_state.window_pos.y = 0.0;
            }
            if inst.ui_state.window_pos.x + inst.ui_state.window_size.x > screen_w {
                inst.ui_state.window_pos.x = (screen_w - inst.ui_state.window_size.x).max(0.0);
            }
            if inst.ui_state.window_pos.y + inst.ui_state.window_size.y > screen_h {
                inst.ui_state.window_pos.y = (screen_h - inst.ui_state.window_size.y).max(0.0);
            }

            // Fluid scaling inspired by CSS clamp()
            // Uses the diagonal/area to create a single "size" metric
            // This way both axes contribute but neither dominates
            let w = inst.ui_state.window_size.x;
            let h = inst.ui_state.window_size.y;

            // Container scales: independent per axis
            let content_scale_w = (w / 640.0).clamp(0.5, 1.0);
            let content_scale_h = (h / 480.0).clamp(0.5, 1.0);
            inst.ui_state.layout_scale_x = content_scale_w;
            inst.ui_state.layout_scale_y = content_scale_h;

            // For text/icons: use diagonal as a unified metric
            // This creates smooth scaling that responds to overall window size
            // not just one axis, reducing jarring changes during single-axis resize
            let diagonal = (w * w + h * h).sqrt();
            let ref_diagonal = (640.0_f32 * 640.0 + 480.0 * 480.0).sqrt(); // ~800
            let unified_scale = (diagonal / ref_diagonal).clamp(0.7, 1.0);

            inst.ui_state.layout_scale_text = unified_scale;
            inst.ui_state.layout_scale_square = unified_scale;

            if mouse_down && !inst.ui_state.scrollbar_dragging && !drag_or_resize {
                if let Some(handle_id) = inst.ui_state.scroll_handle_id {
                    let id = Id { id: handle_id };
                    if inst.clay.pointer_over(id) {
                        if let Some(scroll_id) = inst.ui_state.scroll_container_id {
                            let scroll_id = Id { id: scroll_id };
                            if let Some(scroll_data) = inst.clay.scroll_container_data(scroll_id) {
                                inst.ui_state.scrollbar_click_origin = inst.ui_state.mouse_pos;
                                inst.ui_state.scrollbar_pos_origin =
                                    unsafe { (*scroll_data.scrollPosition).into() };
                                inst.ui_state.scrollbar_dragging = true;
                            }
                        }
                    }
                }
            }

            if inst.ui_state.scrollbar_dragging {
                if let Some(scroll_id) = inst.ui_state.scroll_container_id {
                    let scroll_id = Id { id: scroll_id };
                    if let Some(scroll_data) = inst.clay.scroll_container_data(scroll_id) {
                        if scroll_data.contentDimensions.height > 0.0 {
                            let ratio_y =
                                scroll_data.contentDimensions.height / scroll_data.scrollContainerDimensions.height;
                            if scroll_data.config.vertical {
                                unsafe {
                                    (*scroll_data.scrollPosition).y = inst.ui_state.scrollbar_pos_origin.y
                                        + (inst.ui_state.scrollbar_click_origin.y - inst.ui_state.mouse_pos.y) * ratio_y;
                                }
                            }
                        }
                    }
                }
            }

            inst.clay.pointer_state(
                inst.ui_state.mouse_pos,
                mouse_down && !inst.ui_state.scrollbar_dragging && !drag_or_resize,
            );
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
                    inst.ui_state.scroll_metrics.view_height = scroll_data.scrollContainerDimensions.height;
                } else {
                    inst.ui_state.scroll_metrics.active = false;
                    inst.ui_state.scroll_metrics.view_height = 0.0;
                    inst.ui_state.scroll_metrics.content_height = 0.0;
                    inst.ui_state.scroll_metrics.offset_y = 0.0;
                }

                if let Some(container) = inst.clay.bounding_box(id) {
                    inst.ui_state.scroll_metrics.container = container;
                }
            } else {
                inst.ui_state.scroll_metrics.active = false;
                inst.ui_state.scroll_metrics.view_height = 0.0;
                inst.ui_state.scroll_metrics.content_height = 0.0;
                inst.ui_state.scroll_metrics.offset_y = 0.0;
            }

            render_cmds
        }

        pub extern "jni" fn nativeDestroy(instance_ptr: i64) {
            let _ = unsafe { Box::from_raw(instance_ptr as *mut Instance) };
        }

        pub extern "jni" fn nativeGetFontData() -> Box<[u8]> {
            ui::FONT_BYTES.to_vec().into_boxed_slice()
        }

        pub extern "jni" fn nativeGetImageCount() -> i32 {
            ui::avatar_count() as i32
        }

        pub extern "jni" fn nativeGetImageData(image_id: i32) -> Box<[u8]> {
            match ui::avatar_bytes(image_id) {
                Some(bytes) => bytes.to_vec().into_boxed_slice(),
                None => Box::new([]),
            }
        }
    }
}
