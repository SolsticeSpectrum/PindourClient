package com.claymod;

import com.mojang.blaze3d.platform.Window;
import com.mojang.blaze3d.platform.cursor.CursorType;
import net.minecraft.client.Minecraft;
import org.lwjgl.glfw.GLFW;
import java.util.List;

public class ClayUIManager {
    private static ClayUIManager instance;
    private ClayRenderer renderer;
    private ClayOpenGLRenderer glRenderer;
    private boolean visible;
    private boolean initialized;
    private float scrollDelta;
    private long lastFrameTimeNs;

    public static ClayUIManager getInstance() {
        if (instance == null) instance = new ClayUIManager();
        return instance;
    }

    private void init() {
        if (initialized) return;

        Minecraft mc = Minecraft.getInstance();
        if (mc.getWindow() == null) return;

        int w = mc.getWindow().getGuiScaledWidth();
        int h = mc.getWindow().getGuiScaledHeight();

        renderer = new ClayRenderer();
        renderer.init(w, h);
        glRenderer = new ClayOpenGLRenderer();
        initialized = true;
    }

    public void toggle() {
        visible = !visible;
        Minecraft mc = Minecraft.getInstance();
        if (mc != null && mc.getWindow() != null) {
            Window window = mc.getWindow();
            window.setAllowCursorChanges(!visible);
            if (visible) {
                window.selectCursor(CursorType.DEFAULT);
            }
        }
    }

    public boolean isVisible() {
        return visible;
    }

    public void scroll(double delta) {
        scrollDelta += (float)delta * 20.0f;
    }

    public void render() {
        if (!visible) return;
        if (!initialized) init();
        if (renderer == null || glRenderer == null) return;

        Minecraft mc = Minecraft.getInstance();
        Window window = mc.getWindow();

        long now = System.nanoTime();
        float deltaSeconds = lastFrameTimeNs == 0 ? 1.0f / 60.0f : (now - lastFrameTimeNs) / 1_000_000_000.0f;
        lastFrameTimeNs = now;

        int width = window.getGuiScaledWidth();
        int height = window.getGuiScaledHeight();
        double scale = window.getGuiScale();
        float mouseX = (float) (mc.mouseHandler.xpos() / scale);
        float mouseY = (float) (mc.mouseHandler.ypos() / scale);
        boolean mouseDown = GLFW.glfwGetMouseButton(window.handle(), GLFW.GLFW_MOUSE_BUTTON_LEFT) == GLFW.GLFW_PRESS;

        float scrollY = scrollDelta;
        scrollDelta = 0.0f;

        List<ClayRenderCmd> cmds = renderer.updateAndGetCommands(
            width,
            height,
            mouseX,
            mouseY,
            mouseDown,
            scrollY,
            deltaSeconds
        );
        if (!cmds.isEmpty()) glRenderer.render(cmds);
    }

    public void destroy() {
        if (renderer != null) {
            renderer.destroy();
            renderer = null;
        }
        if (glRenderer != null) {
            glRenderer.destroy();
            glRenderer = null;
        }
        Minecraft mc = Minecraft.getInstance();
        if (mc != null && mc.getWindow() != null) {
            mc.getWindow().setAllowCursorChanges(true);
        }
        lastFrameTimeNs = 0;
        scrollDelta = 0.0f;
    }
}
