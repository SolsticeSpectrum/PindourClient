package com.claymod;

import com.mojang.blaze3d.pipeline.BlendFunction;
import com.mojang.blaze3d.pipeline.RenderPipeline;
import com.mojang.blaze3d.platform.DepthTestFunction;
import com.mojang.blaze3d.systems.GpuDevice;
import com.mojang.blaze3d.systems.RenderSystem;
import com.mojang.blaze3d.vertex.VertexFormat;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gl.UniformType;
import net.minecraft.client.render.VertexFormats;
import net.minecraft.resource.ResourceManager;
import net.minecraft.util.Identifier;
import org.apache.commons.io.IOUtils;

import java.io.IOException;
import java.nio.charset.StandardCharsets;

public class ClayRenderPipeline {
    private static final RenderPipeline.Snippet UBO = RenderPipeline.builder()
        .withUniform("MeshData", UniformType.UNIFORM_BUFFER).buildSnippet();

    public static final RenderPipeline CLAY_UI = new ClayPipelineBuilder(UBO)
        .withLocation(Identifier.of("clay-mod", "pipeline/clay_ui"))
        .withVertexFormat(VertexFormats.POSITION_COLOR, VertexFormat.DrawMode.QUADS)
        .withVertexShader(Identifier.of("clay-mod", "shaders/clay_ui.vert"))
        .withFragmentShader(Identifier.of("clay-mod", "shaders/clay_ui.frag"))
        .withDepthTestFunction(DepthTestFunction.NO_DEPTH_TEST)
        .withDepthWrite(false)
        .withBlend(BlendFunction.TRANSLUCENT)
        .withCull(false)
        .build();

    public static void init() {
        GpuDevice gpu = RenderSystem.getDevice();
        ResourceManager res = MinecraftClient.getInstance().getResourceManager();

        gpu.precompilePipeline(CLAY_UI, (id, type) -> {
            var opt = res.getResource(id);
            if (opt.isEmpty()) throw new RuntimeException("Shader not found: " + id);

            try (var in = opt.get().getInputStream()) {
                return IOUtils.toString(in, StandardCharsets.UTF_8);
            } catch (IOException e) {
                throw new RuntimeException("Failed to load shader: " + id, e);
            }
        });
    }
}
