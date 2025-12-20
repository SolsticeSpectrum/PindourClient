package com.claymod;

import net.minecraft.client.MinecraftClient;
import net.minecraft.client.util.Window;
import org.lwjgl.BufferUtils;
import org.lwjgl.nanovg.NVGColor;
import org.lwjgl.nanovg.NVGPaint;
import org.lwjgl.system.MemoryStack;

import java.nio.ByteBuffer;
import java.util.List;

import static org.lwjgl.nanovg.NanoVG.*;
import static org.lwjgl.nanovg.NanoVGGL3.*;
import static org.lwjgl.opengl.GL11.*;
import static org.lwjgl.opengl.GL15.GL_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL15.GL_ELEMENT_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL20.*;
import static org.lwjgl.opengl.GL30.*;

/**
 * NanoVG-based renderer for Clay UI commands.
 * Acts as a pure rendering bridge - no UI logic here.
 */
public class ClayOpenGLRenderer {
    // Command types (must match Rust lib.rs cmd_type values)
    private static final int CMD_RECTANGLE = 1;
    private static final int CMD_BORDER = 2;
    private static final int CMD_IMAGE = 3;
    private static final int CMD_SCISSOR_START = 4;
    private static final int CMD_SCISSOR_END = 5;
    private static final int CMD_TEXT = 6;

    // Image IDs start at 1 (0 means no image)
    private static final int IMAGE_AVATAR_BASE = 1;

    private long vg = 0L;
    private final NVGColor color = NVGColor.create();
    private final NVGPaint paint = NVGPaint.create();
    private final GLState glState = new GLState();
    private int fontId = -1;
    private ByteBuffer fontData;
    private int[] avatarImages;
    private ByteBuffer[] avatarImageData;
    private int scissorDepth;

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
        scissorDepth = 0;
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
                    nvgSave(vg);
                    if (scissorDepth > 0) {
                        nvgIntersectScissor(vg, c.x, c.y, c.w, c.h);
                    } else {
                        nvgScissor(vg, c.x, c.y, c.w, c.h);
                    }
                    scissorDepth++;
                    break;
                case CMD_SCISSOR_END:
                    if (scissorDepth > 0) {
                        nvgRestore(vg);
                        scissorDepth--;
                    }
                    break;
                default:
                    break;
            }
        }
        while (scissorDepth > 0) {
            nvgRestore(vg);
            scissorDepth--;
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
            byte[] fontBytes = ClayRenderer.getFontData();
            if (fontBytes.length == 0) {
                throw new IllegalStateException("Font data missing from native");
            }
            fontData = toByteBuffer(fontBytes);
            fontId = nvgCreateFontMem(vg, "clay-ui", fontData, false);
            if (fontId == -1) {
                throw new IllegalStateException("Failed to create NanoVG font");
            }
        }

        if (avatarImages == null) {
            int count = ClayRenderer.getImageCount();
            if (count <= 0) {
                throw new IllegalStateException("No avatar images provided by native");
            }
            avatarImages = new int[count];
            avatarImageData = new ByteBuffer[count];
            for (int i = 0; i < count; i++) {
                int imageId = IMAGE_AVATAR_BASE + i;
                byte[] bytes = ClayRenderer.getImageData(imageId);
                if (bytes.length == 0) {
                    throw new IllegalStateException("Missing avatar bytes for id " + imageId);
                }
                avatarImageData[i] = toByteBuffer(bytes);
                int image = nvgCreateImageMem(vg, 0, avatarImageData[i]);
                if (image <= 0) {
                    throw new IllegalStateException("Failed to create NanoVG image: " + imageId);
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
        nvgTextAlign(vg, NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, color));
        int lines = 1;
        for (int i = 0; i < c.text.length(); i++) {
            if (c.text.charAt(i) == '\n') lines++;
        }

        try (MemoryStack stack = MemoryStack.stackPush()) {
            java.nio.FloatBuffer asc = stack.mallocFloat(1);
            java.nio.FloatBuffer desc = stack.mallocFloat(1);
            java.nio.FloatBuffer lineh = stack.mallocFloat(1);
            nvgTextMetrics(vg, asc, desc, lineh);
            float ascender = asc.get(0);
            float descender = desc.get(0);

            float textHeight = (lines - 1) * lineHeight + (ascender - descender);
            float baseY = c.y + (c.h - textHeight) * 0.5f + ascender;

            if (lines == 1) {
                nvgText(vg, c.x, baseY, c.text);
            } else {
                int start = 0;
                float y = baseY;
                for (int i = 0; i <= c.text.length(); i++) {
                    if (i == c.text.length() || c.text.charAt(i) == '\n') {
                        if (i > start) {
                            nvgText(vg, c.x, y, c.text.substring(start, i));
                        }
                        y += lineHeight;
                        start = i + 1;
                    }
                }
            }
        }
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

    private ByteBuffer toByteBuffer(byte[] bytes) {
        ByteBuffer data = BufferUtils.createByteBuffer(bytes.length);
        data.put(bytes);
        data.flip();
        return data;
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
