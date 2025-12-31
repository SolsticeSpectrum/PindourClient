package club.pindour.render;

import org.joml.Matrix4f;

public class RenderState {
    public static Matrix4f proj = new Matrix4f();
    public static boolean rendering3d;

    private RenderState() {}
}
