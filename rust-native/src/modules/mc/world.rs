//! World wrapper - direct JNI access to ClientWorld

use jni::JNIEnv;
use jni::objects::{JObject, JValue};
use jni::sys::{jobject, JNIEnv as RawJNIEnv};

/// Wrapper around ClientWorld
pub struct World {
    env_ptr: *mut RawJNIEnv,
    obj_ptr: jobject,
}

impl World {
    pub fn new(env_ptr: *mut RawJNIEnv, obj_ptr: jobject) -> Self {
        Self { env_ptr, obj_ptr }
    }

    fn env(&self) -> JNIEnv<'_> {
        unsafe { JNIEnv::from_raw(self.env_ptr).expect("Invalid JNIEnv pointer") }
    }

    fn obj(&self) -> JObject<'_> {
        unsafe { JObject::from_raw(self.obj_ptr) }
    }

    /// Check if block at position is replaceable (air, grass, etc.)
    pub fn is_block_replaceable(&self, x: i32, y: i32, z: i32) -> bool {
        let mut env = self.env();

        // Create BlockPos
        let block_pos = match env.find_class("net/minecraft/util/math/BlockPos")
            .and_then(|cls| env.new_object(
                cls,
                "(III)V",
                &[JValue::Int(x), JValue::Int(y), JValue::Int(z)],
            )) {
            Ok(pos) => pos,
            Err(_) => return false,
        };

        // Get block state
        let state = match env.call_method(
            &self.obj(),
            "getBlockState",
            "(Lnet/minecraft/util/math/BlockPos;)Lnet/minecraft/block/BlockState;",
            &[JValue::Object(&block_pos)],
        ).and_then(|v| v.l()) {
            Ok(s) => s,
            Err(_) => return false,
        };

        // Check isReplaceable
        env.call_method(&state, "isReplaceable", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    /// Check if block at position is liquid
    pub fn is_block_liquid(&self, x: i32, y: i32, z: i32) -> bool {
        let mut env = self.env();

        // Create BlockPos
        let block_pos = match env.find_class("net/minecraft/util/math/BlockPos")
            .and_then(|cls| env.new_object(
                cls,
                "(III)V",
                &[JValue::Int(x), JValue::Int(y), JValue::Int(z)],
            )) {
            Ok(pos) => pos,
            Err(_) => return false,
        };

        // Get block state
        let state = match env.call_method(
            &self.obj(),
            "getBlockState",
            "(Lnet/minecraft/util/math/BlockPos;)Lnet/minecraft/block/BlockState;",
            &[JValue::Object(&block_pos)],
        ).and_then(|v| v.l()) {
            Ok(s) => s,
            Err(_) => return false,
        };

        // Check isLiquid
        env.call_method(&state, "isLiquid", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }
}
