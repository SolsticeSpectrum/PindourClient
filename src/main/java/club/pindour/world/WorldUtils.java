package club.pindour.world;

import net.minecraft.client.Minecraft;
import net.minecraft.client.multiplayer.ClientChunkCache;
import net.minecraft.client.multiplayer.ClientLevel;
import net.minecraft.world.level.ChunkPos;
import net.minecraft.world.level.chunk.status.ChunkStatus;
import net.minecraft.world.level.chunk.EmptyLevelChunk;
import net.minecraft.world.level.chunk.LevelChunk;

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

    private static int distSq(int ax, int az, int bx, int bz) {
        int dx = ax - bx;
        int dz = az - bz;
        return dx * dx + dz * dz;
    }
}
