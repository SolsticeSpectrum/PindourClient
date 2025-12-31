package club.pindour.mixin.render;

import club.pindour.Client;
import club.pindour.event.render.Render3dEvent;
import club.pindour.render.pipeline.RenderPipelines;
import club.pindour.render.RenderState;
import club.pindour.render.Renderer3d;

import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.GameRenderer;
import org.joml.Matrix4f;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.Unique;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;
import com.llamalad7.mixinextras.sugar.Local;

@Mixin(GameRenderer.class)
public abstract class GameRendererMixin {
    @Shadow private Minecraft minecraft;
    @Shadow private Camera mainCamera;

    @Unique private Renderer3d renderer;
    @Unique private Renderer3d depthRenderer;

    @Inject(
        method = "renderLevel",
        at = @At(
            value = "INVOKE_STRING",
            target = "Lnet/minecraft/util/profiling/ProfilerFiller;popPush(Ljava/lang/String;)V",
            args = {"ldc=hand"},
            shift = At.Shift.BEFORE
        )
    )
    private void onRenderLevel(
        DeltaTracker deltaTracker,
        CallbackInfo info,
        @Local(ordinal = 0) Matrix4f projectionMatrix,
        @Local(ordinal = 1) Matrix4f modelViewMatrix
    ) {
        if (renderer == null) renderer = new Renderer3d(RenderPipelines.WORLD_LINES, RenderPipelines.WORLD_TRI);
        if (depthRenderer == null) depthRenderer = new Renderer3d(RenderPipelines.WORLD_LINES_DEPTH, RenderPipelines.WORLD_TRI_DEPTH);

        float tickDelta = deltaTracker.getGameTimeDeltaPartialTick(true);
        RenderState.proj.set(projectionMatrix);
        RenderState.rendering3d = true;
        double frameTime = minecraft.getDeltaTracker().getRealtimeDeltaTicks();

        RenderSystem.getModelViewStack().pushMatrix().mul(modelViewMatrix);

        renderer.begin();
        depthRenderer.begin();

        Client.EVENT_BUS.post(Render3dEvent.get(
            modelViewMatrix,
            renderer,
            depthRenderer,
            tickDelta,
            mainCamera.position().x,
            mainCamera.position().y,
            mainCamera.position().z,
            frameTime
        ));

        renderer.render();
        depthRenderer.render();
        RenderSystem.getModelViewStack().popMatrix();

        RenderState.rendering3d = false;
    }
}
