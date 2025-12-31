package club.pindour.render.mesh;

import club.pindour.render.Color;
import club.pindour.render.RenderState;

import com.mojang.blaze3d.buffers.GpuBuffer;
import com.mojang.blaze3d.pipeline.RenderPipeline;
import com.mojang.blaze3d.vertex.VertexFormat;
import net.fabricmc.loader.api.FabricLoader;
import net.minecraft.client.Minecraft;
import net.minecraft.world.phys.Vec3;
import org.lwjgl.BufferUtils;

import java.nio.ByteBuffer;

import static org.lwjgl.system.MemoryUtil.memAddress0;
import static org.lwjgl.system.MemoryUtil.memCopy;
import static org.lwjgl.system.MemoryUtil.memPutByte;
import static org.lwjgl.system.MemoryUtil.memPutFloat;
import static org.lwjgl.system.MemoryUtil.memPutInt;

public class MeshBuilder {
    private static final boolean DEBUG =
        FabricLoader.getInstance().isDevelopmentEnvironment()
        || Boolean.getBoolean("pindour.render.debug");

    public double alpha = 1;

    private final VertexFormat format;
    private final int vertSize;
    private final int primIndexCount;

    private ByteBuffer verts;
    private long vertsStart;
    private long vertsPtr;

    private ByteBuffer indices;
    private long indicesPtr;

    private int vertIdx;
    private int indexCount;

    private boolean building;
    private double camX;
    private double camZ;

    public MeshBuilder(RenderPipeline pipeline) {
        this(pipeline.getVertexFormat(), pipeline.getVertexFormatMode());
    }

    public MeshBuilder(VertexFormat format, VertexFormat.Mode drawMode) {
        this.format = format;
        vertSize = format.getVertexSize();
        primIndexCount = drawMode.primitiveStride;
    }

    public MeshBuilder(VertexFormat format, VertexFormat.Mode drawMode, int vertCount, int indexCount) {
        this(format, drawMode);
        alloc(vertCount, indexCount);
    }

    public void begin() {
        if (building) throw new IllegalStateException("MeshBuilder.begin() while building.");

        vertsPtr = vertsStart;
        vertIdx = 0;
        indexCount = 0;
        building = true;

        if (RenderState.rendering3d) {
            Vec3 cam = Minecraft.getInstance().gameRenderer.getMainCamera().position();
            camX = cam.x;
            camZ = cam.z;
        } else {
            camX = 0;
            camZ = 0;
        }
    }

    public MeshBuilder vec3(double x, double y, double z) {
        debugVertCap();

        long p = vertsPtr;
        memPutFloat(p,     (float) (x - camX));
        memPutFloat(p + 4, (float) y);
        memPutFloat(p + 8, (float) (z - camZ));

        vertsPtr += 12;
        return this;
    }

    public MeshBuilder vec2(double x, double y) {
        debugVertCap();

        long p = vertsPtr;
        memPutFloat(p,     (float) x);
        memPutFloat(p + 4, (float) y);

        vertsPtr += 8;
        return this;
    }

    public MeshBuilder color(Color c) {
        debugVertCap();

        long p = vertsPtr;
        memPutByte(p,     (byte) c.r);
        memPutByte(p + 1, (byte) c.g);
        memPutByte(p + 2, (byte) c.b);
        memPutByte(p + 3, (byte) (c.a * (float) alpha));

        vertsPtr += 4;
        return this;
    }

    public int next() {
        return vertIdx++;
    }

    public void line(int i1, int i2) {
        debugIndexCap();

        long p = indicesPtr + indexCount * 4L;
        memPutInt(p,     i1);
        memPutInt(p + 4, i2);
        indexCount += 2;
    }

    public void quad(int i1, int i2, int i3, int i4) {
        debugIndexCap();

        long p = indicesPtr + indexCount * 4L;
        memPutInt(p,      i1);
        memPutInt(p + 4,  i2);
        memPutInt(p + 8,  i3);
        memPutInt(p + 12, i3);
        memPutInt(p + 16, i4);
        memPutInt(p + 20, i1);
        indexCount += 6;
    }

    public void tri(int i1, int i2, int i3) {
        debugIndexCap();

        long p = indicesPtr + indexCount * 4L;
        memPutInt(p,     i1);
        memPutInt(p + 4, i2);
        memPutInt(p + 8, i3);
        indexCount += 3;
    }

    public void ensureQuadCap() {
        ensureCap(4, 6);
    }

    public void ensureTriCap() {
        ensureCap(3, 3);
    }

    public void ensureLineCap() {
        ensureCap(2, 2);
    }

    public void ensureCap(int vertCount, int idxCount) {
        if (DEBUG && (idxCount % primIndexCount != 0))
            throw new IllegalArgumentException("Unexpected index count for MeshBuilder.");

        if (verts == null || indices == null) {
            alloc(256 * 4, 512 * 4);
            return;
        }

        if ((vertIdx + vertCount) * vertSize >= verts.capacity()) {
            int off = vertsOffset();
            int newSize = Math.max(verts.capacity() * 2, verts.capacity() + vertCount * vertSize);
            ByteBuffer newVerts = BufferUtils.createByteBuffer(newSize);
            memCopy(memAddress0(verts), memAddress0(newVerts), off);

            verts = newVerts;
            vertsStart = memAddress0(verts);
            vertsPtr = vertsStart + off;
        }

        if ((this.indexCount + idxCount) * Integer.BYTES >= indices.capacity()) {
            int newSize = Math.max(indices.capacity() * 2, indices.capacity() + idxCount * Integer.BYTES);
            ByteBuffer newIdx = BufferUtils.createByteBuffer(newSize);
            memCopy(memAddress0(indices), memAddress0(newIdx), this.indexCount * 4L);

            indices = newIdx;
            indicesPtr = memAddress0(indices);
        }
    }

    private void alloc(int vertCount, int indexCount) {
        verts = BufferUtils.createByteBuffer(vertSize * vertCount);
        vertsStart = memAddress0(verts);
        vertsPtr = vertsStart;

        indices = BufferUtils.createByteBuffer(indexCount * Integer.BYTES);
        indicesPtr = memAddress0(indices);
    }

    public void end() {
        if (!building) throw new IllegalStateException("MeshBuilder.end() while not building.");
        building = false;
    }

    public boolean isBuilding() {
        return building;
    }

    public GpuBuffer vertBuf() {
        verts.limit(vertsOffset());
        return format.uploadImmediateVertexBuffer(verts);
    }

    public GpuBuffer indexBuf() {
        indices.limit(indexCount * Integer.BYTES);
        return format.uploadImmediateIndexBuffer(indices);
    }

    public int indexCount() {
        return indexCount;
    }

    private int vertsOffset() {
        return (int) (vertsPtr - vertsStart);
    }

    private void debugVertCap() {
        if (DEBUG && (verts == null || vertIdx * vertSize >= verts.capacity()))
            throw new IndexOutOfBoundsException("MeshBuilder used without ensureCap().");
    }

    private void debugIndexCap() {
        if (DEBUG && (indices == null || indexCount * Integer.BYTES >= indices.capacity()))
            throw new IndexOutOfBoundsException("MeshBuilder used without ensureCap().");
    }
}
