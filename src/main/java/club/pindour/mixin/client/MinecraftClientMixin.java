package club.pindour.mixin.client;

import club.pindour.event.world.TickBridge;
import club.pindour.ui.UiManager;
import net.minecraft.client.Minecraft;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Minecraft.class)
public class MinecraftClientMixin {
    @Inject(at = @At("HEAD"), method = "tick")
    private void onPreTick(CallbackInfo info) {
        TickBridge.onTick();
    }

    @Inject(
        method = "runTick",
        at = @At(
            value = "INVOKE",
            target = "Lcom/mojang/blaze3d/pipeline/RenderTarget;blitToScreen()V",
            shift = At.Shift.AFTER
        )
    )
    private void onRenderAfterBlit(boolean advanceGameTime, CallbackInfo ci) {
        UiManager mgr = UiManager.getInstance();
        if (!mgr.isVisible()) return;
        mgr.render();
    }
}
