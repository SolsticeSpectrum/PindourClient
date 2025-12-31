use robusta_jni::jni::{JNIEnv, objects::{JObject, JValue}, sys::jobject};

pub struct Chunk<'a> {
    env: &'a JNIEnv<'a>,
    obj: JObject<'a>,
}

impl<'a> Chunk<'a> {
    pub fn new(env: &'a JNIEnv<'a>, ptr: jobject) -> Self {
        Self {
            env,
            obj: JObject::from(ptr),
        }
    }

    fn block_pos(&self, x: i32, y: i32, z: i32) -> Option<JObject<'a>> {
        self.env.find_class("net/minecraft/core/BlockPos")
            .and_then(|cls| self.env.new_object(
                cls,
                "(III)V",
                &[JValue::Int(x), JValue::Int(y), JValue::Int(z)],
            ))
            .ok()
    }

    pub fn pos(&self) -> Option<(i32, i32)> {
        let pos = self.env.call_method(
            self.obj,
            "getPos",
            "()Lnet/minecraft/world/level/ChunkPos;",
            &[],
        ).and_then(|v| v.l()).ok()?;

        let x = self.env.get_field(pos, "x", "I").and_then(|v| v.i()).ok()?;
        let z = self.env.get_field(pos, "z", "I").and_then(|v| v.i()).ok()?;

        Some((x, z))
    }

    pub fn block_id(&self, x: i32, y: i32, z: i32) -> i32 {
        let pos = match self.block_pos(x, y, z) {
            Some(p) => p,
            None => return 0,
        };

        let state = match self.env.call_method(
            self.obj,
            "getBlockState",
            "(Lnet/minecraft/core/BlockPos;)Lnet/minecraft/world/level/block/state/BlockState;",
            &[JValue::Object(pos)],
        ).and_then(|v| v.l()) {
            Ok(s) => s,
            Err(_) => return 0,
        };

        let block_cls = match self.env.find_class("net/minecraft/world/level/block/Block") {
            Ok(c) => c,
            Err(_) => return 0,
        };

        self.env.call_static_method(
            block_cls,
            "getId",
            "(Lnet/minecraft/world/level/block/state/BlockState;)I",
            &[JValue::Object(state)],
        ).and_then(|v| v.i()).unwrap_or(0)
    }

    pub fn block_entities(&self) -> Vec<jobject> {
        let map = match self.env.call_method(
            self.obj,
            "getBlockEntities",
            "()Ljava/util/Map;",
            &[],
        ).and_then(|v| v.l()) {
            Ok(m) => m,
            Err(_) => return Vec::new(),
        };

        let values = match self.env.call_method(
            map,
            "values",
            "()Ljava/util/Collection;",
            &[],
        ).and_then(|v| v.l()) {
            Ok(v) => v,
            Err(_) => return Vec::new(),
        };

        let iter = match self.env.call_method(
            values,
            "iterator",
            "()Ljava/util/Iterator;",
            &[],
        ).and_then(|v| v.l()) {
            Ok(i) => i,
            Err(_) => return Vec::new(),
        };

        let mut out = Vec::new();
        loop {
            let has_next = self.env.call_method(iter, "hasNext", "()Z", &[])
                .and_then(|v| v.z())
                .unwrap_or(false);
            if !has_next { break; }

            let obj = match self.env.call_method(iter, "next", "()Ljava/lang/Object;", &[])
                .and_then(|v| v.l()) {
                Ok(o) => o,
                Err(_) => continue,
            };
            out.push(obj.into_inner());
        }

        out
    }
}
