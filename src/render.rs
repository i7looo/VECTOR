use crate::{game::*, settings::Settings};
use windows_sys::Win32::Graphics::OpenGL::*;

type Color = [u8; 3];
const ICE: Color = [225, 237, 241];
const INK: Color = [30, 42, 56];
const STEEL: Color = [77, 97, 116];
const GOLD: Color = [255, 153, 26];
const TEAL: Color = [45, 252, 224];
const RED: Color = [255, 38, 62];
const WHITE: Color = [255; 3];
const ARENA: u32 = 1;
const RIFLE: u32 = 2;
const DRONE: u32 = 3;

unsafe fn face(c: Color, p: [V; 4]) {
    glColor3ubv(c.as_ptr());
    for V(x, y, z) in p {
        glVertex3f(x, y, z)
    }
}
unsafe fn shade(c: Color, k: f32) -> Color {
    c.map(|v| (v as f32 * k) as u8)
}

// Coordinates are center and full dimensions. Flat lighting is baked into each face.
unsafe fn cuboid(c: Color, V(x, y, z): V, V(w, h, l): V) {
    let (a, b, d, e, f, g) = (
        x - w * 0.5,
        x + w * 0.5,
        y - h * 0.5,
        y + h * 0.5,
        z - l * 0.5,
        z + l * 0.5,
    );
    let (p, q, r, s) = (V(a, d, f), V(b, d, f), V(b, d, g), V(a, d, g));
    let (u, v, t, j) = (V(a, e, f), V(b, e, f), V(b, e, g), V(a, e, g));
    face(c, [u, v, t, j]);
    face(shade(c, 0.43), [p, q, r, s]);
    let front = shade(c, 0.89);
    let side = shade(c, 0.69);
    face(front, [s, r, t, j]);
    face(side, [p, s, j, u]);
    face(shade(c, 0.77), [p, q, v, u]);
    face(shade(c, 0.61), [q, r, t, v]);
}

unsafe fn floor(c: Color, V(x, y, z): V, w: f32, l: f32) {
    let (a, b, f, g) = (x - w * 0.5, x + w * 0.5, z - l * 0.5, z + l * 0.5);
    face(c, [V(a, y, f), V(b, y, f), V(b, y, g), V(a, y, g)]);
}

unsafe fn wall(i: i32) {
    glPushMatrix();
    glRotatef(i as f32 * 90., 0., 1., 0.);
    glBegin(GL_QUADS);
    for n in -4..4 {
        let x = n as f32 * 5.;
        let y = 12. + (x * 1.51 + i as f32).sin() * 4.;
        let peak = V(x, y, -49.);
        face(
            [151, 192, 216],
            [V(x - 16., 0., -42.), V(x - 3., 0., -38.), peak, peak],
        );
        face(
            [117, 161, 195],
            [V(x - 3., 0., -38.), V(x + 14., 0., -42.), peak, peak],
        );
        face(
            [230, 247, 252],
            [
                V(x - 4., y * 0.75, -47.25),
                V(x - 0.96, y * 0.68, -45.48),
                peak,
                peak,
            ],
        );
    }
    for n in -3..3 {
        let x = n as f32 * 6. + 3.;
        let h = 5.4 + if x.abs() > 10. { 2.2 } else { 0. };
        cuboid(ICE, V(x, h * 0.5, -18.5), V(5.98, h, 1.));
        cuboid(STEEL, V(x, h, -18.46), V(6., 0.18, 1.15));
        cuboid(INK, V(x, 0.54, -17.96), V(6., 1.08, 0.08));
        cuboid(GOLD, V(x, 1.15, -17.94), V(6., 0.14, 0.12));
        cuboid([62, 94, 119], V(x, h - 0.8, -17.94), V(5.98, 0.55, 0.12));
        for j in [-2., 0., 2.] {
            cuboid(ICE, V(x + j, h - 0.8, -17.86), V(0.09, 0.6, 0.12));
        }
        floor([92, 115, 133], V(x, 0.008, -17.4), 6., 1.2);
    }
    for side in [-1., 1.] {
        let x = side * 10.;
        cuboid(STEEL, V(x, 4.1, -19.), V(2.1, 8.2, 2.));
        cuboid(GOLD, V(x, 4.4, -17.94), V(1.55, 7.6, 0.11));
        for k in 0..4 {
            cuboid(
                INK,
                V(x, 1.65 + k as f32 * 0.31, -17.83),
                V(1.12, 0.16, 0.14),
            );
        }
        cuboid(INK, V(x, 8.7, -19.), V(0.13, 1.8, 0.13));
        cuboid(RED, V(x, 9.55, -19.), V(0.19, 0.18, 0.19));
    }
    cuboid(INK, V(0., 2.8, -17.96), V(5.3, 5.6, 0.08));
    for k in 0..8 {
        cuboid(
            STEEL,
            V(0., k as f32 * 0.39 + 0.2, -17.9),
            V(4.7, 0.36, 0.05),
        );
    }
    cuboid(TEAL, V(0., 3.24, -17.88), V(4.7, 0.07, 0.06));
    for (j, b) in [b'0', b'1' + i as u8].into_iter().enumerate() {
        for (r, mask) in crate::hud::glyph(b).into_iter().enumerate() {
            for k in 0..5 {
                if mask & (16 >> k) != 0 {
                    cuboid(
                        WHITE,
                        V(
                            (j as f32 * 6. + k as f32 - 5.) * 0.21,
                            5.03 - r as f32 * 0.21,
                            -17.88,
                        ),
                        V(0.211, 0.211, 0.06),
                    );
                }
            }
        }
    }
    glEnd();
    glPopMatrix();
}

unsafe fn arena() {
    glBegin(GL_QUADS);
    floor([119, 141, 157], V(0., -0.006, 0.), 36., 36.);
    for i in -6..6 {
        for j in -6..6 {
            floor(
                [153, 172, 187],
                V(3. * i as f32 + 1.5, 0., 3. * j as f32 + 1.5),
                2.976,
                2.976,
            );
        }
    }
    for s in [-1., 1.] {
        floor(ICE, V(3.9 * s, 0.006, 0.), 0.085, 34.);
        floor(ICE, V(0., 0.007, 3.3 * s), 33., 0.085);
        for k in -8..8 {
            floor(GOLD, V(4.2 * s, 0.005, k as f32 * 2.), 0.18, 1.);
        }
    }
    for [x, z, w, l] in BLOCKS {
        let (w, l) = (w * 2., l * 2.);
        floor(
            [102, 125, 145],
            V(x + 0.69, 0.012, z + 0.55),
            w + 1.56,
            l + 1.32,
        );
        cuboid(INK, V(x, 2., z), V(w - 0.06, 4., l - 0.06));
        cuboid(ICE, V(x, 1.56, z), V(w, 2.42, l));
        cuboid(GOLD, V(x, 3.41, z), V(w, 0.88, l));
        cuboid(ICE, V(x, 3.96, z), V(w, 0.08, l));
        for s in [-1., 1.] {
            cuboid(
                STEEL,
                V(x + s * (w * 0.5 - 0.42), 1.56, z),
                V(0.035, 2.43, l + 0.01),
            );
            cuboid(INK, V(x, 1.97, z + s * l * 0.5), V(0.92, 0.18, 0.04));
            cuboid(
                TEAL,
                V(x, 1.97, z + s * (l * 0.5 + 0.03)),
                V(0.74, 0.06, 0.02),
            );
        }
    }
    glEnd();
    for i in 0..4 {
        wall(i)
    }
}

unsafe fn rifle() {
    glBegin(GL_QUADS);
    cuboid(INK, V(0., -0.08, -0.9), V(0.224, 0.27, 1.38));
    cuboid(STEEL, V(0., 0.02, -1.4), V(0.15, 0.15, 0.55));
    cuboid(INK, V(0., 0.02, -1.69), V(0.18, 0.18, 0.19));
    cuboid(GOLD, V(0., 0.02, -1.61), V(0.19, 0.19, 0.045));
    cuboid(ICE, V(0., -0.026, -1.08), V(0.253, 0.224, 0.68));
    cuboid(GOLD, V(0., -0.026, -1.28), V(0.256, 0.228, 0.072));
    for k in 0..7 {
        let z = -1.18 + 0.056 * k as f32;
        cuboid(INK, V(0., 0.007, z), V(0.26, 0.064, 0.031));
        cuboid(STEEL, V(0., 0.1, z), V(0.131, 0.033, 0.035));
    }
    cuboid(INK, V(0., 0., -0.58), V(0.29, 0.26, 0.44));
    cuboid(GOLD, V(0., 0.005, -0.59), V(0.303, 0.25, 0.24));
    cuboid(ICE, V(0., -0.034, -0.34), V(0.31, 0.26, 0.19));
    cuboid(STEEL, V(0., 0.115, -0.58), V(0.22, 0.07, 0.36));
    cuboid(INK, V(0., 0.16, -0.61), V(0.19, 0.048, 0.22));
    for s in [-1., 1.] {
        cuboid(INK, V(s * 0.08, 0.208, -0.58), V(0.03, 0.086, 0.085));
        cuboid(TEAL, V(s * 0.08, 0.224, -0.536), V(0.018, 0.025, 0.007));
    }
    cuboid(INK, V(0., 0.15, -1.386), V(0.038, 0.13, 0.05));
    cuboid(TEAL, V(0., 0.204, -1.36), V(0.025, 0.024, 0.01));
    cuboid(INK, V(-0.146, -0.018, -0.57), V(0.02, 0.087, 0.37));
    for i in 0..5 {
        cuboid(
            TEAL,
            V(-0.159, -0.018, -0.69 + 0.057 * i as f32),
            V(0.01, 0.042, 0.036),
        );
    }
    cuboid(INK, V(-0.14, -0.19, -1.08), V(0.14, 0.22, 0.28));
    for k in 0..4 {
        cuboid(
            STEEL,
            V(-0.156, -0.109, -1.18 + k as f32 * 0.064),
            V(0.108, 0.12, 0.058),
        );
    }
    glEnd();
    glPushMatrix();
    glTranslatef(-0.25, -0.33, -0.9);
    glRotatef(-39., 0., 1., 0.);
    glRotatef(35., 1., 0., 0.);
    glBegin(GL_QUADS);
    cuboid(INK, V(0., 0., 0.), V(0.235, 0.217, 0.61));
    cuboid(GOLD, V(0., 0., 0.), V(0.25, 0.236, 0.06));
    cuboid(ICE, V(0., 0., 0.24), V(0.28, 0.246, 0.36));
    glEnd();
    glPopMatrix();
}
unsafe fn drone() {
    glBegin(GL_QUADS);
    cuboid(INK, V(0., 0., 0.), V(1.11, 1.02, 0.94));
    cuboid(RED, V(0., 0.44, 0.), V(1.18, 0.35, 1.04));
    cuboid([183, 12, 52], V(0., -0.418, 0.), V(1.11, 0.32, 1.));
    cuboid(RED, V(0., 0., 0.48), V(0.61, 0.36, 0.08));
    cuboid(WHITE, V(0., 0., 0.54), V(0.38, 0.21, 0.05));
    for s in [-1., 1.] {
        cuboid(RED, V(s * 0.669, 0., 0.), V(0.22, 0.64, 0.55));
        cuboid(INK, V(s * 0.62, -0.34, 0.), V(0.28, 0.17, 0.34));
        cuboid(GOLD, V(s * 0.62, -0.46, 0.), V(0.17, 0.09, 0.21));
    }
    glEnd();
}
pub unsafe fn init() {
    glClearColor(0.43, 0.79, 0.99, 1.);
    glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
    for (id, compile) in [
        (ARENA, arena as unsafe fn()),
        (RIFLE, rifle),
        (DRONE, drone),
    ] {
        glNewList(id, GL_COMPILE);
        compile();
        glEndList();
    }
    crate::hud::init();
}

unsafe fn projection(x: f64, y: f64) {
    glMatrixMode(GL_PROJECTION);
    glLoadIdentity();
    glFrustum(-x * 0.05, x * 0.05, -y * 0.05, y * 0.05, 0.05, 110.);
    glMatrixMode(GL_MODELVIEW);
    glLoadIdentity();
}
pub unsafe fn scene(g: &Game, s: Settings, w: i32, h: i32) {
    glViewport(0, 0, w, h);
    glEnable(GL_DEPTH_TEST);
    glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
    let aspect = w as f64 / h as f64;
    let (x, y) = s.projection(aspect);
    projection(x, y);
    glRotated(-g.pitch.to_degrees(), 1., 0., 0.);
    glRotated(g.yaw.to_degrees(), 0., 1., 0.);
    glTranslatef(-g.pos.0, -g.pos.1, -g.pos.2);
    glCallList(ARENA);
    for b in &g.bots {
        if b.dead > 0. {
            continue;
        }
        let V(x, y, z) = b.pos;
        glBegin(GL_QUADS);
        floor([90, 109, 131], V(x, 0.017, z), 1.15, 0.83);
        glEnd();
        glPushMatrix();
        glTranslatef(x, y, z);
        glRotatef((g.pos.0 - x).atan2(g.pos.2 - z).to_degrees(), 0., 1., 0.);
        glCallList(DRONE);
        glBegin(GL_QUADS);
        if b.flash > 0. {
            cuboid(WHITE, V(0., 0., 0.), V(1.2, 1.16, 1.09));
        }
        if b.reload < 0.38 {
            cuboid(GOLD, V(0., 0., 0.59), V(0.58, 0.35, 0.14));
        }
        glEnd();
        glPopMatrix();
    }
    glBegin(GL_QUADS);
    for b in &g.bolts {
        cuboid([255, 68, 19], b.pos, V(0.32, 0.32, 0.32));
        cuboid([255, 242, 96], b.pos, V(0.22, 0.22, 0.38));
        cuboid(GOLD, b.pos - b.vel * 0.019, V(0.13, 0.13, 0.13));
    }
    for p in &g.sparks {
        cuboid(GOLD, p.pos, V(0.29, 0.36, 0.29) * p.life);
    }
    glEnd();
    // View model stays the same size when the world's FOV changes.
    glClear(GL_DEPTH_BUFFER_BIT);
    let vh = 0.59_f64.max(0.77 / aspect);
    projection(vh * aspect, vh);
    let kick = (g.cooldown / FIRE).powi(3);
    glTranslatef(
        0.36 + g.bob.sin() * 0.009,
        -0.31 + (g.bob * 2.).cos() * 0.006,
        -0.1 + kick * 0.07,
    );
    glRotatef(7., 0., 1., 0.);
    glRotatef(3. + kick * 3., 1., 0., 0.);
    glCallList(RIFLE);
    if kick > 0.36 {
        glBegin(GL_QUADS);
        cuboid([255, 240, 129], V(0., 0.02, -1.91), V(0.225, 0.225, 0.31));
        glEnd();
    }
    glDisable(GL_DEPTH_TEST);
}
