package club.pindour.ui;

public class RenderCmd {
    
    public final float  x;
    public final float  y;
    public final float  w;
    public final float  h;
    public final float  r;
    public final float  g;
    public final float  b;
    public final float  a;
    public final float  rtl;
    public final float  rtr;
    public final float  rbl;
    public final float  rbr;
    public final float  borderW;
    public final int    type;
    public final String text;
    public final int    fontId;
    public final int    fontSz;
    public final int    lineH;
    public final int    imgId;

    public RenderCmd(
        float x, float y, float w, float h,
        float r, float g, float b, float a,
        float rtl, float rtr, float rbl, float rbr,
        float borderW, int type, String text,
        int fontId, int fontSz, int lineH, int imgId
    ) {
        this.x       = x;
        this.y       = y;
        this.w       = w;
        this.h       = h;
        this.r       = r;
        this.g       = g;
        this.b       = b;
        this.a       = a;
        this.rtl     = rtl;
        this.rtr     = rtr;
        this.rbl     = rbl;
        this.rbr     = rbr;
        this.borderW = borderW;
        this.type    = type;
        this.text    = text;
        this.fontId  = fontId;
        this.fontSz  = fontSz;
        this.lineH   = lineH;
        this.imgId   = imgId;
    }
}
