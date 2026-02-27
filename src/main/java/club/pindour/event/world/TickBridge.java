package club.pindour.event.world;

import net.minecraft.client.Minecraft;

public class TickBridge {

    private static final Minecraft mc = Minecraft.getInstance();

    private static native void nativeOnTick(Object player, Object world, Object options);

    public static void onTick() {
        if (mc.player == null || mc.level == null) return;
        nativeOnTick(mc.player, mc.level, mc.options);
    }
}
