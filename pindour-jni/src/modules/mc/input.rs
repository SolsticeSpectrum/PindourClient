use robusta_jni::jni::{JNIEnv, objects::JObject, sys::jobject};

pub struct Input<'a> {
    env: &'a JNIEnv<'a>,
    obj: JObject<'a>,
}

impl<'a> Input<'a> {
    pub fn new(env: &'a JNIEnv<'a>, ptr: jobject) -> Self {
        Self {
            env,
            obj: JObject::from(ptr),
        }
    }

    fn is_key_pressed(&self, key_field: &str) -> bool {
        let key_mapping = match self.env.get_field(
            self.obj,
            key_field,
            "Lnet/minecraft/client/KeyMapping;",
        ) {
            Ok(v) => match v.l() {
                Ok(obj) => obj,
                Err(_) => return false,
            },
            Err(_) => return false,
        };

        self.env.call_method(key_mapping, "isDown", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    pub fn forward(&self) -> bool { self.is_key_pressed("keyUp") }
    pub fn backward(&self) -> bool { self.is_key_pressed("keyDown") }
    pub fn left(&self) -> bool { self.is_key_pressed("keyLeft") }
    pub fn right(&self) -> bool { self.is_key_pressed("keyRight") }
    pub fn jump(&self) -> bool { self.is_key_pressed("keyJump") }
    pub fn sneak(&self) -> bool { self.is_key_pressed("keyShift") }
    pub fn sprint(&self) -> bool { self.is_key_pressed("keySprint") }

    pub fn view_dist(&self) -> i32 {
        let dist = match self.env.call_method(
            self.obj,
            "renderDistance",
            "()Lnet/minecraft/client/OptionInstance;",
            &[],
        ).and_then(|v| v.l()) {
            Ok(d) => d,
            Err(_) => return -1,
        };

        self.env.call_method(dist, "get", "()Ljava/lang/Object;", &[])
            .and_then(|v| v.l())
            .and_then(|obj| self.env.call_method(obj, "intValue", "()I", &[]))
            .and_then(|v| v.i())
            .unwrap_or(-1)
    }
}
