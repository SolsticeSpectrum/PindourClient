package club.pindour.render;

import club.pindour.render.mesh.MeshBuilder;
import club.pindour.render.mesh.MeshRenderer;
import club.pindour.render.pipeline.RenderPipelines;

import net.minecraft.client.Minecraft;

public class Renderer2d {
    private final MeshBuilder tris;
    private final MeshBuilder lines;

    public Renderer2d() {
        this.tris  = new MeshBuilder(RenderPipelines.WORLD_TRI);
        this.lines = new MeshBuilder(RenderPipelines.WORLD_LINES);
    }

    public void begin() {
        tris.begin();
        lines.begin();
    }

    public void quad(float x, float y, float w, float h, Color c) {
        tris.ensureQuadCap();
        tris.quad(
            tris.vec3(x,     y,     0).color(c).next(),
            tris.vec3(x + w, y,     0).color(c).next(),
            tris.vec3(x + w, y + h, 0).color(c).next(),
            tris.vec3(x,     y + h, 0).color(c).next()
        );
    }

    public void outline(float x, float y, float w, float h, Color c) {
        lines.ensureLineCap();
        lines.line(
            lines.vec3(x,     y,     0).color(c).next(),
            lines.vec3(x + w, y,     0).color(c).next()
        );
        lines.ensureLineCap();
        lines.line(
            lines.vec3(x + w, y,     0).color(c).next(),
            lines.vec3(x + w, y + h, 0).color(c).next()
        );
        lines.ensureLineCap();
        lines.line(
            lines.vec3(x + w, y + h, 0).color(c).next(),
            lines.vec3(x,     y + h, 0).color(c).next()
        );
        lines.ensureLineCap();
        lines.line(
            lines.vec3(x,     y + h, 0).color(c).next(),
            lines.vec3(x,     y,     0).color(c).next()
        );
    }

    public void render() {
        MeshRenderer.begin()
            .attachments(Minecraft.getInstance().getMainRenderTarget())
            .pipeline(RenderPipelines.WORLD_TRI)
            .mesh(tris)
            .end();

        MeshRenderer.begin()
            .attachments(Minecraft.getInstance().getMainRenderTarget())
            .pipeline(RenderPipelines.WORLD_LINES)
            .mesh(lines)
            .end();
    }
}
