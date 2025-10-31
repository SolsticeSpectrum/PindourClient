package com.claymod;

import net.minecraft.client.MinecraftClient;
import java.util.List;

public class ClayUIManager {
    private static ClayUIManager instance;
    private ClayRenderer renderer;
    private ClayOpenGLRenderer glRenderer;
    private boolean visible;
    private boolean initialized;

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
    }

    public boolean isVisible() {
        return visible;
    }

    public void render() {
        if (!visible) return;
        if (!initialized) init();
        if (renderer == null || glRenderer == null) return;

        List<ClayRenderer.RenderCmd> cmds = renderer.updateAndGetCommands();
        if (!cmds.isEmpty()) glRenderer.render(cmds);
    }

    public void destroy() {
        if (renderer != null) {
            renderer.destroy();
            renderer = null;
        }
    }
}
