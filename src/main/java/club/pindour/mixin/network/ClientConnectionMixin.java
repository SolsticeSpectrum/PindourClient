package club.pindour.mixin.network;

import club.pindour.Client;
import club.pindour.event.packet.PacketEvent;

import io.netty.channel.ChannelHandlerContext;
import io.netty.channel.ChannelFutureListener;
import net.minecraft.network.Connection;
import net.minecraft.network.PacketListener;
import net.minecraft.network.protocol.Packet;
import net.minecraft.network.protocol.game.ClientGamePacketListener;
import net.minecraft.network.protocol.game.ClientboundBundlePacket;
import org.jetbrains.annotations.Nullable;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import java.util.Iterator;

@Mixin(Connection.class)
public abstract class ClientConnectionMixin {
    @Inject(
        method = "channelRead0",
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/network/Connection;genericsFtw(Lnet/minecraft/network/protocol/Packet;Lnet/minecraft/network/PacketListener;)V",
            shift = At.Shift.BEFORE
        ),
        cancellable = true
    )
    private void onHandlePacket(ChannelHandlerContext ctx, Packet<?> packet, CallbackInfo info) {
        if (packet instanceof ClientboundBundlePacket bundle) {
            Iterable<Packet<? super ClientGamePacketListener>> packets = bundle.subPackets();
            Iterator<Packet<? super ClientGamePacketListener>> it = packets.iterator();
            while (it.hasNext()) {
                Packet<?> p = it.next();
                if (Client.EVENT_BUS.post(new PacketEvent.Receive(p, (Connection) (Object) this)).isCancelled()) {
                    try {
                        it.remove();
                    } catch (UnsupportedOperationException ignored) {
                        info.cancel();
                        return;
                    }
                }
            }
        } else if (Client.EVENT_BUS.post(new PacketEvent.Receive(packet, (Connection) (Object) this)).isCancelled()) info.cancel();
    }

    @Inject(method = "send(Lnet/minecraft/network/protocol/Packet;Lio/netty/channel/ChannelFutureListener;)V", at = @At("HEAD"), cancellable = true)
    private void onSendPacket(Packet<?> packet, @Nullable ChannelFutureListener listener, CallbackInfo info) {
        if (Client.EVENT_BUS.post(new PacketEvent.Send(packet, (Connection) (Object) this)).isCancelled()) {
            info.cancel();
        }
    }

    @Inject(method = "send(Lnet/minecraft/network/protocol/Packet;Lio/netty/channel/ChannelFutureListener;)V", at = @At("TAIL"))
    private void onSendPacketTail(Packet<?> packet, @Nullable ChannelFutureListener listener, CallbackInfo info) {
        Client.EVENT_BUS.post(new PacketEvent.Sent(packet, (Connection) (Object) this));
    }
}
