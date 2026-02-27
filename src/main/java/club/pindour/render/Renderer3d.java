package club.pindour.render;

import club.pindour.render.mesh.MeshBuilder;
import club.pindour.render.mesh.MeshRenderer;

import com.mojang.blaze3d.pipeline.RenderPipeline;
import net.minecraft.client.Minecraft;
import org.joml.Matrix4f;

public class Renderer3d {
    public final MeshBuilder lines;
    public final MeshBuilder tris;

    private final RenderPipeline linePipe;
    private final RenderPipeline triPipe;

    public Renderer3d(RenderPipeline lines, RenderPipeline tris) {
        this.lines    = new MeshBuilder(lines);
        this.tris     = new MeshBuilder(tris);
        this.linePipe = lines;
        this.triPipe  = tris;
    }

    public void begin() {
        lines.begin();
        tris.begin();
    }

    public void render(Matrix4f matrix) {
        MeshRenderer.begin()
            .attachments(Minecraft.getInstance().getMainRenderTarget())
            .pipeline(linePipe)
            .mesh(lines, matrix)
            .end();

        MeshRenderer.begin()
            .attachments(Minecraft.getInstance().getMainRenderTarget())
            .pipeline(triPipe)
            .mesh(tris, matrix)
            .end();
    }

    public void render() {
        MeshRenderer.begin()
            .attachments(Minecraft.getInstance().getMainRenderTarget())
            .pipeline(linePipe)
            .mesh(lines)
            .end();

        MeshRenderer.begin()
            .attachments(Minecraft.getInstance().getMainRenderTarget())
            .pipeline(triPipe)
            .mesh(tris)
            .end();
    }

    public void line(double x1, double y1, double z1, double x2, double y2, double z2, Color c) {
        lines.ensureLineCap();
        lines.line(
            lines.vec3(x1, y1, z1).color(c).next(),
            lines.vec3(x2, y2, z2).color(c).next()
        );
    }

    public void quad(
        double x1, double y1, double z1,
        double x2, double y2, double z2,
        double x3, double y3, double z3,
        double x4, double y4, double z4,
        Color c
    ) {
        tris.ensureQuadCap();
        tris.quad(
            tris.vec3(x1, y1, z1).color(c).next(),
            tris.vec3(x2, y2, z2).color(c).next(),
            tris.vec3(x3, y3, z3).color(c).next(),
            tris.vec3(x4, y4, z4).color(c).next()
        );
    }
}
