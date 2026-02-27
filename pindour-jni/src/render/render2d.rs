use super::Color;

#[derive(Clone, Copy, Debug)]
pub struct Render2Cmd {
    pub typ: u8,
    pub x:   f32,
    pub y:   f32,
    pub w:   f32,
    pub h:   f32,
    pub r:   u8,
    pub g:   u8,
    pub b:   u8,
    pub a:   u8,
}

pub struct Render2d<'a> {
    cmds: &'a mut Vec<Render2Cmd>,
}

impl<'a> Render2d<'a> {
    pub fn new(cmds: &'a mut Vec<Render2Cmd>) -> Self {
        Self { cmds }
    }

    pub fn quad
    (
        &mut self,
        x: f32, y: f32,
        w: f32, h: f32,
        color: Color
    ) {
        self.cmds.push(Render2Cmd {
            typ: 0, x, y, w, h,
            r: color.r, g: color.g, b: color.b, a: color.a,
        });
    }

    pub fn quad_outline
    (
        &mut self,
        x: f32, y: f32,
        w: f32, h: f32,
        color: Color
    ) {
        self.cmds.push(Render2Cmd {
            typ: 1, x, y, w, h,
            r: color.r, g: color.g, b: color.b, a: color.a,
        });
    }
}

pub fn pack_render2d(cmds: &[Render2Cmd]) -> Box<[u8]> {
    let mut buf = Vec::with_capacity(cmds.len() * 24);
    for cmd in cmds {
        buf.push(cmd.typ);
        buf.push(cmd.r);
        buf.push(cmd.g);
        buf.push(cmd.b);
        buf.push(cmd.a);

        buf.extend_from_slice(&[0, 0, 0]);
        buf.extend_from_slice(&cmd.x.to_le_bytes());
        buf.extend_from_slice(&cmd.y.to_le_bytes());
        buf.extend_from_slice(&cmd.w.to_le_bytes());
        buf.extend_from_slice(&cmd.h.to_le_bytes());
    }
    buf.into_boxed_slice()
}

/// world position to screen pixel coords 
/// returns 'None' when behind the camera
/// minecraft model view only has rotation 
/// we subtract camera pos manually before
/// multiplying through model view and projection 
pub fn project(
    world_x: f64, world_y: f64, world_z: f64,
    proj: &[f32; 16],
    model_view: &[f32; 16],
    cam_x: f64, cam_y: f64, cam_z: f64,
    screen_w: f32,
    screen_h: f32,
) -> Option<(f32, f32)> {
    // translate to cam relative coords
    let x = (world_x - cam_x) as f32;
    let y = (world_y - cam_y) as f32;
    let z = (world_z - cam_z) as f32;

    // eye = model_view * [x, y, z, 1] | (column major: col*4 + row)
    let ex = model_view[0] * x + model_view[4] * y + model_view[8]  * z + model_view[12];
    let ey = model_view[1] * x + model_view[5] * y + model_view[9]  * z + model_view[13];
    let ez = model_view[2] * x + model_view[6] * y + model_view[10] * z + model_view[14];
    let ew = model_view[3] * x + model_view[7] * y + model_view[11] * z + model_view[15];

    // clip = proj * eye
    let cx = proj[0] * ex + proj[4] * ey + proj[8]  * ez + proj[12] * ew;
    let cy = proj[1] * ex + proj[5] * ey + proj[9]  * ez + proj[13] * ew;
    let cw = proj[3] * ex + proj[7] * ey + proj[11] * ez + proj[15] * ew;

    if cw <= 0.0 {
        return None;
    }

    // perspective divide -> NDC [0,1] -> screen coords (flip y)
    let nw = 1.0 / cw * 0.5;
    let sx = (cx * nw + 0.5) * screen_w;
    let sy = (1.0 - (cy * nw + 0.5)) * screen_h;

    Some((sx, sy))
}
