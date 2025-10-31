use jni::EnvUnowned;
use jni::objects::{JClass, JFloatArray};
use jni::sys::{jint, jlong};
use clay_layout::{fixed, Clay, Declaration, math::Dimensions};
use std::collections::HashMap;
use std::cell::RefCell;

thread_local! {
    static CMDS: RefCell<HashMap<i64, Vec<Cmd>>> = RefCell::new(HashMap::new());
}

#[derive(Clone)]
struct Cmd {
    bbox: (f32, f32, f32, f32),
    cmd_type: u8,
    r: f32, g: f32, b: f32, a: f32,
    rtl: f32, rtr: f32, rbl: f32, rbr: f32,
}

struct Instance {
    clay: Clay,
}

#[no_mangle]
pub extern "system" fn Java_com_claymod_ClayRenderer_nativeInit<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    width: jint,
    height: jint,
) -> jlong {
    unowned_env.with_env(|_| -> jni::errors::Result<_> {
        let clay = Clay::new(Dimensions::new(width as f32, height as f32));
        Ok(Box::into_raw(Box::new(Instance { clay })) as jlong)
    }).resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_claymod_ClayRenderer_nativeRenderAndGetCommands<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    instance_ptr: jlong,
) -> jint {
    unowned_env.with_env(|_| -> jni::errors::Result<_> {
        let inst = &mut *(instance_ptr as *mut Instance);
        let mut clay = inst.clay.begin::<(), ()>();

        use clay_layout::{grow, layout::{Padding, LayoutDirection}};
        let light = (224, 215, 210).into();
        let red = (168, 66, 28).into();
        let orange = (225, 138, 50).into();

        clay.with(&Declaration::new()
            .id(clay.id("OuterContainer"))
            .layout()
                .width(grow!())
                .height(grow!())
                .padding(Padding::all(16))
                .child_gap(16)
                .end()
            .background_color((250, 250, 255).into()), |clay| {

            clay.with(&Declaration::new()
                .id(clay.id("SideBar"))
                .layout()
                    .direction(LayoutDirection::TopToBottom)
                    .width(fixed!(300.))
                    .height(grow!())
                    .padding(Padding::all(16))
                    .child_gap(16)
                    .end()
                .background_color(light), |clay| {

                clay.with(&Declaration::new()
                    .id(clay.id("ProfilePictureOuter"))
                    .layout()
                        .width(grow!())
                        .padding(Padding::all(16))
                        .child_gap(16)
                        .end()
                    .background_color(red), |clay| {

                    clay.with(&Declaration::new()
                        .id(clay.id("ProfilePicture"))
                        .layout()
                            .width(fixed!(60.))
                            .height(fixed!(60.))
                            .end()
                        .background_color((100, 100, 100).into()), |_| {});

                    clay.with(&Declaration::new()
                        .id(clay.id("TitleText"))
                        .layout()
                            .width(grow!())
                            .height(fixed!(24.))
                            .end()
                        .background_color((255, 255, 255).into()), |_| {});
                });

                for i in 0..5 {
                    clay.with(&Declaration::new()
                        .id(clay.id(&format!("SidebarItem{}", i)))
                        .layout()
                            .width(grow!())
                            .height(fixed!(50.))
                            .end()
                        .background_color(orange), |_| {});
                }
            });

            clay.with(&Declaration::new()
                .id(clay.id("MainContent"))
                .layout()
                    .width(grow!())
                    .height(grow!())
                    .end()
                .background_color(light), |_| {});
        });

        let commands = clay.end();

        let cmds: Vec<Cmd> = commands.map(|cmd| {
            let (cmd_type, color, corner_radii) = match &cmd.config {
                clay_layout::render_commands::RenderCommandConfig::Rectangle(rect) => {
                    (1u8, rect.color, rect.corner_radii.clone())
                },
                clay_layout::render_commands::RenderCommandConfig::Border(border) => {
                    (2u8, border.color, border.corner_radii.clone())
                },
                _ => (0u8, clay_layout::Color::rgb(0., 0., 0.), clay_layout::render_commands::CornerRadii {
                    top_left: 0., top_right: 0., bottom_left: 0., bottom_right: 0.
                })
            };

            Cmd {
                bbox: (cmd.bounding_box.x, cmd.bounding_box.y, cmd.bounding_box.width, cmd.bounding_box.height),
                cmd_type,
                r: color.r / 255.0, g: color.g / 255.0, b: color.b / 255.0, a: color.a / 255.0,
                rtl: corner_radii.top_left, rtr: corner_radii.top_right,
                rbl: corner_radii.bottom_left, rbr: corner_radii.bottom_right,
            }
        }).collect();

        let count = cmds.len();
        CMDS.with(|map| map.borrow_mut().insert(instance_ptr, cmds));
        Ok(count as jint)
    }).resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[no_mangle]
pub extern "system" fn Java_com_claymod_ClayRenderer_nativeGetCommandData<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    instance_ptr: jlong,
    command_index: jint,
    data_array: JFloatArray<'local>,
) {
    unowned_env.with_env(|env| -> jni::errors::Result<_> {
        CMDS.with(|map| {
            if let Some(c) = map.borrow().get(&instance_ptr).and_then(|v| v.get(command_index as usize)) {
                data_array.set_region(env, 0, &[
                    c.bbox.0, c.bbox.1, c.bbox.2, c.bbox.3,
                    c.r, c.g, c.b, c.a,
                    c.rtl, c.rtr, c.rbl, c.rbr,
                    c.cmd_type as f32,
                ])?;
            }
            Ok(())
        })
    }).resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}

#[no_mangle]
pub unsafe extern "system" fn Java_com_claymod_ClayRenderer_nativeDestroy<'local>(
    mut unowned_env: EnvUnowned<'local>,
    _class: JClass<'local>,
    instance_ptr: jlong,
) {
    unowned_env.with_env(|_| -> jni::errors::Result<_> {
        CMDS.with(|map| map.borrow_mut().remove(&instance_ptr));
        let _ = Box::from_raw(instance_ptr as *mut Instance);
        Ok(())
    }).resolve::<jni::errors::ThrowRuntimeExAndDefault>()
}
