package com.claymod;

import com.mojang.blaze3d.platform.Window;
import net.minecraft.client.Minecraft;
import org.lwjgl.BufferUtils;
import org.lwjgl.nanovg.NVGColor;
import org.lwjgl.nanovg.NVGPaint;
import org.lwjgl.system.MemoryStack;

import java.nio.ByteBuffer;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.lwjgl.nanovg.NanoVG.*;
import static org.lwjgl.nanovg.NanoVGGL3.*;
import static org.lwjgl.opengl.GL11.*;
import static org.lwjgl.opengl.GL15.GL_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL15.GL_ELEMENT_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL20.*;
import static org.lwjgl.opengl.GL30.*;

/**
 * NanoVG-based renderer for Clay UI commands.
 * Pure rendering bridge - all UI logic lives in Rust.
 */
public class ClayOpenGLRenderer {
    private static final int CMD_RECTANGLE = 1;
    private static final int CMD_BORDER = 2;
    private static final int CMD_IMAGE = 3;
    private static final int CMD_SCISSOR_START = 4;
    private static final int CMD_SCISSOR_END = 5;
    private static final int CMD_TEXT = 6;

    private long vg = 0L;
    private final NVGColor nvgColor = NVGColor.create();
    private final NVGPaint nvgPaint = NVGPaint.create();
    private final GLState glState = new GLState();

    // Asset caches - populated lazily from native
    private final Map<Integer, Integer> imageHandles = new HashMap<>();
    private final Map<Integer, ByteBuffer> imageBuffers = new HashMap<>();
    private final Map<Integer, Integer> fontHandles = new HashMap<>();
    private final Map<Integer, ByteBuffer> fontBuffers = new HashMap<>();

    private int scissorDepth;

    public void render(List<ClayRenderCmd> cmds) {
        if (cmds.isEmpty()) return;

        ensureContext();
        if (vg == 0L) return;
        ensureAssets();

        Window window = Minecraft.getInstance().getWindow();
        int ww = window.getGuiScaledWidth();
        int wh = window.getGuiScaledHeight();
        int fbw = window.getWidth();
        float ratio = ww > 0 ? (float) fbw / (float) ww : 1.0f;

        glState.save();

        nvgBeginFrame(vg, (float) ww, (float) wh, ratio);
        scissorDepth = 0;

        for (ClayRenderCmd c : cmds) {
            switch (c.type) {
                case CMD_RECTANGLE -> renderRectangle(c);
                case CMD_BORDER -> renderBorder(c);
                case CMD_IMAGE -> renderImage(c);
                case CMD_TEXT -> renderText(c);
                case CMD_SCISSOR_START -> {
                    nvgSave(vg);
                    if (scissorDepth > 0) {
                        nvgIntersectScissor(vg, c.x, c.y, c.w, c.h);
                    } else {
                        nvgScissor(vg, c.x, c.y, c.w, c.h);
                    }
                    scissorDepth++;
                }
                case CMD_SCISSOR_END -> {
                    if (scissorDepth > 0) {
                        nvgRestore(vg);
                        scissorDepth--;
                    }
                }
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
        imageHandles.clear();
        imageBuffers.clear();
        fontHandles.clear();
        fontBuffers.clear();
    }

    private void ensureContext() {
        if (vg == 0L) {
            vg = nvgCreate(NVG_ANTIALIAS | NVG_STENCIL_STROKES);
            System.out.println("[ClayUI] NanoVG context created: " + vg);
        }
    }

    private void ensureAssets() {
        // Load default font (id 0) if not loaded
        if (!fontHandles.containsKey(0)) {
            loadFont(0);
        }

        // Load all images from native
        if (imageHandles.isEmpty()) {
            int count = ClayRenderer.getImageCount();
            for (int i = 0; i < count; i++) {
                loadImage(i + 1); // Image IDs are 1-indexed
            }
        }
    }

    private void loadFont(int fontId) {
        byte[] data = ClayRenderer.getFontData();
        if (data == null || data.length == 0) {
            throw new IllegalStateException("Font data not available from native");
        }

        ByteBuffer buffer = toDirectBuffer(data);
        fontBuffers.put(fontId, buffer);

        int handle = nvgCreateFontMem(vg, "font-" + fontId, buffer, false);
        if (handle < 0) {
            throw new IllegalStateException("Failed to create font: " + fontId);
        }
        fontHandles.put(fontId, handle);
    }

    private void loadImage(int imageId) {
        byte[] data = ClayRenderer.getImageData(imageId);
        if (data == null || data.length == 0) {
            return; // Image not available, skip
        }

        ByteBuffer buffer = toDirectBuffer(data);
        imageBuffers.put(imageId, buffer);

        int handle = nvgCreateImageMem(vg, 0, buffer);
        if (handle <= 0) {
            throw new IllegalStateException("Failed to create image: " + imageId);
        }
        imageHandles.put(imageId, handle);
    }

    private void renderRectangle(ClayRenderCmd c) {
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));
        nvgFill(vg);
    }

    private void renderBorder(ClayRenderCmd c) {
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgStrokeColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));
        nvgStrokeWidth(vg, c.borderWidth);
        nvgStroke(vg);
    }

    private void renderText(ClayRenderCmd c) {
        Integer fontHandle = fontHandles.get(c.fontId);
        if (fontHandle == null || c.text == null || c.text.isEmpty()) return;

        nvgFontFaceId(vg, fontHandle);
        float fontSize = c.fontSize > 0 ? (float) c.fontSize : 16.0f;
        float lineHeight = c.lineHeight > 0 ? (float) c.lineHeight : fontSize;
        nvgFontSize(vg, fontSize);
        nvgTextLineHeight(vg, lineHeight);
        nvgTextAlign(vg, NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));

        int lines = 1;
        for (int i = 0; i < c.text.length(); i++) {
            if (c.text.charAt(i) == '\n') lines++;
        }

        try (MemoryStack stack = MemoryStack.stackPush()) {
            var asc = stack.mallocFloat(1);
            var desc = stack.mallocFloat(1);
            var lineh = stack.mallocFloat(1);
            nvgTextMetrics(vg, asc, desc, lineh);

            float textHeight = (lines - 1) * lineHeight + (asc.get(0) - desc.get(0));
            float baseY = c.y + (c.h - textHeight) * 0.5f + asc.get(0);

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
        Integer handle = imageHandles.get(c.imageId);
        if (handle == null || handle <= 0) return;

        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgImagePattern(vg, c.x, c.y, c.w, c.h, 0.0f, handle, c.a, nvgPaint);
        nvgFillPaint(vg, nvgPaint);
        nvgFill(vg);
    }

    private static ByteBuffer toDirectBuffer(byte[] bytes) {
        ByteBuffer buffer = BufferUtils.createByteBuffer(bytes.length);
        buffer.put(bytes);
        buffer.flip();
        return buffer;
    }

    /** Saves and restores OpenGL state to avoid conflicts with Minecraft rendering */
    private static final class GLState {
        private final int[] viewport = new int[4];
        private final int[] scissor = new int[4];
        private final ByteBuffer depthMaskBuf = BufferUtils.createByteBuffer(1);

        private int arrayBuffer, elementBuffer, program, vao, texture;
        private int framebuffer, readFramebuffer, drawFramebuffer;
        private int blendSrcRgb, blendSrcAlpha, blendDstRgb, blendDstAlpha;
        private int blendEqRgb, blendEqAlpha;
        private boolean blend, cull, depth, scissorTest, depthMask;

        void save() {
            glGetIntegerv(GL_VIEWPORT, viewport);
            glGetIntegerv(GL_SCISSOR_BOX, scissor);

            arrayBuffer = glGetInteger(GL_ARRAY_BUFFER_BINDING);
            elementBuffer = glGetInteger(GL_ELEMENT_ARRAY_BUFFER_BINDING);
            program = glGetInteger(GL_CURRENT_PROGRAM);
            vao = glGetInteger(GL_VERTEX_ARRAY_BINDING);
            texture = glGetInteger(GL_TEXTURE_BINDING_2D);
            framebuffer = glGetInteger(GL_FRAMEBUFFER_BINDING);
            readFramebuffer = glGetInteger(GL_READ_FRAMEBUFFER_BINDING);
            drawFramebuffer = glGetInteger(GL_DRAW_FRAMEBUFFER_BINDING);

            blendSrcRgb = glGetInteger(GL_BLEND_SRC_RGB);
            blendSrcAlpha = glGetInteger(GL_BLEND_SRC_ALPHA);
            blendDstRgb = glGetInteger(GL_BLEND_DST_RGB);
            blendDstAlpha = glGetInteger(GL_BLEND_DST_ALPHA);
            blendEqRgb = glGetInteger(GL_BLEND_EQUATION_RGB);
            blendEqAlpha = glGetInteger(GL_BLEND_EQUATION_ALPHA);

            blend = glIsEnabled(GL_BLEND);
            cull = glIsEnabled(GL_CULL_FACE);
            depth = glIsEnabled(GL_DEPTH_TEST);
            scissorTest = glIsEnabled(GL_SCISSOR_TEST);

            depthMaskBuf.clear();
            glGetBooleanv(GL_DEPTH_WRITEMASK, depthMaskBuf);
            depthMask = depthMaskBuf.get(0) != 0;

            // Bind default framebuffer for NanoVG rendering
            glBindFramebuffer(GL_FRAMEBUFFER, 0);
        }

        void restore() {
            glViewport(viewport[0], viewport[1], viewport[2], viewport[3]);
            glScissor(scissor[0], scissor[1], scissor[2], scissor[3]);

            glBindBuffer(GL_ARRAY_BUFFER, arrayBuffer);
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, elementBuffer);
            glUseProgram(program);
            glBindVertexArray(vao);
            glBindTexture(GL_TEXTURE_2D, texture);
            glBindFramebuffer(GL_FRAMEBUFFER, framebuffer);
            glBindFramebuffer(GL_READ_FRAMEBUFFER, readFramebuffer);
            glBindFramebuffer(GL_DRAW_FRAMEBUFFER, drawFramebuffer);

            glBlendFuncSeparate(blendSrcRgb, blendDstRgb, blendSrcAlpha, blendDstAlpha);
            glBlendEquationSeparate(blendEqRgb, blendEqAlpha);

            setFlag(GL_BLEND, blend);
            setFlag(GL_CULL_FACE, cull);
            setFlag(GL_DEPTH_TEST, depth);
            setFlag(GL_SCISSOR_TEST, scissorTest);
            glDepthMask(depthMask);
        }

        private void setFlag(int cap, boolean on) {
            if (on) glEnable(cap); else glDisable(cap);
        }
    }
}
