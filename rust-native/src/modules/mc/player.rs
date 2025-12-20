//! Player wrapper - direct JNI access to ClientPlayerEntity

use jni::JNIEnv;
use jni::objects::{JObject, JValue};
use jni::sys::{jobject, JNIEnv as RawJNIEnv};

/// Wrapper around ClientPlayerEntity
pub struct Player {
    env_ptr: *mut RawJNIEnv,
    obj_ptr: jobject,
}

impl Player {
    pub fn new(env_ptr: *mut RawJNIEnv, obj_ptr: jobject) -> Self {
        Self { env_ptr, obj_ptr }
    }

    fn env(&self) -> JNIEnv<'_> {
        unsafe { JNIEnv::from_raw(self.env_ptr).expect("Invalid JNIEnv pointer") }
    }

    fn obj(&self) -> JObject<'_> {
        unsafe { JObject::from_raw(self.obj_ptr) }
    }

    // === Position ===

    pub fn get_x(&self) -> f64 {
        self.env().call_method(&self.obj(), "getX", "()D", &[])
            .and_then(|v| v.d())
            .unwrap_or(0.0)
    }

    pub fn get_y(&self) -> f64 {
        self.env().call_method(&self.obj(), "getY", "()D", &[])
            .and_then(|v| v.d())
            .unwrap_or(0.0)
    }

    pub fn get_z(&self) -> f64 {
        self.env().call_method(&self.obj(), "getZ", "()D", &[])
            .and_then(|v| v.d())
            .unwrap_or(0.0)
    }

    pub fn get_pos(&self) -> (f64, f64, f64) {
        (self.get_x(), self.get_y(), self.get_z())
    }

    // === Rotation ===

    pub fn get_yaw(&self) -> f32 {
        self.env().call_method(&self.obj(), "getYaw", "()F", &[])
            .and_then(|v| v.f())
            .unwrap_or(0.0)
    }

    pub fn get_pitch(&self) -> f32 {
        self.env().call_method(&self.obj(), "getPitch", "()F", &[])
            .and_then(|v| v.f())
            .unwrap_or(0.0)
    }

    // === Velocity ===

    pub fn set_velocity(&self, x: f64, y: f64, z: f64) {
        let _ = self.env().call_method(
            &self.obj(),
            "setVelocity",
            "(DDD)V",
            &[JValue::Double(x), JValue::Double(y), JValue::Double(z)],
        );
    }

    pub fn add_velocity(&self, x: f64, y: f64, z: f64) {
        let _ = self.env().call_method(
            &self.obj(),
            "addVelocity",
            "(DDD)V",
            &[JValue::Double(x), JValue::Double(y), JValue::Double(z)],
        );
    }

    pub fn get_velocity(&self) -> (f64, f64, f64) {
        let mut env = self.env();
        let vel = env.call_method(&self.obj(), "getVelocity", "()Lnet/minecraft/util/math/Vec3d;", &[])
            .and_then(|v| v.l())
            .ok();

        if let Some(vel) = vel {
            let x = env.get_field(&vel, "x", "D").and_then(|v| v.d()).unwrap_or(0.0);
            let y = env.get_field(&vel, "y", "D").and_then(|v| v.d()).unwrap_or(0.0);
            let z = env.get_field(&vel, "z", "D").and_then(|v| v.d()).unwrap_or(0.0);
            (x, y, z)
        } else {
            (0.0, 0.0, 0.0)
        }
    }

    // === State ===

    pub fn get_age(&self) -> i32 {
        self.env().get_field(&self.obj(), "age", "I")
            .and_then(|v| v.i())
            .unwrap_or(0)
    }

    pub fn is_on_ground(&self) -> bool {
        self.env().call_method(&self.obj(), "isOnGround", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    // === Abilities ===

    pub fn is_flying(&self) -> bool {
        let mut env = self.env();
        if let Ok(abilities) = env.call_method(
            &self.obj(),
            "getAbilities",
            "()Lnet/minecraft/entity/player/PlayerAbilities;",
            &[],
        ).and_then(|v| v.l()) {
            env.get_field(&abilities, "flying", "Z")
                .and_then(|v| v.z())
                .unwrap_or(false)
        } else {
            false
        }
    }

    pub fn set_flying(&self, flying: bool) {
        let mut env = self.env();
        if let Ok(abilities) = env.call_method(
            &self.obj(),
            "getAbilities",
            "()Lnet/minecraft/entity/player/PlayerAbilities;",
            &[],
        ).and_then(|v| v.l()) {
            let _ = env.set_field(&abilities, "flying", "Z", JValue::Bool(flying.into()));
        }
    }

    pub fn is_allow_flying(&self) -> bool {
        let mut env = self.env();
        if let Ok(abilities) = env.call_method(
            &self.obj(),
            "getAbilities",
            "()Lnet/minecraft/entity/player/PlayerAbilities;",
            &[],
        ).and_then(|v| v.l()) {
            env.get_field(&abilities, "allowFlying", "Z")
                .and_then(|v| v.z())
                .unwrap_or(false)
        } else {
            false
        }
    }

    pub fn set_allow_flying(&self, allow: bool) {
        let mut env = self.env();
        if let Ok(abilities) = env.call_method(
            &self.obj(),
            "getAbilities",
            "()Lnet/minecraft/entity/player/PlayerAbilities;",
            &[],
        ).and_then(|v| v.l()) {
            let _ = env.set_field(&abilities, "allowFlying", "Z", JValue::Bool(allow.into()));
        }
    }
}
