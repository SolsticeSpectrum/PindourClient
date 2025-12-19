package com.claymod;

public class ClayRenderCmd {
    public final float x;
    public final float y;
    public final float w;
    public final float h;
    public final float r;
    public final float g;
    public final float b;
    public final float a;
    public final float rtl;
    public final float rtr;
    public final float rbl;
    public final float rbr;
    public final float bl;
    public final float br;
    public final float bt;
    public final float bb;
    public final int type;
    public final String text;
    public final int fontId;
    public final int fontSize;
    public final int letterSpacing;
    public final int lineHeight;
    public final int imageId;

    public ClayRenderCmd(
        float x, float y, float w, float h,
        float r, float g, float b, float a,
        float rtl, float rtr, float rbl, float rbr,
        float bl, float br, float bt, float bb,
        int type,
        String text,
        int fontId,
        int fontSize,
        int letterSpacing,
        int lineHeight,
        int imageId
    ) {
        this.x = x;
        this.y = y;
        this.w = w;
        this.h = h;
        this.r = r;
        this.g = g;
        this.b = b;
        this.a = a;
        this.rtl = rtl;
        this.rtr = rtr;
        this.rbl = rbl;
        this.rbr = rbr;
        this.bl = bl;
        this.br = br;
        this.bt = bt;
        this.bb = bb;
        this.type = type;
        this.text = text;
        this.fontId = fontId;
        this.fontSize = fontSize;
        this.letterSpacing = letterSpacing;
        this.lineHeight = lineHeight;
        this.imageId = imageId;
    }
}
