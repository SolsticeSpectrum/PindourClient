use super::Color;

#[derive(Clone, Copy, Debug)]
pub struct Render3Cmd {
    pub typ:   u8,
    pub x1:    f32,
    pub y1:    f32,
    pub z1:    f32,
    pub x2:    f32,
    pub y2:    f32,
    pub z2:    f32,
    pub r:     u8,
    pub g:     u8,
    pub b:     u8,
    pub a:     u8,
    pub depth: bool,
}

pub struct Render3d<'a> {
    cmds: &'a mut Vec<Render3Cmd>,
}

impl<'a> Render3d<'a> {
    pub fn new(cmds: &'a mut Vec<Render3Cmd>) -> Self {
        Self { cmds }
    }

    pub fn line
    (
        &mut self,
        x1: f32, y1: f32, z1: f32,
        x2: f32, y2: f32, z2: f32,
        color: Color
    ) {
        self.cmds.push(Render3Cmd {
            typ: 0,
            x1, y1, z1, x2, y2, z2,
            r: color.r, g: color.g, b: color.b, a: color.a,
            depth: true,
        });
    }

    pub fn line_no_depth
    (
        &mut self,
        x1: f32, y1: f32, z1: f32,
        x2: f32, y2: f32, z2: f32,
        color: Color
    ) {
        self.cmds.push(Render3Cmd {
            typ: 0,
            x1, y1, z1, x2, y2, z2,
            r: color.r, g: color.g, b: color.b, a: color.a,
            depth: false,
        });
    }

    pub fn box_outline
    (
        &mut self,
        x1: f32, y1: f32, z1: f32,
        x2: f32, y2: f32, z2: f32,
        color: Color
    ) {
        self.line_no_depth(x1, y1, z1, x2, y1, z1, color);
        self.line_no_depth(x2, y1, z1, x2, y1, z2, color);
        self.line_no_depth(x2, y1, z2, x1, y1, z2, color);
        self.line_no_depth(x1, y1, z2, x1, y1, z1, color);

        self.line_no_depth(x1, y2, z1, x2, y2, z1, color);
        self.line_no_depth(x2, y2, z1, x2, y2, z2, color);
        self.line_no_depth(x2, y2, z2, x1, y2, z2, color);
        self.line_no_depth(x1, y2, z2, x1, y2, z1, color);

        self.line_no_depth(x1, y1, z1, x1, y2, z1, color);
        self.line_no_depth(x2, y1, z1, x2, y2, z1, color);
        self.line_no_depth(x2, y1, z2, x2, y2, z2, color);
        self.line_no_depth(x1, y1, z2, x1, y2, z2, color);
    }
}

pub fn pack_render3d(cmds: &[Render3Cmd]) -> Box<[u8]> {
    let mut buf = Vec::with_capacity(cmds.len() * 32);
    for cmd in cmds {
        buf.push(cmd.typ);
        buf.push(if cmd.depth { 1 } else { 0 });
        buf.push(cmd.r);
        buf.push(cmd.g);
        buf.push(cmd.b);
        buf.push(cmd.a);

        buf.extend_from_slice(&[0, 0]);
        buf.extend_from_slice(&cmd.x1.to_le_bytes());
        buf.extend_from_slice(&cmd.y1.to_le_bytes());
        buf.extend_from_slice(&cmd.z1.to_le_bytes());
        buf.extend_from_slice(&cmd.x2.to_le_bytes());
        buf.extend_from_slice(&cmd.y2.to_le_bytes());
        buf.extend_from_slice(&cmd.z2.to_le_bytes());
    }
    buf.into_boxed_slice()
}
