package club.pindour.ui;

import club.pindour.ui.RenderCmd;

import java.util.List;

public class UiBridge {

    private long inst = -1;

    private static native long nativeInit(int width, int height);
    private static native List<RenderCmd> nativeRenderAndGetCommands(
        long inst, int width, int height,
        float mouseX, float mouseY, boolean mouseDown,
        float scrollY, float deltaTime
    );

    private static native byte[] nativeGetFontData();
    private static native int nativeGetImageCount();
    private static native byte[] nativeGetImageData(int imgId);
    private static native int  nativeGetCursorType(long inst, float mouseX, float mouseY);
    private static native void nativeDestroy(long inst);

    public void init(int w, int h) {
        inst = nativeInit(w, h);
    }

    public List<RenderCmd> updateAndGetCommands(
        int width, int height,
        float mouseX, float mouseY,
        boolean mouseDown, float scrollY,
        float deltaTime
    ) {
        if (inst == -1) return List.of();
        return nativeRenderAndGetCommands(
            inst, width, height,
            mouseX, mouseY, mouseDown,
            scrollY, deltaTime
        );
    }

    public void destroy() {
        if (inst != -1) {
            nativeDestroy(inst);
            inst = -1;
        }
    }

    public int getCursorType(float mouseX, float mouseY) {
        if (inst == -1) return 0;
        return nativeGetCursorType(inst, mouseX, mouseY);
    }

    public static byte[] getFontData() {
        return nativeGetFontData();
    }

    public static int getImageCount() {
        return nativeGetImageCount();
    }

    public static byte[] getImageData(int imgId) {
        return nativeGetImageData(imgId);
    }
}
