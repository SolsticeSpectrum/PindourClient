package com.claymod.mixin;

import com.claymod.ClayUIManager;
import com.claymod.ClayUtils;
import net.minecraft.client.render.GameRenderer;
import net.minecraft.client.render.RenderTickCounter;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(GameRenderer.class)
public class GameRendererMixin {
    @Inject(method = "render", at = @At(value = "INVOKE", target = "Lnet/minecraft/client/gui/render/GuiRenderer;render(Lcom/mojang/blaze3d/buffers/GpuBufferSlice;)V", shift = At.Shift.AFTER))
    private void onRenderAfterGui(RenderTickCounter tickCounter, boolean tick, CallbackInfo ci) {
        ClayUIManager manager = ClayUIManager.getInstance();
        if (!manager.isVisible()) return;

        ClayUtils.unscaledProjection();

        manager.render();

        ClayUtils.scaledProjection();
    }
}
