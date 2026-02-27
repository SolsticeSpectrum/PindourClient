use robusta_jni::jni::{JNIEnv, objects::{JObject, JValue}, sys::jobject};

use super::Chunk;

#[derive(Clone, Debug)]
pub struct EntityData {
    pub type_id:   u8,
    pub x:         f64,
    pub y:         f64,
    pub z:         f64,
    pub prev_x:    f64,
    pub prev_y:    f64,
    pub prev_z:    f64,
    pub bb_width:  f32,
    pub bb_height: f32,
}

impl EntityData {
    pub fn lerp_pos(&self, t: f32) -> (f64, f64, f64) {
        let t = t as f64;
        (
            self.prev_x + (self.x - self.prev_x) * t,
            self.prev_y + (self.y - self.prev_y) * t,
            self.prev_z + (self.z - self.prev_z) * t,
        )
    }
}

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

    pub fn env(&self) -> &JNIEnv<'a> {
        self.env
    }

    pub fn loaded_chunks(&self) -> Vec<Chunk<'a>> {
        let list = match self.env.call_static_method(
            "club/pindour/world/WorldUtils",
            "getLoadedChunks",
            "()Ljava/util/List;",
            &[],
        ).and_then(|v| v.l()) {
            Ok(l) => l,
            Err(_) => return Vec::new(),
        };

        let size = self.env.call_method(list, "size", "()I", &[])
            .and_then(|v| v.i())
            .unwrap_or(0);

        let mut out = Vec::with_capacity(size as usize);
        for i in 0..size {
            let chunk = match self.env.call_method(
                list,
                "get",
                "(I)Ljava/lang/Object;",
                &[JValue::Int(i)],
            ).and_then(|v| v.l()) {
                Ok(c) => c,
                Err(_) => continue,
            };
            out.push(Chunk::new(self.env, chunk.into_inner()));
        }

        out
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

    fn block_state(&self, x: i32, y: i32, z: i32) -> Option<JObject<'a>> {
        let pos = self.block_pos(x, y, z)?;
        self.env.call_method(
            self.obj,
            "getBlockState",
            "(Lnet/minecraft/core/BlockPos;)Lnet/minecraft/world/level/block/state/BlockState;",
            &[JValue::Object(pos)],
        ).and_then(|v| v.l()).ok()
    }

    pub fn block_state_obj(&self, x: i32, y: i32, z: i32) -> Option<JObject<'a>> {
        self.block_state(x, y, z)
    }

    pub fn block_entity_pos(&self, be: jobject) -> Option<(i32, i32, i32)> {
        let be_obj = JObject::from(be);
        let pos = self.env.call_method(
            be_obj,
            "getBlockPos",
            "()Lnet/minecraft/core/BlockPos;",
            &[],
        ).and_then(|v| v.l()).ok()?;

        let x = self.env.call_method(pos, "getX", "()I", &[])
            .and_then(|v| v.i())
            .ok()?;
        let y = self.env.call_method(pos, "getY", "()I", &[])
            .and_then(|v| v.i())
            .ok()?;
        let z = self.env.call_method(pos, "getZ", "()I", &[])
            .and_then(|v| v.i())
            .ok()?;

        Some((x, y, z))
    }

    pub fn is_in_bounds(&self, x: i32, y: i32, z: i32) -> bool {
        let pos = match self.block_pos(x, y, z) {
            Some(p) => p,
            None => return false,
        };

        self.env.call_method(
            self.obj,
            "isInValidBounds",
            "(Lnet/minecraft/core/BlockPos;)Z",
            &[JValue::Object(pos)],
        ).and_then(|v| v.z()).unwrap_or(false)
    }

    pub fn min_y(&self) -> i32 {
        self.env.call_method(self.obj, "getMinY", "()I", &[])
            .and_then(|v| v.i())
            .unwrap_or(0)
    }

    pub fn max_y(&self) -> i32 {
        let min = self.min_y();
        let height = self.env.call_method(self.obj, "getHeight", "()I", &[])
            .and_then(|v| v.i())
            .unwrap_or(0);
        min + height - 1
    }

    pub fn chunk_at(&self, x: i32, y: i32, z: i32) -> Option<Chunk<'a>> {
        let pos = self.block_pos(x, y, z)?;
        let chunk = self.env.call_method(
            self.obj,
            "getChunkAt",
            "(Lnet/minecraft/core/BlockPos;)Lnet/minecraft/world/level/chunk/LevelChunk;",
            &[JValue::Object(pos)],
        ).and_then(|v| v.l()).ok()?;

        Some(Chunk::new(self.env, chunk.into_inner()))
    }

    pub fn block_id(&self, x: i32, y: i32, z: i32) -> i32 {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return 0,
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

    pub fn block_id_of(&self, field: &str) -> i32 {
        let blocks_cls = match self.env.find_class("net/minecraft/world/level/block/Blocks") {
            Ok(c) => c,
            Err(_) => return 0,
        };

        let block = match self.env.get_static_field(
            blocks_cls,
            field,
            "Lnet/minecraft/world/level/block/Block;",
        ).and_then(|v| v.l()) {
            Ok(b) => b,
            Err(_) => return 0,
        };

        let state = match self.env.call_method(
            block,
            "defaultBlockState",
            "()Lnet/minecraft/world/level/block/state/BlockState;",
            &[],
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

    pub fn is_air(&self, x: i32, y: i32, z: i32) -> bool {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return false,
        };

        self.env.call_method(state, "isAir", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    pub fn is_tag(&self, x: i32, y: i32, z: i32, tag_field: &str) -> bool {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return false,
        };

        let tags_cls = match self.env.find_class("net/minecraft/tags/BlockTags") {
            Ok(c) => c,
            Err(_) => return false,
        };

        let tag = match self.env.get_static_field(
            tags_cls,
            tag_field,
            "Lnet/minecraft/tags/TagKey;",
        ).and_then(|v| v.l()) {
            Ok(t) => t,
            Err(_) => return false,
        };

        self.env.call_method(
            state,
            "is",
            "(Lnet/minecraft/tags/TagKey;)Z",
            &[JValue::Object(tag)],
        ).and_then(|v| v.z()).unwrap_or(false)
    }

    pub fn is_solid_render(&self, x: i32, y: i32, z: i32) -> bool {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return false,
        };

        self.env.call_method(state, "isSolidRender", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    pub fn is_face_full_up(&self, x: i32, y: i32, z: i32) -> bool {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return false,
        };

        let pos = match self.block_pos(x, y, z) {
            Some(p) => p,
            None => return false,
        };

        let shape = match self.env.call_method(
            state,
            "getShape",
            "(Lnet/minecraft/world/level/BlockGetter;Lnet/minecraft/core/BlockPos;)Lnet/minecraft/world/phys/shapes/VoxelShape;",
            &[JValue::Object(self.obj), JValue::Object(pos)],
        ).and_then(|v| v.l()) {
            Ok(s) => s,
            Err(_) => return false,
        };

        let dir_cls = match self.env.find_class("net/minecraft/core/Direction") {
            Ok(c) => c,
            Err(_) => return false,
        };

        let up = match self.env.get_static_field(
            dir_cls,
            "UP",
            "Lnet/minecraft/core/Direction;",
        ).and_then(|v| v.l()) {
            Ok(d) => d,
            Err(_) => return false,
        };

        let block_cls = match self.env.find_class("net/minecraft/world/level/block/Block") {
            Ok(c) => c,
            Err(_) => return false,
        };

        self.env.call_static_method(
            block_cls,
            "isFaceFull",
            "(Lnet/minecraft/world/phys/shapes/VoxelShape;Lnet/minecraft/core/Direction;)Z",
            &[JValue::Object(shape), JValue::Object(up)],
        ).and_then(|v| v.z()).unwrap_or(false)
    }

    pub fn is_vibration_occluded(
        &self,
        sx: f64, sy: f64, sz: f64,
        dx: f64, dy: f64, dz: f64,
    ) -> bool {
        let vec_cls = match self.env.find_class("net/minecraft/world/phys/Vec3") {
            Ok(c) => c,
            Err(_) => return false,
        };

        let from = match self.env.new_object(
            vec_cls,
            "(DDD)V",
            &[JValue::Double(sx), JValue::Double(sy), JValue::Double(sz)],
        ) {
            Ok(v) => v,
            Err(_) => return false,
        };

        let to = match self.env.new_object(
            vec_cls,
            "(DDD)V",
            &[JValue::Double(dx), JValue::Double(dy), JValue::Double(dz)],
        ) {
            Ok(v) => v,
            Err(_) => return false,
        };

        let util_cls = match self.env.find_class("net/minecraft/world/level/gameevent/vibrations/VibrationSystem$Listener") {
            Ok(c) => c,
            Err(_) => return false,
        };

        self.env.call_static_method(
            util_cls,
            "isOccluded",
            "(Lnet/minecraft/world/level/Level;Lnet/minecraft/world/phys/Vec3;Lnet/minecraft/world/phys/Vec3;)Z",
            &[JValue::Object(self.obj), JValue::Object(from), JValue::Object(to)],
        ).and_then(|v| v.z()).unwrap_or(false)
    }

    pub fn is_block_replaceable(&self, x: i32, y: i32, z: i32) -> bool {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return false,
        };

        self.env.call_method(state, "canBeReplaced", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    pub fn is_block_liquid(&self, x: i32, y: i32, z: i32) -> bool {
        let state = match self.block_state(x, y, z) {
            Some(s) => s,
            None => return false,
        };

        self.env.call_method(state, "liquid", "()Z", &[])
            .and_then(|v| v.z())
            .unwrap_or(false)
    }

    pub fn entities(&self) -> Vec<EntityData> {
        let buf = match self.env.call_static_method(
            "club/pindour/world/WorldUtils",
            "getEntityData",
            "()[B",
            &[],
        ).and_then(|v| v.l()) {
            Ok(arr) => arr,
            Err(_) => return Vec::new(),
        };

        let bytes = match self.env.convert_byte_array(buf.into_inner()) {
            Ok(b) => b,
            Err(_) => return Vec::new(),
        };

        const STRIDE: usize = 64;
        let count = bytes.len() / STRIDE;
        let mut out = Vec::with_capacity(count);

        for i in 0..count {
            let off = i * STRIDE;
            let type_id = bytes[off];

            let x      = f64::from_le_bytes(bytes[off + 8..off + 16].try_into().unwrap());
            let y      = f64::from_le_bytes(bytes[off + 16..off + 24].try_into().unwrap());
            let z      = f64::from_le_bytes(bytes[off + 24..off + 32].try_into().unwrap());
            let prev_x = f64::from_le_bytes(bytes[off + 32..off + 40].try_into().unwrap());
            let prev_y = f64::from_le_bytes(bytes[off + 40..off + 48].try_into().unwrap());
            let prev_z = f64::from_le_bytes(bytes[off + 48..off + 56].try_into().unwrap());

            let bb_width  = f32::from_le_bytes(bytes[off + 56..off + 60].try_into().unwrap());
            let bb_height = f32::from_le_bytes(bytes[off + 60..off + 64].try_into().unwrap());

            out.push(EntityData { type_id, x, y, z, prev_x, prev_y, prev_z, bb_width, bb_height });
        }

        out
    }
}
