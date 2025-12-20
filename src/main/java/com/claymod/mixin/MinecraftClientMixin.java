package com.claymod.mixin;

import com.claymod.ClayMod;
import com.claymod.ClayUIManager;
import com.claymod.events.TickEvent;
import net.minecraft.client.MinecraftClient;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(MinecraftClient.class)
public class MinecraftClientMixin {
    @Inject(at = @At("HEAD"), method = "tick")
    private void onPreTick(CallbackInfo info) {
        ClayMod.EVENT_BUS.post(TickEvent.Pre.get());
    }

    @Inject(at = @At("TAIL"), method = "tick")
    private void onPostTick(CallbackInfo info) {
        ClayMod.EVENT_BUS.post(TickEvent.Post.get());
    }

    @Inject(
        method = "render",
        at = @At(
            value = "INVOKE",
            target = "Lnet/minecraft/client/gl/Framebuffer;blitToScreen()V",
            shift = At.Shift.AFTER
        )
    )
    private void onRenderAfterBlit(boolean tick, CallbackInfo ci) {
        ClayUIManager manager = ClayUIManager.getInstance();
        if (!manager.isVisible()) return;
        manager.render();
    }
}
