package com.claymod;

import com.mojang.blaze3d.buffers.GpuBuffer;
import com.mojang.blaze3d.buffers.GpuBufferSlice;
import com.mojang.blaze3d.buffers.Std140Builder;
import com.mojang.blaze3d.buffers.Std140SizeCalculator;
import com.mojang.blaze3d.systems.RenderPass;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.vertex.VertexFormat;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gl.DynamicUniformStorage;
import net.minecraft.client.render.VertexFormats;
import org.joml.Matrix4f;
import org.lwjgl.BufferUtils;

import java.nio.ByteBuffer;
import java.util.List;
import java.util.OptionalInt;

import static org.lwjgl.system.MemoryUtil.*;

public class ClayOpenGLRenderer {
    private final MeshBuilder mesh = new MeshBuilder();
    private static final int UBO_SIZE = new Std140SizeCalculator().putMat4f().putMat4f().get();
    private static final MeshData MESH_DATA = new MeshData();
    private static final DynamicUniformStorage<MeshData> MESH_STORAGE =
        new DynamicUniformStorage<>("Clay Mesh UBO", UBO_SIZE, 16);

    public void render(List<ClayRenderer.RenderCmd> cmds) {
        if (cmds.isEmpty()) return;

        mesh.begin();
        for (ClayRenderer.RenderCmd c : cmds) {
            if (c.type == 1) quad(c.x, c.y, c.w, c.h, c.r, c.g, c.b, c.a);
        }
        mesh.end();

        GpuBuffer vbo = mesh.getVertexBuffer();
        GpuBuffer ibo = mesh.getIndexBuffer();
        int indices = mesh.getIndicesCount();

        MESH_DATA.proj = ClayRenderUtils.projection;
        MESH_DATA.modelView = RenderSystem.getModelViewStack();
        GpuBufferSlice ubo = MESH_STORAGE.write(MESH_DATA);

        RenderPass pass = RenderSystem.getDevice().createCommandEncoder().createRenderPass(
            () -> "Clay UI",
            MinecraftClient.getInstance().getFramebuffer().getColorAttachmentView(),
            OptionalInt.empty()
        );

        pass.setPipeline(ClayRenderPipeline.CLAY_UI);
        pass.setUniform("MeshData", ubo);
        pass.setVertexBuffer(0, vbo);
        pass.setIndexBuffer(ibo, VertexFormat.IndexType.INT);
        pass.drawIndexed(0, 0, indices, 1);
        pass.close();
    }

    private void quad(float x, float y, float w, float h, float r, float g, float b, float a) {
        mesh.ensureCapacity(4, 6);
        int cr = (int)(r * 255), cg = (int)(g * 255), cb = (int)(b * 255), ca = (int)(a * 255);
        int i1 = mesh.vec3(x, y + h, 0).color(cr, cg, cb, ca).next();
        int i2 = mesh.vec3(x + w, y + h, 0).color(cr, cg, cb, ca).next();
        int i3 = mesh.vec3(x + w, y, 0).color(cr, cg, cb, ca).next();
        int i4 = mesh.vec3(x, y, 0).color(cr, cg, cb, ca).next();
        mesh.quad(i1, i2, i3, i4);
    }

    private static class MeshData implements DynamicUniformStorage.Uploadable {
        Matrix4f proj, modelView;

        @Override
        public void write(ByteBuffer buf) {
            Std140Builder.intoBuffer(buf).putMat4f(proj).putMat4f(modelView);
        }

        @Override
        public boolean equals(Object o) {
            return false;
        }
    }

    private static class MeshBuilder {
        private ByteBuffer verts, indices;
        private long vStart, vPtr, iPtr;
        private int vertIdx, idxCount;
        private boolean building;
        private static final int VERT_SIZE = 16;

        public void begin() {
            if (building) throw new IllegalStateException();

            if (verts == null) {
                verts = BufferUtils.createByteBuffer(256 * 4 * VERT_SIZE);
                vStart = memAddress0(verts);
                indices = BufferUtils.createByteBuffer(512 * 4 * Integer.BYTES);
                iPtr = memAddress0(indices);
            }

            vPtr = vStart;
            vertIdx = idxCount = 0;
            building = true;
        }

        public MeshBuilder vec3(double x, double y, double z) {
            memPutFloat(vPtr, (float)x);
            memPutFloat(vPtr + 4, (float)y);
            memPutFloat(vPtr + 8, (float)z);
            vPtr += 12;
            return this;
        }

        public MeshBuilder color(int r, int g, int b, int a) {
            memPutByte(vPtr, (byte)r);
            memPutByte(vPtr + 1, (byte)g);
            memPutByte(vPtr + 2, (byte)b);
            memPutByte(vPtr + 3, (byte)a);
            vPtr += 4;
            return this;
        }

        public int next() {
            return vertIdx++;
        }

        public void quad(int i1, int i2, int i3, int i4) {
            long p = iPtr + idxCount * 4L;
            memPutInt(p, i1);
            memPutInt(p + 4, i2);
            memPutInt(p + 8, i3);
            memPutInt(p + 12, i3);
            memPutInt(p + 16, i4);
            memPutInt(p + 20, i1);
            idxCount += 6;
        }

        public void ensureCapacity(int vc, int ic) {
            if (verts == null) {
                verts = BufferUtils.createByteBuffer(256 * 4 * VERT_SIZE);
                vStart = memAddress0(verts);
                indices = BufferUtils.createByteBuffer(512 * 4 * Integer.BYTES);
                iPtr = memAddress0(indices);
                return;
            }

            if ((vertIdx + vc) * VERT_SIZE >= verts.capacity()) {
                int off = (int)(vPtr - vStart);
                int sz = Math.max(verts.capacity() * 2, verts.capacity() + vc * VERT_SIZE);
                ByteBuffer nv = BufferUtils.createByteBuffer(sz);
                memCopy(memAddress0(verts), memAddress0(nv), off);
                verts = nv;
                vStart = memAddress0(verts);
                vPtr = vStart + off;
            }

            if ((idxCount + ic) * Integer.BYTES >= indices.capacity()) {
                int sz = Math.max(indices.capacity() * 2, indices.capacity() + ic * Integer.BYTES);
                ByteBuffer ni = BufferUtils.createByteBuffer(sz);
                memCopy(memAddress0(indices), memAddress0(ni), idxCount * 4L);
                indices = ni;
                iPtr = memAddress0(indices);
            }
        }

        public void end() {
            if (!building) throw new IllegalStateException();
            building = false;
        }

        public GpuBuffer getVertexBuffer() {
            verts.limit((int)(vPtr - vStart));
            return VertexFormats.POSITION_COLOR.uploadImmediateVertexBuffer(verts);
        }

        public GpuBuffer getIndexBuffer() {
            indices.limit(idxCount * Integer.BYTES);
            return VertexFormats.POSITION_COLOR.uploadImmediateIndexBuffer(indices);
        }

        public int getIndicesCount() {
            return idxCount;
        }
    }
}


