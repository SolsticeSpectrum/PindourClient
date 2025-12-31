package club.pindour.render.mesh;

import club.pindour.render.Color;
import club.pindour.render.RenderState;

import com.mojang.blaze3d.buffers.GpuBuffer;
import com.mojang.blaze3d.buffers.GpuBufferSlice;
import com.mojang.blaze3d.pipeline.RenderPipeline;
import com.mojang.blaze3d.systems.RenderPass;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.textures.GpuTextureView;
import com.mojang.blaze3d.vertex.VertexFormat;
import net.minecraft.client.Minecraft;
import com.mojang.blaze3d.pipeline.RenderTarget;
import com.mojang.blaze3d.textures.GpuSampler;
import net.minecraft.world.phys.Vec3;
import org.joml.Matrix4f;

import java.util.HashMap;
import java.util.OptionalDouble;
import java.util.OptionalInt;

public class MeshRenderer {
    private static final MeshRenderer INST = new MeshRenderer();
    private static boolean taken;

    private GpuTextureView color;
    private GpuTextureView depth;
    private Color clearColor;
    private RenderPipeline pipeline;
    private MeshBuilder mesh;
    private GpuBuffer vbo;
    private GpuBuffer ibo;
    private Matrix4f matrix;

    private final HashMap<String, GpuBufferSlice> uniforms = new HashMap<>();
    private final HashMap<String, Tex> samplers = new HashMap<>();

    private MeshRenderer() {}

    public static MeshRenderer begin() {
        if (taken) throw new IllegalStateException("MeshRenderer already taken");
        taken = true;
        return INST;
    }

    public MeshRenderer attachments(GpuTextureView color, GpuTextureView depth) {
        this.color = color;
        this.depth = depth;
        return this;
    }

    public MeshRenderer attachments(RenderTarget target) {
        color = target.getColorTextureView();
        depth = target.getDepthTextureView();
        return this;
    }

    public MeshRenderer clearColor(Color color) {
        clearColor = color;
        return this;
    }

    public MeshRenderer pipeline(RenderPipeline pipeline) {
        this.pipeline = pipeline;
        return this;
    }

    public MeshRenderer mesh(GpuBuffer vbo, GpuBuffer ibo) {
        this.vbo = vbo;
        this.ibo = ibo;
        return this;
    }

    public MeshRenderer mesh(MeshBuilder mesh) {
        this.mesh = mesh;
        return this;
    }

    public MeshRenderer mesh(MeshBuilder mesh, Matrix4f matrix) {
        this.mesh = mesh;
        return transform(matrix);
    }

    public MeshRenderer mesh(MeshBuilder mesh, com.mojang.blaze3d.vertex.PoseStack matrices) {
        this.mesh = mesh;
        return transform(matrices);
    }

    public MeshRenderer transform(Matrix4f matrix) {
        this.matrix = matrix;
        return this;
    }

    public MeshRenderer transform(com.mojang.blaze3d.vertex.PoseStack matrices) {
        this.matrix = matrices.last().pose();
        return this;
    }

    public MeshRenderer uniform(String name, GpuBufferSlice slice) {
        uniforms.put(name, slice);
        return this;
    }

    public MeshRenderer sampler(String name, GpuTextureView view, GpuSampler sampler) {
        if (name != null && view != null && sampler != null)
            samplers.put(name, new Tex(view, sampler));

        return this;
    }

    public void end() {
        if (mesh != null && mesh.isBuilding()) mesh.end();

        int count = mesh != null ? mesh.indexCount() : (int) (ibo != null ? ibo.size() / Integer.BYTES : -1);
        if (count > 0) {
            if (RenderState.rendering3d || matrix != null)
                RenderSystem.getModelViewStack().pushMatrix();

            if (matrix != null) RenderSystem.getModelViewStack().mul(matrix);
            if (RenderState.rendering3d) applyCameraPos();

            GpuBuffer vbo = mesh != null ? mesh.vertBuf() : this.vbo;
            GpuBuffer ibo = mesh != null ? mesh.indexBuf() : this.ibo;

            OptionalInt clear = clearColor != null
                ? OptionalInt.of((clearColor.a << 24) | (clearColor.r << 16) | (clearColor.g << 8) | clearColor.b)
                : OptionalInt.empty();

            GpuBufferSlice meshData = MeshUniforms.write(RenderState.proj, RenderSystem.getModelViewStack());

            RenderPass pass = depth != null && pipeline.wantsDepthTexture()
                ? RenderSystem.getDevice().createCommandEncoder().createRenderPass(() -> "pindour-mesh", color, clear, depth, OptionalDouble.empty())
                : RenderSystem.getDevice().createCommandEncoder().createRenderPass(() -> "pindour-mesh", color, clear);

            pass.setPipeline(pipeline);
            pass.setUniform("MeshData", meshData);

            for (var entry : uniforms.entrySet())
                pass.setUniform(entry.getKey(), entry.getValue());

            for (var entry : samplers.entrySet())
                pass.bindTexture(entry.getKey(), entry.getValue().view, entry.getValue().sampler);

            pass.setVertexBuffer(0, vbo);
            pass.setIndexBuffer(ibo, VertexFormat.IndexType.INT);
            pass.drawIndexed(0, 0, count, 1);
            pass.close();

            if (RenderState.rendering3d || matrix != null)
                RenderSystem.getModelViewStack().popMatrix();
        }

        color = null;
        depth = null;
        clearColor = null;
        pipeline = null;
        mesh = null;
        vbo = null;
        ibo = null;
        matrix = null;
        uniforms.clear();
        samplers.clear();
        taken = false;
    }

    private static void applyCameraPos() {
        Vec3 cam = Minecraft.getInstance().gameRenderer.getMainCamera().position();
        RenderSystem.getModelViewStack().translate(0, (float) -cam.y, 0);
    }

    private record Tex(GpuTextureView view, GpuSampler sampler) {}
}
