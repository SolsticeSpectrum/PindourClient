package com.claymod;

import com.claymod.events.TickEvent;
import meteordevelopment.orbit.EventHandler;
import net.minecraft.client.Minecraft;

/**
 * Bridge between Java game events and Rust module system.
 * Passes game objects directly to Rust for manipulation.
 */
public class EventBridge {
    private static boolean initialized = false;
    private static final Minecraft mc = Minecraft.getInstance();

    // Native method - passes game objects directly
    private static native void nativeOnTick(
        Object player,  // LocalPlayer
        Object level,   // ClientLevel
        Object options  // Options
    );

    public static void init() {
        if (initialized) return;
        ClayMod.EVENT_BUS.subscribe(EventBridge.class);
        initialized = true;
        ClayMod.LOGGER.info("EventBridge initialized - Rust modules active");
    }

    public static void shutdown() {
        if (!initialized) return;
        ClayMod.EVENT_BUS.unsubscribe(EventBridge.class);
        initialized = false;
    }

    @EventHandler
    private static void onTickPre(TickEvent.Pre event) {
        if (mc.player == null || mc.level == null) return;

        // Pass objects directly to Rust
        nativeOnTick(mc.player, mc.level, mc.options);
    }
}
