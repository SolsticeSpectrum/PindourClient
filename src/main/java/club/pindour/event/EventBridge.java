package club.pindour.event;

import club.pindour.Client;
import club.pindour.event.render.Render3dEvent;
import club.pindour.event.world.TickEvent;
import club.pindour.render.Color;
import club.pindour.render.RenderCmd3d;
import club.pindour.render.Renderer3d;

import meteordevelopment.orbit.EventHandler;
import net.minecraft.client.Minecraft;

import java.util.List;

public class EventBridge {
    
    private static boolean init;
    private static final Minecraft mc = Minecraft.getInstance();

    private static native void nativeOnTick(Object player, Object world, Object options);
    private static native List<RenderCmd3d> nativeOnRender3d(Object player, Object world, Object options, float tickDelta);

    public static void init() {
        if (init) return;
        Client.EVENT_BUS.subscribe(EventBridge.class);
        init = true;
        Client.LOGGER.info("EventBridge initialized");
    }

    public static void shutdown() {
        if (!init) return;
        Client.EVENT_BUS.unsubscribe(EventBridge.class);
        init = false;
    }

    @EventHandler
    private static void onTickPre(TickEvent.Pre event) {
        if (mc.player == null || mc.level == null) return;
        nativeOnTick(mc.player, mc.level, mc.options);
    }

    @EventHandler
    private static void onRender3d(Render3dEvent event) {
        if (mc.player == null || mc.level == null) return;

        Renderer3d renderer = event.renderer;
        Renderer3d depthRenderer = event.depthRenderer;

        List<RenderCmd3d> cmds = nativeOnRender3d(mc.player, mc.level, mc.options, event.tickDelta);

        for (RenderCmd3d cmd : cmds) {
            Renderer3d r = cmd.depth ? depthRenderer : renderer;
            Color c = new Color(cmd.r, cmd.g, cmd.b, cmd.a);

            if (cmd.typ == 0)
                r.line(cmd.x1, cmd.y1, cmd.z1, cmd.x2, cmd.y2, cmd.z2, c);
        }
    }
}
