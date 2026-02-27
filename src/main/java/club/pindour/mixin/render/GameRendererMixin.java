package club.pindour.mixin.render;

import club.pindour.event.render.RenderBridge;
import club.pindour.render.pipeline.RenderPipelines;
import club.pindour.render.RenderState;
import club.pindour.render.Renderer2d;
import club.pindour.render.Renderer3d;

import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.client.Camera;
import net.minecraft.client.DeltaTracker;
import net.minecraft.client.Minecraft;
import net.minecraft.client.renderer.GameRenderer;
import net.minecraft.world.phys.Vec3;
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

    @Unique private Renderer3d renderer3d;
    @Unique private Renderer3d rendererDe;
    @Unique private Renderer2d renderer2d;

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
        if (renderer3d == null) renderer3d = new Renderer3d(RenderPipelines.WORLD_LINES,       RenderPipelines.WORLD_TRI);
        if (rendererDe == null) rendererDe = new Renderer3d(RenderPipelines.WORLD_LINES_DEPTH, RenderPipelines.WORLD_TRI_DEPTH);
        if (renderer2d == null) renderer2d = new Renderer2d();

        float tickDelta = deltaTracker.getGameTimeDeltaPartialTick(true);
        RenderState.proj.set(projectionMatrix);
        RenderState.rendering3d = true;

        RenderSystem.getModelViewStack().pushMatrix().mul(modelViewMatrix);

        renderer3d.begin();
        rendererDe.begin();

        RenderBridge.onRender3d(renderer3d, rendererDe, tickDelta);

        renderer3d.render();
        rendererDe.render();
        RenderSystem.getModelViewStack().popMatrix();

        RenderState.rendering3d = false;

        int ww = minecraft.getWindow().getGuiScaledWidth();
        int wh = minecraft.getWindow().getGuiScaledHeight();

        Matrix4f ortho = new Matrix4f().setOrtho2D(0, ww, wh, 0);
        RenderState.proj.set(ortho);

        renderer2d.begin();
        
        Vec3 pos = mainCamera.position();
        RenderBridge.onRender2d(renderer2d, tickDelta, projectionMatrix, modelViewMatrix,
                                pos.x, pos.y, pos.z, ww, wh);

        renderer2d.render();
    }
}
