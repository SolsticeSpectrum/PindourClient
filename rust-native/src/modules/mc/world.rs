//! World wrapper - direct JNI access to ClientLevel

use robusta_jni::jni::JNIEnv;
use robusta_jni::jni::objects::{JObject, JValue};
use robusta_jni::jni::sys::jobject;

/// Wrapper around ClientLevel
pub struct World<'a> {
    env: &'a JNIEnv<'a>,
    obj: JObject<'a>,
}

impl<'a> World<'a> {
    pub fn new(env: &'a JNIEnv<'a>, ptr: jobject) -> Self {
        Self {
            env,
            obj: JObject::from(ptr),
        }
    }

    /// Check if block at position is replaceable (air, grass, etc.)
    pub fn is_block_replaceable(&self, x: i32, y: i32, z: i32) -> bool {
        // Create BlockPos
        let block_pos = match self.env.find_class("net/minecraft/core/BlockPos")
            .and_then(|cls| self.env.new_object(
                cls,
                "(III)V",
                &[JValue::Int(x), JValue::Int(y), JValue::Int(z)],
            )) {
            Ok(pos) => pos,
            Err(_) => return false,
        };

        // Get block state
        let state = match self.env.call_method(
            self.obj,
            "getBlockState",
            "(Lnet/minecraft/core/BlockPos;)Lnet/minecraft/world/level/block/state/BlockState;",
            &[JValue::Object(block_pos)],
        ).and_then(|v| v.l()) {
            Ok(s) => s,
            Err(_) => return false,
        };

        // Check canBeReplaced
        self.env.call_method(state, "canBeReplaced", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    /// Check if block at position is liquid
    pub fn is_block_liquid(&self, x: i32, y: i32, z: i32) -> bool {
        // Create BlockPos
        let block_pos = match self.env.find_class("net/minecraft/core/BlockPos")
            .and_then(|cls| self.env.new_object(
                cls,
                "(III)V",
                &[JValue::Int(x), JValue::Int(y), JValue::Int(z)],
            )) {
            Ok(pos) => pos,
            Err(_) => return false,
        };

        // Get block state
        let state = match self.env.call_method(
            self.obj,
            "getBlockState",
            "(Lnet/minecraft/core/BlockPos;)Lnet/minecraft/world/level/block/state/BlockState;",
            &[JValue::Object(block_pos)],
        ).and_then(|v| v.l()) {
            Ok(s) => s,
            Err(_) => return false,
        };

        // Check liquid
        self.env.call_method(state, "liquid", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }
}
