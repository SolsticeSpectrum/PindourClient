package club.pindour.world;

import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientChunkCache;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.core.registries.BuiltInRegistries;
import net.minecraft.resources.Identifier;
import net.minecraft.world.entity.Entity;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.level.chunk.EmptyLevelChunk;
import net.minecraft.world.level.chunk.LevelChunk;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;
import java.util.ArrayList;
import java.util.List;

public class WorldUtils {
    private WorldUtils() {}

    public static List<LevelChunk> getLoadedChunks() {
        Minecraft mc = Minecraft.getInstance();
        ClientLevel level = mc.level;
        if (level == null || mc.player == null) return List.of();

        int view = mc.options.getEffectiveRenderDistance();
        int cx = mc.player.chunkPosition().x;
        int cz = mc.player.chunkPosition().z;
        ClientChunkCache cache = level.getChunkSource();

        List<LevelChunk> chunks = new ArrayList<>();

        for (int x = cx - view; x <= cx + view; x++) {
            for (int z = cz - view; z <= cz + view; z++) {
                LevelChunk chunk = cache.getChunk(x, z, ChunkStatus.FULL, false);
                if (chunk == null || chunk instanceof EmptyLevelChunk) continue;
                chunks.add(chunk);
            }
        }

        chunks.sort((a, b) -> {
            ChunkPos pa = a.getPos();
            ChunkPos pb = b.getPos();
            int da = distSq(cx, cz, pa.x, pa.z);
            int db = distSq(cx, cz, pb.x, pb.z);
            return Integer.compare(da, db);
        });

        return chunks;
    }

    public static byte[] getEntityData() {
        Minecraft mc = Minecraft.getInstance();
        if (mc.level == null || mc.player == null) return new byte[0];

        ByteBuffer buf = ByteBuffer.allocate(64 * 1024).order(ByteOrder.LITTLE_ENDIAN);
        int count = 0;

        for (Entity entity : mc.level.entitiesForRendering()) {
            if (entity == mc.player) continue;

            int typeId = entityTypeId(entity);
            if (typeId == 0) continue;

            buf.put((byte) typeId);
            for (int p = 0; p < 7; p++) buf.put((byte) 0);

            buf.putDouble(entity.getX());
            buf.putDouble(entity.getY());
            buf.putDouble(entity.getZ());
            buf.putDouble(entity.xOld);
            buf.putDouble(entity.yOld);
            buf.putDouble(entity.zOld);
            buf.putFloat(entity.getBbWidth());
            buf.putFloat(entity.getBbHeight());

            count++;
        }

        byte[] result = new byte[count * 64];
        buf.flip();
        buf.get(result);
        return result;
    }

    private static int entityTypeId(Entity entity) {
        Identifier key = BuiltInRegistries.ENTITY_TYPE.getKey(entity.getType());
        return switch (key.getPath()) {
            case "sheep"   -> 1;
            case "pig"     -> 2;
            case "creeper" -> 3;
            case "zombie"  -> 4;
            default        -> 0;
        };
    }

    private static int distSq(int ax, int az, int bx, int bz) {
        int dx = ax - bx;
        int dz = az - bz;
        return dx * dx + dz * dz;
    }
}
