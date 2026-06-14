package club.pindour.ui.render;

import club.pindour.ui.RenderCmd;
import club.pindour.ui.UiBridge;

import com.mojang.blaze3d.platform.Window;
import net.minecraft.client.Minecraft;
import org.lwjgl.BufferUtils;
import org.lwjgl.nanovg.NVGColor;
import org.lwjgl.nanovg.NVGPaint;
import org.lwjgl.nanovg.NSVGImage;
import org.lwjgl.system.MemoryStack;
import org.lwjgl.system.MemoryUtil;

import java.nio.ByteBuffer;
import java.nio.FloatBuffer;
import java.util.HashMap;
import java.util.List;
import java.util.Map;

import static org.lwjgl.nanovg.NanoVG.*;
import static org.lwjgl.nanovg.NanoVGGL3.*;
import static org.lwjgl.nanovg.NanoSVG.*;
import static org.lwjgl.opengl.GL11.*;
import static org.lwjgl.opengl.GL15.GL_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL15.GL_ELEMENT_ARRAY_BUFFER_BINDING;
import static org.lwjgl.opengl.GL20.*;
import static org.lwjgl.opengl.GL30.*;
import static org.lwjgl.opengl.GL33.glBindSampler;

public class UiRenderer {

    private static final int CMD_RECTANGLE     = 1;
    private static final int CMD_BORDER        = 2;
    private static final int CMD_IMAGE         = 3;
    private static final int CMD_SCISSOR_START = 4;
    private static final int CMD_SCISSOR_END   = 5;
    private static final int CMD_TEXT          = 6;
    private static final int CMD_LINE          = 7;
    private static final int CMD_TEXTURED_RECT = 8;

    private long           vg;
    private final NVGColor nvgColor = NVGColor.create();
    private final NVGPaint nvgPaint = NVGPaint.create();
    private final GLState  glState  = new GLState();

    private final Map<Integer, Integer>    imgHandles  = new HashMap<>();
    private final Map<Integer, ByteBuffer> imgBuffs    = new HashMap<>();
    private final Map<Integer, Integer>    fontHandles = new HashMap<>();
    private final Map<Integer, ByteBuffer> fontBuffs   = new HashMap<>();

    private final Map<Integer, byte[]>  svgSrc   = new HashMap<>();
    private final Map<String, Integer> imgCache = new HashMap<>();

    private int depth;

    public void render(List<RenderCmd> cmds) {
        if (cmds.isEmpty()) return;

        ensureContext();
        if (vg == 0L) return;

        ensureAssets();

        Window window = Minecraft.getInstance().getWindow();
        int ww  = window.getGuiScaledWidth();
        int wh  = window.getGuiScaledHeight();
        int fbw = window.getWidth();
        float dpr = ww > 0 ? (float) fbw / (float) ww : 1.0f;

        glState.save();

        nvgBeginFrame(vg, (float) ww, (float) wh, dpr);
        depth = 0;

        for (RenderCmd c : cmds) {
            switch (c.type) {
                case CMD_RECTANGLE: renderRectangle(c); break;
                case CMD_BORDER:    renderBorder(c);    break;
                case CMD_IMAGE:     renderImage(c);     break;
                case CMD_TEXT:      renderText(c);      break;
                case CMD_SCISSOR_START:
                    nvgSave(vg);
                    if (depth > 0) nvgIntersectScissor(vg, c.x, c.y, c.w, c.h);
                    else nvgScissor(vg, c.x, c.y, c.w, c.h);
                    depth++;
                    break;
                case CMD_SCISSOR_END:
                    if (depth > 0) {
                        nvgRestore(vg);
                        depth--;
                    }
                    break;
                case CMD_LINE:      renderLine(c);          break;
                case CMD_TEXTURED_RECT: renderImage(c);     break;
            }
        }

        while (depth > 0) {
            nvgRestore(vg);
            depth--;
        }

        nvgEndFrame(vg);
        glState.restore();
    }

    public void destroy() {
        if (vg != 0L) {
            nvgDelete(vg);
            vg = 0L;
        }

        imgHandles.clear();
        imgBuffs.clear();
        fontHandles.clear();
        fontBuffs.clear();
        svgSrc.clear();
        imgCache.clear();
    }

    private void ensureContext() {
        if (vg == 0L) vg = nvgCreate(NVG_ANTIALIAS | NVG_STENCIL_STROKES);
    }

    private void ensureAssets() {
        if (!fontHandles.containsKey(0)) loadFont(0);

        if (imgHandles.isEmpty()) {
            int count = UiBridge.getImageCount();
            for (int i = 0; i < count; i++)
                loadImage(i + 1);
        }
    }

    private void loadFont(int fontId) {
        // Load Tahoma from classpath (Valve's VGUI2 default font)
        byte[] data = null;
        try {
            java.io.InputStream is = UiRenderer.class.getResourceAsStream("/fonts/tahoma.ttf");
            if (is != null) {
                data = is.readAllBytes();
                is.close();
            }
        } catch (Exception e) {
            // fallback to native
        }

        // Fallback: try getting font from native side
        if (data == null || data.length == 0)
            data = UiBridge.getFontData();

        if (data == null || data.length == 0)
            throw new IllegalStateException("Font data not available (no tahoma.ttf in resources, no native font)");

        ByteBuffer buffer = toDirectBuffer(data);
        fontBuffs.put(fontId, buffer);

        int handle = nvgCreateFontMem(vg, "font-" + fontId, buffer, false);
        if (handle < 0)
            throw new IllegalStateException("Failed to create font: " + fontId);

        fontHandles.put(fontId, handle);
    }

    private void loadImage(int imgId) {
        byte[] data = UiBridge.getImageData(imgId);
        if (data == null || data.length == 0) return;

        boolean isSvg = false;
        if (data.length > 5) {
            String start = new String(data, 0, Math.min(100, data.length));
            isSvg = start.contains("<svg") || start.startsWith("<?xml");
        }

        if (isSvg) loadSvgImage(imgId, data);
        else {
            ByteBuffer buffer = toDirectBuffer(data);
            imgBuffs.put(imgId, buffer);

            int handle = nvgCreateImageMem(vg, 0, buffer);
            if (handle <= 0)
                throw new IllegalStateException("Failed to create image: " + imgId);

            imgHandles.put(imgId, handle);
        }
    }

    private void loadSvgImage(int imgId, byte[] svgData) {
        svgSrc.put(imgId, svgData);
        imgHandles.put(imgId, -1);
    }

    private int getColoredSvgImage(int imgId, float r, float g, float b) {
        int ir = (int)(r * 255) & 0xFF;
        int ig = (int)(g * 255) & 0xFF;
        int ib = (int)(b * 255) & 0xFF;
        String key = imgId + ":" + String.format("%02X%02X%02X", ir, ig, ib);

        Integer cached = imgCache.get(key);
        if (cached != null) return cached;

        byte[] svgData = svgSrc.get(imgId);
        if (svgData == null) return 0;

        String hex = String.format("#%02X%02X%02X", ir, ig, ib);
        String svgStr = new String(svgData).replace("currentColor", hex);
        byte[] modData = svgStr.getBytes();

        ByteBuffer svgBuf = MemoryUtil.memAlloc(modData.length + 1);
        svgBuf.put(modData);
        svgBuf.put((byte) 0);
        svgBuf.flip();

        ByteBuffer units = MemoryUtil.memASCII("px");
        NSVGImage svg = nsvgParse(svgBuf, units, 96.0f);
        MemoryUtil.memFree(units);
        MemoryUtil.memFree(svgBuf);

        if (svg == null) return 0;

        int w = (int) svg.width();
        int h = (int) svg.height();
        if (w <= 0 || h <= 0) {
            nsvgDelete(svg);
            return 0;
        }

        int scale = 2;
        int rw = w * scale;
        int rh = h * scale;

        long rasterizer = nsvgCreateRasterizer();
        if (rasterizer == 0) {
            nsvgDelete(svg);
            return 0;
        }

        ByteBuffer pixels = MemoryUtil.memAlloc(rw * rh * 4);
        nsvgRasterize(rasterizer, svg, 0, 0, scale, pixels, rw, rh, rw * 4);
        nsvgDeleteRasterizer(rasterizer);
        nsvgDelete(svg);

        int handle = nvgCreateImageRGBA(vg, rw, rh, 0, pixels);
        if (handle <= 0) {
            MemoryUtil.memFree(pixels);
            return 0;
        }

        imgCache.put(key, handle);
        imgBuffs.put(imgId * 1000 + imgCache.size(), pixels);

        return handle;
    }

    private void renderLine(RenderCmd c) {
        // CMD_LINE: x,y = start, w,h = end (overloaded for line endpoint)
        nvgBeginPath(vg);
        nvgMoveTo(vg, c.x, c.y);
        nvgLineTo(vg, c.w, c.h);
        nvgStrokeColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));
        nvgStrokeWidth(vg, 1.0f);
        nvgStroke(vg);
    }

    private void renderRectangle(RenderCmd c) {
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));
        nvgFill(vg);
    }

    private void renderBorder(RenderCmd c) {
        nvgBeginPath(vg);
        nvgRoundedRectVarying(vg, c.x, c.y, c.w, c.h, c.rtl, c.rtr, c.rbr, c.rbl);
        nvgStrokeColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));
        nvgStrokeWidth(vg, c.borderW);
        nvgStroke(vg);
    }

    private void renderText(RenderCmd c) {
        Integer font = fontHandles.get(c.fontId);
        if (font == null || c.text == null || c.text.isEmpty()) return;

        nvgFontFaceId(vg, font);

        float fontSz = c.fontSz > 0 ? (float) c.fontSz : 16.0f;
        float lineH  = c.lineH > 0 ? (float) c.lineH : fontSz;

        nvgFontSize(vg, fontSz);
        nvgTextLineHeight(vg, lineH);
        nvgTextAlign(vg, NVG_ALIGN_LEFT | NVG_ALIGN_BASELINE);
        nvgFillColor(vg, nvgRGBAf(c.r, c.g, c.b, c.a, nvgColor));

        int lines = 1;
        for (int i = 0; i < c.text.length(); i++)
            if (c.text.charAt(i) == '\n') lines++;

        try (MemoryStack stack = MemoryStack.stackPush()) {
            FloatBuffer asc  = stack.mallocFloat(1);
            FloatBuffer desc = stack.mallocFloat(1);
            FloatBuffer line = stack.mallocFloat(1);

            nvgTextMetrics(vg, asc, desc, line);

            float textH = (lines - 1) * lineH + (asc.get(0) - desc.get(0));
            float baseY = c.y + (c.h - textH) * 0.5f + asc.get(0);

            if (lines == 1) nvgText(vg, c.x, baseY, c.text);
            else {
                int start = 0;
                float y   = baseY;
                for (int i = 0; i <= c.text.length(); i++) {
                    if (i == c.text.length() || c.text.charAt(i) == '\n') {
                        if (i > start) nvgText(vg, c.x, y, c.text.substring(start, i));
                        y = y + lineH;
                        start = i + 1;
                    }
                }
            }
        }
    }

    private void renderImage(RenderCmd c) {
        Integer base = imgHandles.get(c.imgId);
        if (base == null) return;

        int handle;
        if (base == -1) {
            handle = getColoredSvgImage(c.imgId, c.r, c.g, c.b);
            if (handle <= 0) return;
        } else handle = base;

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

    private static final class GLState {
        private final int[]      viewport     = new int[4];
        private final int[]      scissor      = new int[4];
        private final ByteBuffer depthMaskBuf = BufferUtils.createByteBuffer(1);

        private int arrayBuffer, elementBuffer, program, vao, texture;
        private int blendSrcRgb, blendSrcAlpha, blendDstRgb, blendDstAlpha;
        private int blendEqRgb, blendEqAlpha;
        private boolean blend, cull, depth, scissorTest, depthMask;

        void save() {
            glGetIntegerv(GL_VIEWPORT, viewport);
            glGetIntegerv(GL_SCISSOR_BOX, scissor);

            arrayBuffer   = glGetInteger(GL_ARRAY_BUFFER_BINDING);
            elementBuffer = glGetInteger(GL_ELEMENT_ARRAY_BUFFER_BINDING);
            program       = glGetInteger(GL_CURRENT_PROGRAM);
            vao           = glGetInteger(GL_VERTEX_ARRAY_BINDING);
            texture       = glGetInteger(GL_TEXTURE_BINDING_2D);

            blendSrcRgb   = glGetInteger(GL_BLEND_SRC_RGB);
            blendSrcAlpha = glGetInteger(GL_BLEND_SRC_ALPHA);
            blendDstRgb   = glGetInteger(GL_BLEND_DST_RGB);
            blendDstAlpha = glGetInteger(GL_BLEND_DST_ALPHA);
            blendEqRgb    = glGetInteger(GL_BLEND_EQUATION_RGB);
            blendEqAlpha  = glGetInteger(GL_BLEND_EQUATION_ALPHA);

            blend         = glIsEnabled(GL_BLEND);
            cull          = glIsEnabled(GL_CULL_FACE);
            depth         = glIsEnabled(GL_DEPTH_TEST);
            scissorTest   = glIsEnabled(GL_SCISSOR_TEST);

            depthMaskBuf.clear();
            glGetBooleanv(GL_DEPTH_WRITEMASK, depthMaskBuf);
            depthMask = depthMaskBuf.get(0) != 0;

            for (int i = 0; i < 4; i++)
                glBindSampler(i, 0);
        }

        void restore() {
            glViewport(viewport[0], viewport[1], viewport[2], viewport[3]);
            glScissor(scissor[0], scissor[1], scissor[2], scissor[3]);

            glBindBuffer(GL_ARRAY_BUFFER, arrayBuffer);
            glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, elementBuffer);
            glUseProgram(program);
            glBindVertexArray(vao);
            glBindTexture(GL_TEXTURE_2D, texture);

            glBlendFuncSeparate(blendSrcRgb, blendDstRgb, blendSrcAlpha, blendDstAlpha);
            glBlendEquationSeparate(blendEqRgb, blendEqAlpha);

            setFlag(GL_BLEND, blend);
            setFlag(GL_CULL_FACE, cull);
            setFlag(GL_DEPTH_TEST, depth);
            setFlag(GL_SCISSOR_TEST, scissorTest);
            glDepthMask(depthMask);
        }

        private void setFlag(int cap, boolean on) {
            if (on) glEnable(cap);
            else glDisable(cap);
        }
    }
}
