package com.claymod.mixin;

import com.claymod.ClayUIManager;
import net.minecraft.client.KeyboardHandler;
import net.minecraft.client.input.KeyEvent;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

import static org.lwjgl.glfw.GLFW.*;

@Mixin(KeyboardHandler.class)
public class KeyboardMixin {
    @Inject(method = "keyPress", at = @At("HEAD"))
    private void onKey(long handle, int action, KeyEvent event, CallbackInfo ci) {
        if (event.key() == GLFW_KEY_LEFT_SHIFT && action == GLFW_PRESS) {
            ClayUIManager.getInstance().toggle();
        }
    }
}
