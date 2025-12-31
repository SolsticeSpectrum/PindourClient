package club.pindour.render;

public class RenderCmd3d {
    public final int     typ;
    public final float   x1;
    public final float   y1;
    public final float   z1;
    public final float   x2;
    public final float   y2;
    public final float   z2;
    public final int     r;
    public final int     g;
    public final int     b;
    public final int     a;
    public final boolean depth;

    public RenderCmd3d(
        int typ,
        float x1, float y1, float z1,
        float x2, float y2, float z2,
        int r, int g, int b, int a,
        boolean depth
    ) {
        this.typ   = typ;
        this.x1    = x1;
        this.y1    = y1;
        this.z1    = z1;
        this.x2    = x2;
        this.y2    = y2;
        this.z2    = z2;
        this.r     = r;
        this.g     = g;
        this.b     = b;
        this.a     = a;
        this.depth = depth;
    }
}
