package club.pindour.event.render;

import club.pindour.render.Renderer3d;

import org.joml.Matrix4f;

public class Render3dEvent {
    private static final Render3dEvent INSTANCE = new Render3dEvent();

    public Matrix4f matrices;
    public Renderer3d renderer;
    public Renderer3d depthRenderer;
    public double frameTime;
    public float tickDelta;
    public double offsetX, offsetY, offsetZ;

    private Render3dEvent() {}

    public static Render3dEvent get(
        Matrix4f matrices,
        Renderer3d renderer,
        Renderer3d depthRenderer,
        float tickDelta,
        double offsetX,
        double offsetY,
        double offsetZ,
        double frameTime
    ) {
        INSTANCE.matrices = matrices;
        INSTANCE.renderer = renderer;
        INSTANCE.depthRenderer = depthRenderer;
        INSTANCE.tickDelta = tickDelta;
        INSTANCE.offsetX = offsetX;
        INSTANCE.offsetY = offsetY;
        INSTANCE.offsetZ = offsetZ;
        INSTANCE.frameTime = frameTime;
        return INSTANCE;
    }
}
