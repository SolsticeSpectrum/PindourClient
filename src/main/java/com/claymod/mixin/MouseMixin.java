package com.claymod.mixin;

import com.claymod.ClayUIManager;
import net.minecraft.client.Mouse;
import net.minecraft.client.input.MouseInput;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

@Mixin(Mouse.class)
public class MouseMixin {
    @Inject(method = "onMouseButton", at = @At("HEAD"), cancellable = true)
    private void onMouseButton(long window, MouseInput button, int action, CallbackInfo ci) {
        ClayUIManager mgr = ClayUIManager.getInstance();
        if (mgr.isVisible()) {
            ci.cancel();
        }
    }

    @Inject(method = "onMouseScroll", at = @At("HEAD"), cancellable = true)
    private void onScroll(long window, double horizontal, double vertical, CallbackInfo ci) {
        ClayUIManager mgr = ClayUIManager.getInstance();
        if (mgr.isVisible()) {
            mgr.scroll(vertical);
            ci.cancel();
        }
    }
}
