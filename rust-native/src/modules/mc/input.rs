//! Input wrapper - access to key states via GameOptions

use jni::JNIEnv;
use jni::objects::JObject;
use jni::sys::{jobject, JNIEnv as RawJNIEnv};

/// Wrapper for checking input state
pub struct Input {
    env_ptr: *mut RawJNIEnv,
    options_ptr: jobject,
}

impl Input {
    pub fn new(env_ptr: *mut RawJNIEnv, options_ptr: jobject) -> Self {
        Self { env_ptr, options_ptr }
    }

    fn env(&self) -> JNIEnv<'_> {
        unsafe { JNIEnv::from_raw(self.env_ptr).expect("Invalid JNIEnv pointer") }
    }

    fn options(&self) -> JObject<'_> {
        unsafe { JObject::from_raw(self.options_ptr) }
    }

    fn is_key_pressed(&self, key_field: &str) -> bool {
        let mut env = self.env();
        let options = self.options();

        // Get the KeyBinding field
        let key_binding = match env.get_field(&options, key_field, "Lnet/minecraft/client/option/KeyBinding;") {
            Ok(v) => match v.l() {
                Ok(obj) => obj,
                Err(_) => return false,
            },
            Err(_) => return false,
        };

        // Call isPressed() on the KeyBinding
        env.call_method(&key_binding, "isPressed", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    pub fn forward(&self) -> bool {
        self.is_key_pressed("forwardKey")
    }

    pub fn backward(&self) -> bool {
        self.is_key_pressed("backKey")
    }

    pub fn left(&self) -> bool {
        self.is_key_pressed("leftKey")
    }

    pub fn right(&self) -> bool {
        self.is_key_pressed("rightKey")
    }

    pub fn jump(&self) -> bool {
        self.is_key_pressed("jumpKey")
    }

    pub fn sneak(&self) -> bool {
        self.is_key_pressed("sneakKey")
    }

    pub fn sprint(&self) -> bool {
        self.is_key_pressed("sprintKey")
    }
}
