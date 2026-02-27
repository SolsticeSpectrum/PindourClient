package club.pindour.event.packet;

import net.minecraft.client.Minecraft;
import net.minecraft.network.protocol.Packet;

public class PacketBridge {

    private static final Minecraft mc = Minecraft.getInstance();

    private static native boolean nativeOnPacketReceive(Object player, Object world, Object options, String packetClass);
    private static native boolean nativeOnPacketSend(Object player, Object world, Object options, String packetClass);

    public static boolean onPacketReceive(Packet<?> packet) {
        if (mc.player == null || mc.level == null) return false;
        return nativeOnPacketReceive(mc.player, mc.level, mc.options, packet.getClass().getSimpleName());
    }

    public static boolean onPacketSend(Packet<?> packet) {
        if (mc.player == null || mc.level == null) return false;
        return nativeOnPacketSend(mc.player, mc.level, mc.options, packet.getClass().getSimpleName());
    }
}
