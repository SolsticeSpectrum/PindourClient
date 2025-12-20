package club.pindour.event;

import club.pindour.Client;

import meteordevelopment.orbit.EventHandler;
import net.minecraft.client.Minecraft;

public class EventBridge {
    
    private static boolean    init;
    private static final Minecraft mc = Minecraft.getInstance();

    private static native void nativeOnTick(
        Object player,
        Object world,
        Object options
    );

    public static void init() {
        if (init) return;
        Client.EVENT_BUS.subscribe(EventBridge.class);
        init = true;
        Client.LOGGER.info("EventBridge initialized - Rust modules active");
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
}
