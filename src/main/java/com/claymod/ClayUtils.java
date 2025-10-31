package com.claymod;

import com.claymod.mixin.ProjectionMatrix2Accessor;
import com.mojang.blaze3d.systems.ProjectionType;
import com.mojang.blaze3d.systems.RenderSystem;
import net.minecraft.client.MinecraftClient;
import net.minecraft.client.render.ProjectionMatrix2;

public class ClayUtils {
    private static final MinecraftClient mc = MinecraftClient.getInstance();
    public static boolean rendering3D = true;

    private static final ProjectionMatrix2 matrix = new ProjectionMatrix2("clay-projection-matrix", -10, 100, true);

    public static void unscaledProjection() {
        float width = mc.getWindow().getFramebufferWidth();
        float height = mc.getWindow().getFramebufferHeight();

        RenderSystem.setProjectionMatrix(matrix.set(width, height), ProjectionType.ORTHOGRAPHIC);
        ClayRenderUtils.projection.set(((ProjectionMatrix2Accessor) matrix).clay$callGetMatrix(width, height));

        rendering3D = false;
    }

    public static void scaledProjection() {
        float width = (float) (mc.getWindow().getFramebufferWidth() / mc.getWindow().getScaleFactor());
        float height = (float) (mc.getWindow().getFramebufferHeight() / mc.getWindow().getScaleFactor());

        RenderSystem.setProjectionMatrix(matrix.set(width, height), ProjectionType.PERSPECTIVE);
        ClayRenderUtils.projection.set(((ProjectionMatrix2Accessor) matrix).clay$callGetMatrix(width, height));

        rendering3D = true;
    }
}
