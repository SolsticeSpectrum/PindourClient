package club.pindour.event.packet;

import net.minecraft.network.protocol.Packet;

public class PacketBridge {

    // VGUI2 standalone - no packet interception needed for UI
    public static boolean onPacketReceive(Packet<?> packet) {
        return false;
    }

    public static boolean onPacketSend(Packet<?> packet) {
        return false;
    }
}
