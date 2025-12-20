package com.claymod;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.gui.cursor.StandardCursors;
import net.minecraft.client.util.Window;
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

        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc.getWindow() == null) return;

        int w = mc.getWindow().getScaledWidth();
        int h = mc.getWindow().getScaledHeight();

        renderer = new ClayRenderer();
        renderer.init(w, h);
        glRenderer = new ClayOpenGLRenderer();
        initialized = true;
    }

    public void toggle() {
        visible = !visible;
        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc != null && mc.getWindow() != null) {
            Window window = mc.getWindow();
            window.setAllowCursorChanges(!visible);
            if (visible) {
                window.setCursor(StandardCursors.ARROW);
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

        MinecraftClient mc = MinecraftClient.getInstance();
        Window window = mc.getWindow();

        long now = System.nanoTime();
        float deltaSeconds = lastFrameTimeNs == 0 ? 1.0f / 60.0f : (now - lastFrameTimeNs) / 1_000_000_000.0f;
        lastFrameTimeNs = now;

        int width = window.getScaledWidth();
        int height = window.getScaledHeight();
        double scale = window.getScaleFactor();
        float mouseX = (float) (mc.mouse.getX() / scale);
        float mouseY = (float) (mc.mouse.getY() / scale);
        boolean mouseDown = GLFW.glfwGetMouseButton(window.getHandle(), GLFW.GLFW_MOUSE_BUTTON_LEFT) == GLFW.GLFW_PRESS;

        float scrollX = 0.0f;
        float scrollY = scrollDelta;
        scrollDelta = 0.0f;

        List<ClayRenderCmd> cmds = renderer.updateAndGetCommands(
            width,
            height,
            mouseX,
            mouseY,
            mouseDown,
            scrollX,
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
        MinecraftClient mc = MinecraftClient.getInstance();
        if (mc != null && mc.getWindow() != null) {
            mc.getWindow().setAllowCursorChanges(true);
        }
        lastFrameTimeNs = 0;
        scrollDelta = 0.0f;
    }
}
