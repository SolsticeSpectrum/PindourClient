#[derive(Clone, Copy, Debug)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }
}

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

    pub fn line(&mut self, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, color: Color) {
        self.cmds.push(Render3Cmd {
            typ: 0,
            x1,
            y1,
            z1,
            x2,
            y2,
            z2,
            r: color.r,
            g: color.g,
            b: color.b,
            a: color.a,
            depth: true,
        });
    }

    pub fn line_no_depth(&mut self, x1: f32, y1: f32, z1: f32, x2: f32, y2: f32, z2: f32, color: Color) {
        self.cmds.push(Render3Cmd {
            typ: 0,
            x1,
            y1,
            z1,
            x2,
            y2,
            z2,
            r: color.r,
            g: color.g,
            b: color.b,
            a: color.a,
            depth: false,
        });
    }
}
