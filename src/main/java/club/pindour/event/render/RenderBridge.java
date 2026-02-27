package club.pindour.event.render;

import club.pindour.render.Color;
import club.pindour.render.Renderer2d;
import club.pindour.render.Renderer3d;

import net.minecraft.client.Minecraft;
import org.joml.Matrix4f;

import java.nio.ByteBuffer;
import java.nio.ByteOrder;

public class RenderBridge {

    private static final int CMD_3D_SIZE = 32;
    private static final int CMD_2D_SIZE = 24;
    private static final Minecraft mc = Minecraft.getInstance();

    private static native byte[] nativeOnRender3d(Object player, Object world, Object options, float tickDelta);
    private static native byte[] nativeOnRender2d(Object player, Object world, Object options,
                                                  float tickDelta, byte[] matrices, int screenW, int screenH);

    public static void onRender3d(Renderer3d renderer, Renderer3d depthRenderer, float tickDelta) {
        if (mc.player == null || mc.level == null) return;

        byte[] buf = nativeOnRender3d(mc.player, mc.level, mc.options, tickDelta);
        dispatch3d(buf, renderer, depthRenderer);
    }

    public static void onRender2d(Renderer2d renderer, float tickDelta,
                                  Matrix4f proj, Matrix4f mv,
                                  double camX, double camY, double camZ,
                                  int screenW, int screenH) {
        if (mc.player == null || mc.level == null) return;

        byte[] matrices = packMatrices(proj, mv, camX, camY, camZ);
        byte[] buf = nativeOnRender2d(mc.player, mc.level, mc.options, tickDelta, matrices, screenW, screenH);
        dispatch2d(buf, renderer);
    }

    private static byte[] packMatrices(Matrix4f proj, Matrix4f mv,
                                       double camX, double camY, double camZ) {
        ByteBuffer buf = ByteBuffer.allocate(152).order(ByteOrder.LITTLE_ENDIAN);
        float[] arr = new float[16];

        proj.get(arr);
        for (float f : arr) buf.putFloat(f);

        mv.get(arr);
        for (float f : arr) buf.putFloat(f);

        buf.putDouble(camX);
        buf.putDouble(camY);
        buf.putDouble(camZ);

        return buf.array();
    }

    private static void dispatch3d(byte[] buf, Renderer3d renderer, Renderer3d depthRenderer) {
        if (buf == null || buf.length == 0) return;

        ByteBuffer bb = ByteBuffer.wrap(buf).order(ByteOrder.LITTLE_ENDIAN);
        int count = buf.length / CMD_3D_SIZE;

        for (int i = 0; i < count; i++) {
            int off = i * CMD_3D_SIZE;

            int typ       =  bb.get(off)     & 0xFF;
            boolean depth = (bb.get(off + 1) & 0xFF) != 0;
            int r         =  bb.get(off + 2) & 0xFF;
            int g         =  bb.get(off + 3) & 0xFF;
            int b         =  bb.get(off + 4) & 0xFF;
            int a         =  bb.get(off + 5) & 0xFF;

            float x1 = bb.getFloat(off + 8);
            float y1 = bb.getFloat(off + 12);
            float z1 = bb.getFloat(off + 16);
            float x2 = bb.getFloat(off + 20);
            float y2 = bb.getFloat(off + 24);
            float z2 = bb.getFloat(off + 28);

            Renderer3d target = depth ? depthRenderer : renderer;
            Color c = new Color(r, g, b, a);

            if (typ == 0)
                target.line(x1, y1, z1, x2, y2, z2, c);
        }
    }

    private static void dispatch2d(byte[] buf, Renderer2d renderer) {
        if (buf == null || buf.length == 0) return;

        ByteBuffer bb = ByteBuffer.wrap(buf).order(ByteOrder.LITTLE_ENDIAN);
        int count = buf.length / CMD_2D_SIZE;

        for (int i = 0; i < count; i++) {
            int off = i * CMD_2D_SIZE;

            int typ = bb.get(off) & 0xFF;
            int r   = bb.get(off + 1) & 0xFF;
            int g   = bb.get(off + 2) & 0xFF;
            int b   = bb.get(off + 3) & 0xFF;
            int a   = bb.get(off + 4) & 0xFF;

            float x = bb.getFloat(off + 8);
            float y = bb.getFloat(off + 12);
            float w = bb.getFloat(off + 16);
            float h = bb.getFloat(off + 20);

            Color c = new Color(r, g, b, a);

            if (typ == 0) renderer.quad(x, y, w, h, c);
            else          renderer.outline(x, y, w, h, c);
        }
    }
}
