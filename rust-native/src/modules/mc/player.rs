//! Player wrapper - direct JNI access to LocalPlayer

use robusta_jni::jni::JNIEnv;
use robusta_jni::jni::objects::{JObject, JValue};
use robusta_jni::jni::sys::jobject;

/// Wrapper around LocalPlayer
pub struct Player<'a> {
    env: &'a JNIEnv<'a>,
    obj: JObject<'a>,
}

impl<'a> Player<'a> {
    pub fn new(env: &'a JNIEnv<'a>, ptr: jobject) -> Self {
        Self {
            env,
            obj: JObject::from(ptr),
        }
    }

    // === Position ===

    pub fn get_x(&self) -> f64 {
        self.env.call_method(self.obj, "getX", "()D", &[])
            .and_then(|v| v.d())
            .unwrap_or(0.0)
    }

    pub fn get_y(&self) -> f64 {
        self.env.call_method(self.obj, "getY", "()D", &[])
            .and_then(|v| v.d())
            .unwrap_or(0.0)
    }

    pub fn get_z(&self) -> f64 {
        self.env.call_method(self.obj, "getZ", "()D", &[])
            .and_then(|v| v.d())
            .unwrap_or(0.0)
    }

    pub fn get_pos(&self) -> (f64, f64, f64) {
        (self.get_x(), self.get_y(), self.get_z())
    }

    // === Rotation ===

    pub fn get_yaw(&self) -> f32 {
        self.env.call_method(self.obj, "getYRot", "()F", &[])
            .and_then(|v| v.f())
            .unwrap_or(0.0)
    }

    pub fn get_pitch(&self) -> f32 {
        self.env.call_method(self.obj, "getXRot", "()F", &[])
            .and_then(|v| v.f())
            .unwrap_or(0.0)
    }

    // === Velocity ===

    pub fn set_velocity(&self, x: f64, y: f64, z: f64) {
        let _ = self.env.call_method(
            self.obj,
            "setDeltaMovement",
            "(DDD)V",
            &[JValue::Double(x), JValue::Double(y), JValue::Double(z)],
        );
    }

    pub fn add_velocity(&self, x: f64, y: f64, z: f64) {
        let _ = self.env.call_method(
            self.obj,
            "push",
            "(DDD)V",
            &[JValue::Double(x), JValue::Double(y), JValue::Double(z)],
        );
    }

    // === State ===

    pub fn get_age(&self) -> i32 {
        self.env.get_field(self.obj, "tickCount", "I")
            .and_then(|v| v.i())
            .unwrap_or(0)
    }

    pub fn is_on_ground(&self) -> bool {
        self.env.call_method(self.obj, "onGround", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    // === Abilities ===

    pub fn set_flying(&self, flying: bool) {
        if let Ok(abilities) = self.env.call_method(
            self.obj,
            "getAbilities",
            "()Lnet/minecraft/world/entity/player/Abilities;",
            &[],
        ).and_then(|v| v.l()) {
            let _ = self.env.set_field(abilities, "flying", "Z", JValue::Bool(flying.into()));
        }
    }
}
