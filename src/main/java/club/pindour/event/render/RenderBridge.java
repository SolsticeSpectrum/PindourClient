package club.pindour.event.render;

import club.pindour.render.Renderer2d;
import club.pindour.render.Renderer3d;

import org.joml.Matrix4f;

public class RenderBridge {

    // VGUI2 standalone - 3D/2D rendering is handled by Java side only
    // Native render bridges are not used (VGUI2 renders through UiBridge)

    public static void onRender3d(Renderer3d renderer, Renderer3d depthRenderer, float tickDelta) {
        // No native 3D rendering in VGUI2 standalone mode
    }

    public static void onRender2d(Renderer2d renderer, float tickDelta,
                                  Matrix4f proj, Matrix4f mv,
                                  double camX, double camY, double camZ,
                                  int screenW, int screenH) {
        // No native 2D rendering in VGUI2 standalone mode
    }
}
