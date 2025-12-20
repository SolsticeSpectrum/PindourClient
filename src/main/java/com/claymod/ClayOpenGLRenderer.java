package com.claymod;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.util.Window;
import org.lwjgl.BufferUtils;
import org.lwjgl.nanovg.NVGColor;
import org.lwjgl.nanovg.NVGPaint;

import java.io.ByteArrayOutputStream;
import java.io.IOException;
import java.io.InputStream;
import java.nio.ByteBuffer;
import java.util.List;

import static org.lwjgl.nanovg.NanoVG.*;
import static org.lwjgl.nanovg.NanoVGGL3.*;
import static org.lwjgl.opengl.GL11.*;
import static org.lwjgl.opengl.GL15.GL_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL15.GL_ELEMENT_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL20.*;
import static org.lwjgl.opengl.GL30.*;

public class ClayOpenGLRenderer {
    private static final int CMD_RECTANGLE = 1;
    private static final int CMD_BORDER = 2;
    private static final int CMD_IMAGE = 3;
    private static final int CMD_SCISSOR_START = 4;
    private static final int CMD_SCISSOR_END = 5;
    private static final int CMD_TEXT = 6;

    private static final int IMAGE_AVATAR_BASE = 1;
    private static final String[] AVATAR_PATHS = new String[] {
        "/assets/clay-mod/textures/avatars/avatar_01.png",
        "/assets/clay-mod/textures/avatars/avatar_02.png",
        "/assets/clay-mod/textures/avatars/avatar_03.png",
        "/assets/clay-mod/textures/avatars/avatar_04.png",
        "/assets/clay-mod/textures/avatars/avatar_05.png",
        "/assets/clay-mod/textures/avatars/avatar_06.png",
        "/assets/clay-mod/textures/avatars/avatar_07.png",
        "/assets/clay-mod/textures/avatars/avatar_08.png"
    };

    private long vg = 0L;
    private final NVGColor color = NVGColor.create();
    private final NVGPaint paint = NVGPaint.create();
    private final GLState glState = new GLState();
    private int fontId = -1;
    private ByteBuffer fontData;
    private int[] avatarImages;
    private ByteBuffer[] avatarImageData;

    public void render(List<ClayRenderCmd> cmds) {
        if (cmds.isEmpty()) return;

        ensureContext();
        if (vg == 0L) return;
        ensureAssets();

        Window window = MinecraftClient.getInstance().getWindow();
        int ww = window.getScaledWidth();
        int wh = window.getScaledHeight();
        int fbw = window.getFramebufferWidth();
        float ratio = ww > 0 ? (float) fbw / (float) ww : 1.0f;

        glState.fetch();

        nvgBeginFrame(vg, (float) ww, (float) wh, ratio);
        for (ClayRenderCmd c : cmds) {
            switch (c.type) {
                case CMD_RECTANGLE:
                    renderRectangle(c);
                    break;
                case CMD_BORDER:
                    renderBorder(c);
                    break;
                case CMD_IMAGE:
                    renderImage(c);
                    break;
                case CMD_TEXT:
                    renderText(c);
                    break;
                case CMD_SCISSOR_START:
                    nvgScissor(vg, c.x, c.y, c.w, c.h);
                    break;
                case CMD_SCISSOR_END:
                    nvgResetScissor(vg);
                    break;
                default:
                    break;
            }
        }
        nvgEndFrame(vg);

        glState.restore();
    }

    public void destroy() {
        if (vg != 0L) {
            nvgDelete(vg);
            vg = 0L;
        }
    }

    private void ensureContext() {
        if (vg != 0L) return;
        vg = nvgCreate(NVG_ANTIALIAS | NVG_STENCIL_STROKES);
    }

    private void ensureAssets() {
        if (fontId != -1 && avatarImages != null) return;

        if (fontId == -1) {
            fontData = readResource("/assets/clay-mod/fonts/Roboto-Regular.ttf");
            fontId = nvgCreateFontMem(vg, "clay-ui", fontData, false);
            if (fontId == -1) {
                throw new IllegalStateException("Failed to create NanoVG font");
            }
        }

        if (avatarImages == null) {
            avatarImages = new int[AVATAR_PATHS.length];
            avatarImageData = new ByteBuffer[AVATAR_PATHS.length];
            for (int i = 0; i < AVATAR_PATHS.length; i++) {
                avatarImageData[i] = readResource(AVATAR_PATHS[i]);
                int image = nvgCreateImageMem(vg, 0, avatarImageData[i]);
                if (image <= 0) {
                    throw new IllegalStateException("Failed to create NanoVG image: " + AVATAR_PATHS[i]);
                }
                avatarImages[i] = image;
            }
        }
    }

    private void renderRectangle(ClayRenderCmd c) {
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, color));
        nvgFill(vg);
    }

    private void renderBorder(ClayRenderCmd c) {
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgStrokeColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, color));
        float stroke = Math.max(Math.max(c.bl, c.br), Math.max(c.bt, c.bb));
        nvgStrokeWidth(vg, stroke);
        nvgStroke(vg);
    }

    private void renderText(ClayRenderCmd c) {
        if (fontId == -1 || c.text == null || c.text.isEmpty()) return;
        nvgFontFaceId(vg, fontId);
        float fontSize = c.fontSize > 0 ? (float) c.fontSize : 16.0f;
        float lineHeight = c.lineHeight > 0 ? (float) c.lineHeight : fontSize;
        nvgFontSize(vg, fontSize);
        nvgTextLetterSpacing(vg, (float) c.letterSpacing);
        nvgTextLineHeight(vg, lineHeight);
        nvgTextAlign(vg, NVG_ALIGN_LEFT | NVG_ALIGN_TOP);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, color));
        nvgText(vg, c.x, c.y, c.text);
    }

    private void renderImage(ClayRenderCmd c) {
        int image = imageHandle(c.imageId);
        if (image <= 0) return;
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgImagePattern(vg, c.x, c.y, c.w, c.h, 0.0f, image, c.a, paint);
        nvgFillPaint(vg, paint);
        nvgFill(vg);
    }

    private int imageHandle(int imageId) {
        int index = imageId - IMAGE_AVATAR_BASE;
        if (avatarImages == null || index < 0 || index >= avatarImages.length) return -1;
        return avatarImages[index];
    }

    private ByteBuffer readResource(String path) {
        try (InputStream in = ClayOpenGLRenderer.class.getResourceAsStream(path)) {
            if (in == null) {
                throw new IOException("Resource not found: " + path);
            }
            ByteArrayOutputStream out = new ByteArrayOutputStream();
            byte[] buffer = new byte[8192];
            int read;
            while ((read = in.read(buffer)) != -1) {
                out.write(buffer, 0, read);
            }
            byte[] bytes = out.toByteArray();
            ByteBuffer data = BufferUtils.createByteBuffer(bytes.length);
            data.put(bytes);
            data.flip();
            return data;
        } catch (IOException e) {
            throw new RuntimeException("Failed to read resource: " + path, e);
        }
    }

    private static final class GLState {
        private final int[] viewport = new int[4];
        private final int[] scissor = new int[4];
        private final ByteBuffer depthMask = BufferUtils.createByteBuffer(1);
        private int arrayBuffer;
        private int elementArrayBuffer;
        private int currentProgram;
        private int boundVao;
        private int boundTex;
        private int blendSrcRgb;
        private int blendSrcAlpha;
        private int blendDstRgb;
        private int blendDstAlpha;
        private int blendEqRgb;
        private int blendEqAlpha;
        private boolean blendEnabled;
        private boolean cullEnabled;
        private boolean depthTestEnabled;
        private boolean scissorTestEnabled;
        private boolean depthMaskEnabled;

        void fetch() {
            glGetIntegerv(GL_VIEWPORT, viewport);
            glGetIntegerv(GL_SCISSOR_BOX, scissor);

            arrayBuffer = glGetInteger(GL_ARRAY_BUFFER_BINDING);
            elementArrayBuffer = glGetInteger(GL_ELEMENT_ARRAY_BUFFER_BINDING);

            currentProgram = glGetInteger(GL_CURRENT_PROGRAM);
            boundVao = glGetInteger(GL_VERTEX_ARRAY_BINDING);
            boundTex = glGetInteger(GL_TEXTURE_BINDING_2D);

            blendSrcRgb = glGetInteger(GL_BLEND_SRC_RGB);
            blendSrcAlpha = glGetInteger(GL_BLEND_SRC_ALPHA);
            blendDstRgb = glGetInteger(GL_BLEND_DST_RGB);
            blendDstAlpha = glGetInteger(GL_BLEND_DST_ALPHA);
            blendEqRgb = glGetInteger(GL_BLEND_EQUATION_RGB);
            blendEqAlpha = glGetInteger(GL_BLEND_EQUATION_ALPHA);

            blendEnabled = glIsEnabled(GL_BLEND);
            cullEnabled = glIsEnabled(GL_CULL_FACE);
            depthTestEnabled = glIsEnabled(GL_DEPTH_TEST);
            scissorTestEnabled = glIsEnabled(GL_SCISSOR_TEST);

            depthMask.clear();
            glGetBooleanv(GL_DEPTH_WRITEMASK, depthMask);
            depthMaskEnabled = depthMask.get(0) != 0;
        }

        void restore() {
            glViewport(viewport[0], viewport[1], viewport[2], viewport[3]);
            glScissor(scissor[0], scissor[1], scissor[2], scissor[3]);

            glBindBuffer(GL_ARRAY_BUFFER, arrayBuffer);
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, elementArrayBuffer);

            glUseProgram(currentProgram);
            glBindVertexArray(boundVao);
            glBindTexture(GL_TEXTURE_2D, boundTex);

            glBlendFuncSeparate(blendSrcRgb, blendDstRgb, blendSrcAlpha, blendDstAlpha);
            glBlendEquationSeparate(blendEqRgb, blendEqAlpha);

            setEnabled(GL_BLEND, blendEnabled);
            setEnabled(GL_CULL_FACE, cullEnabled);
            setEnabled(GL_DEPTH_TEST, depthTestEnabled);
            setEnabled(GL_SCISSOR_TEST, scissorTestEnabled);

            glDepthMask(depthMaskEnabled);
        }

        private void setEnabled(int cap, boolean enabled) {
            if (enabled) {
                glEnable(cap);
            } else {
                glDisable(cap);
            }
        }
    }
}
