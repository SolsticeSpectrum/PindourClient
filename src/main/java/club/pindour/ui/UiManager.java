package club.pindour.ui;

import club.pindour.ui.render.UiRenderer;

import com.mojang.blaze3d.platform.Window;
import com.mojang.blaze3d.platform.cursor.CursorType;
import net.minecraft.client.Minecraft;
import org.lwjgl.glfw.GLFW;

import java.util.HashMap;

import java.util.List;

public class UiManager {
    
    private static UiManager instance;
    
    // 0=arrow, 1=h-resize, 2=v-resize, 3=crosshair, 4=move
    private static final int[] CURSOR_SHAPES = {
        GLFW.GLFW_ARROW_CURSOR,
        GLFW.GLFW_HRESIZE_CURSOR,
        GLFW.GLFW_VRESIZE_CURSOR,
        GLFW.GLFW_CROSSHAIR_CURSOR,
        GLFW.GLFW_HAND_CURSOR,
    };

    private final HashMap<Integer, Long> cursorCache = new HashMap<>();
    private int lastCursorType = -1;

    private UiBridge     bridge;
    private UiRenderer   renderer;
    private boolean      visible;
    private boolean      init;
    private float        scroll;
    private long         lastNs;

    public static UiManager getInstance() {
        if (instance == null) instance = new UiManager();
        return instance;
    }

    private void init() {
        if (init) return;

        Minecraft mc = Minecraft.getInstance();
        if (mc.getWindow() == null) return;

        int w = mc.getWindow().getGuiScaledWidth();
        int h = mc.getWindow().getGuiScaledHeight();

        bridge = new UiBridge();
        bridge.init(w, h);

        renderer = new UiRenderer();
        init = true;
    }

    public void toggle() {
        visible = !visible;

        Minecraft mc = Minecraft.getInstance();
        if (mc != null && mc.getWindow() != null) {
            Window window = mc.getWindow();
            window.setAllowCursorChanges(!visible);
            if (visible) {
                window.selectCursor(CursorType.DEFAULT);
            } else {
                // Reset cursor to default when closing GUI
                GLFW.glfwSetCursor(window.handle(), 0L);
                lastCursorType = -1;
            }
        }
    }

    public boolean isVisible() {
        return visible;
    }

    public void scroll(double delta) {
        scroll += (float) delta * 20.0f;
    }

    public void render() {
        if (!visible) return;
        if (!init) init();
        if (bridge == null || renderer == null) return;

        Minecraft mc = Minecraft.getInstance();
        Window window = mc.getWindow();

        long now = System.nanoTime();
        float dt = lastNs == 0
            ? 1.0f / 60.0f
            : (now - lastNs) / 1_000_000_000.0f;
        lastNs = now;

        int width  = window.getGuiScaledWidth();
        int height = window.getGuiScaledHeight();
        double scale = window.getGuiScale();

        float mouseX = (float) (mc.mouseHandler.xpos() / scale);
        float mouseY = (float) (mc.mouseHandler.ypos() / scale);
        boolean mouseDown = GLFW.glfwGetMouseButton(window.handle(), 
                            GLFW.GLFW_MOUSE_BUTTON_LEFT) == GLFW.GLFW_PRESS;

        float scrollY = scroll;
        scroll = 0.0f;

        List<RenderCmd> cmds = bridge.updateAndGetCommands(
            width, height, mouseX, mouseY,
            mouseDown, scrollY, dt
        );
        if (!cmds.isEmpty()) renderer.render(cmds);

        // Update cursor
        int cursorType = bridge.getCursorType(mouseX, mouseY);
        if (cursorType != lastCursorType) {
            lastCursorType = cursorType;
            long glfwCursor = cursorType == 0 ? 0L
                : cursorCache.computeIfAbsent(cursorType, t ->
                    GLFW.glfwCreateStandardCursor(CURSOR_SHAPES[t]));
            GLFW.glfwSetCursor(window.handle(), glfwCursor);
        }
    }

    public void destroy() {
        if (bridge != null) {
            bridge.destroy();
            bridge = null;
        }
        if (renderer != null) {
            renderer.destroy();
            renderer = null;
        }

        Minecraft mc = Minecraft.getInstance();
        if (mc != null && mc.getWindow() != null) {
            mc.getWindow().setAllowCursorChanges(true);
            GLFW.glfwSetCursor(mc.getWindow().handle(), 0L);
        }

        cursorCache.values().forEach(GLFW::glfwDestroyCursor);
        cursorCache.clear();
        lastCursorType = -1;

        lastNs = 0;
        scroll = 0.0f;
    }
}
