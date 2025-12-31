package club.pindour.render.pipeline;

import club.pindour.Client;

import com.mojang.blaze3d.pipeline.BlendFunction;
import com.mojang.blaze3d.pipeline.RenderPipeline;
import com.mojang.blaze3d.platform.DepthTestFunction;
import com.mojang.blaze3d.shaders.UniformType;
import com.mojang.blaze3d.vertex.DefaultVertexFormat;
import com.mojang.blaze3d.vertex.VertexFormat;
import net.minecraft.resources.Identifier;

public class RenderPipelines {
    private static final RenderPipeline.Snippet MESH_UNIFORMS = RenderPipeline.builder()
        .withUniform("MeshData", UniformType.UNIFORM_BUFFER)
        .buildSnippet();

    public static final RenderPipeline WORLD_LINES = RenderPipeline.builder(MESH_UNIFORMS)
        .withLocation(id("pipeline/world_lines"))
        .withVertexFormat(DefaultVertexFormat.POSITION_COLOR, VertexFormat.Mode.DEBUG_LINES)
        .withVertexShader(id("pos_color"))
        .withFragmentShader(id("pos_color"))
        .withDepthTestFunction(DepthTestFunction.NO_DEPTH_TEST)
        .withDepthWrite(false)
        .withBlend(BlendFunction.TRANSLUCENT)
        .withCull(false)
        .build();

    public static final RenderPipeline WORLD_TRI = RenderPipeline.builder(MESH_UNIFORMS)
        .withLocation(id("pipeline/world_tri"))
        .withVertexFormat(DefaultVertexFormat.POSITION_COLOR, VertexFormat.Mode.TRIANGLES)
        .withVertexShader(id("pos_color"))
        .withFragmentShader(id("pos_color"))
        .withDepthTestFunction(DepthTestFunction.NO_DEPTH_TEST)
        .withDepthWrite(false)
        .withBlend(BlendFunction.TRANSLUCENT)
        .withCull(false)
        .build();

    public static final RenderPipeline WORLD_LINES_DEPTH = RenderPipeline.builder(MESH_UNIFORMS)
        .withLocation(id("pipeline/world_lines_depth"))
        .withVertexFormat(DefaultVertexFormat.POSITION_COLOR, VertexFormat.Mode.DEBUG_LINES)
        .withVertexShader(id("pos_color"))
        .withFragmentShader(id("pos_color"))
        .withDepthTestFunction(DepthTestFunction.LEQUAL_DEPTH_TEST)
        .withDepthWrite(false)
        .withBlend(BlendFunction.TRANSLUCENT)
        .withCull(false)
        .build();

    public static final RenderPipeline WORLD_TRI_DEPTH = RenderPipeline.builder(MESH_UNIFORMS)
        .withLocation(id("pipeline/world_tri_depth"))
        .withVertexFormat(DefaultVertexFormat.POSITION_COLOR, VertexFormat.Mode.TRIANGLES)
        .withVertexShader(id("pos_color"))
        .withFragmentShader(id("pos_color"))
        .withDepthTestFunction(DepthTestFunction.LEQUAL_DEPTH_TEST)
        .withDepthWrite(false)
        .withBlend(BlendFunction.TRANSLUCENT)
        .withCull(false)
        .build();

    private static Identifier id(String path) {
        return Identifier.fromNamespaceAndPath(Client.MOD_ID, path);
    }
}
