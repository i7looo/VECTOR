use crate::{game::*, settings::*};
use windows_sys::Win32::Graphics::OpenGL::*;

const WHITE: u32 = 0xf6fbff;
const INK: u32 = 0x101d2a;
const MINT: u32 = 0x3cffe0;
const RED: u32 = 0xff4850;
const GRAY: u32 = 0xa6c0d1;

pub fn glyph(c: u8) -> [u8; 7] {
    match c {
        b'A' => [14, 17, 17, 31, 17, 17, 17],
        b'B' => [30, 17, 17, 30, 17, 17, 30],
        b'C' => [15, 16, 16, 16, 16, 16, 15],
        b'D' => [30, 17, 17, 17, 17, 17, 30],
        b'E' => [31, 16, 16, 30, 16, 16, 31],
        b'F' => [31, 16, 16, 30, 16, 16, 16],
        b'G' => [15, 16, 16, 23, 17, 17, 15],
        b'H' => [17, 17, 17, 31, 17, 17, 17],
        b'I' => [31, 4, 4, 4, 4, 4, 31],
        b'J' => [7, 2, 2, 2, 2, 18, 12],
        b'K' => [17, 18, 20, 24, 20, 18, 17],
        b'L' => [16, 16, 16, 16, 16, 16, 31],
        b'M' => [17, 27, 21, 21, 17, 17, 17],
        b'N' => [17, 25, 25, 21, 19, 19, 17],
        b'O' => [14, 17, 17, 17, 17, 17, 14],
        b'P' => [30, 17, 17, 30, 16, 16, 16],
        b'Q' => [14, 17, 17, 17, 21, 18, 13],
        b'R' => [30, 17, 17, 30, 20, 18, 17],
        b'S' => [15, 16, 16, 14, 1, 1, 30],
        b'T' => [31, 4, 4, 4, 4, 4, 4],
        b'U' => [17, 17, 17, 17, 17, 17, 14],
        b'V' => [17, 17, 17, 17, 17, 10, 4],
        b'W' => [17, 17, 17, 21, 21, 21, 10],
        b'X' => [17, 17, 10, 4, 10, 17, 17],
        b'Y' => [17, 17, 10, 4, 4, 4, 4],
        b'Z' => [31, 1, 2, 4, 8, 16, 31],
        b'0' => [14, 17, 17, 17, 17, 17, 14],
        b'1' => [4, 12, 4, 4, 4, 4, 14],
        b'2' => [30, 1, 1, 14, 16, 16, 31],
        b'3' => [30, 1, 1, 14, 1, 1, 30],
        b'4' => [17, 17, 17, 31, 1, 1, 1],
        b'5' => [31, 16, 16, 30, 1, 1, 30],
        b'6' => [15, 16, 16, 30, 17, 17, 14],
        b'7' => [31, 1, 2, 4, 8, 8, 8],
        b'8' => [14, 17, 17, 14, 17, 17, 14],
        b'9' => [14, 17, 17, 15, 1, 1, 30],
        b'+' => [0, 4, 4, 31, 4, 4, 0],
        b'-' => [0, 0, 0, 31, 0, 0, 0],
        b'/' => [1, 1, 2, 4, 8, 16, 16],
        b'.' => [0, 0, 0, 0, 0, 6, 6],
        b'<' => [1, 2, 4, 8, 4, 2, 1],
        b'>' => [16, 8, 4, 2, 4, 8, 16],
        b'_' => [0, 0, 0, 0, 0, 0, 31],
        b'%' => [25, 26, 2, 4, 8, 11, 19],
        _ => [0; 7],
    }
}

pub unsafe fn init() {
    for c in 32..=95 {
        glNewList(c as u32, GL_COMPILE);
        glBegin(GL_QUADS);
        for (y, mask) in glyph(c).into_iter().enumerate() {
            for x in 0..5 {
                if mask & (16 >> x) != 0 {
                    let (x, y) = (x as f32, y as f32);
                    glVertex2f(x, y);
                    glVertex2f(x + 1.08, y);
                    glVertex2f(x + 1.08, y + 1.04);
                    glVertex2f(x, y + 1.04);
                }
            }
        }
        glEnd();
        glTranslatef(6., 0., 0.);
        glEndList();
    }
}
unsafe fn color(c: u32, a: u8) {
    glColor4ub((c >> 16) as u8, (c >> 8) as u8, c as u8, a)
}
unsafe fn rect(x: f32, y: f32, w: f32, h: f32, c: u32, a: u8) {
    color(c, a);
    glRectf(x, y, x + w, y + h);
}
unsafe fn text(x: f32, y: f32, size: f32, c: u32, t: &str) {
    color(c, 255);
    glPushMatrix();
    glTranslatef(x, y, 0.);
    glScalef(size, size, 1.);
    glCallLists(t.len() as i32, GL_UNSIGNED_BYTE, t.as_ptr().cast());
    glPopMatrix();
}
unsafe fn number(x: f32, y: f32, size: f32, n: u32) {
    use std::io::Write;
    let mut digits = [0; 10];
    let mut dest = digits.as_mut_slice();
    write!(dest, "{n}").unwrap();
    let count = 10 - dest.len();
    text(
        x,
        y,
        size,
        WHITE,
        std::str::from_utf8(&digits[..count]).unwrap(),
    );
}
pub fn scale(w: i32, h: i32) -> f32 {
    (h as f32 / 720.).min(w as f32 / 620.)
}
pub fn click(w: i32, h: i32, x: i32, y: i32) -> Option<(usize, f64)> {
    let k = scale(w, h);
    let x = (x - w / 2) as f32 / k;
    let y = (y - h / 2) as f32 / k + 147.;
    if x.abs() > 249. || !(0.0..350.).contains(&y) {
        return None;
    }
    let row = (y / 50.) as usize;
    let dir = if x > 193. {
        1.
    } else if (0.0..51.).contains(&x) {
        -1.
    } else {
        0.
    };
    Some((row, dir))
}
unsafe fn panel(m: &Menu, s: Settings, aspect: f64, dead: bool) {
    rect(-274., -256., 548., 512., INK, 247);
    rect(-274., -256., 548., 5., MINT, 255);
    text(-239., -221., 4., WHITE, "VECTOR / SETUP");
    let alt = if s.horizontal { "V" } else { "H" };
    text(
        -239.,
        -172.,
        2.,
        GRAY,
        &format!("{} FOV   {:.6}   /   RAW INPUT", alt, s.other_angle(aspect)),
    );
    let labels = [
        "FOV AXIS",
        "FOV",
        "DPI",
        "CM/360",
        "SOUND",
        if dead { "RESTART" } else { "RESUME" },
        "QUIT",
    ];
    for (i, label) in labels.iter().enumerate() {
        let y = -147. + 50. * i as f32;
        let selected = m.row == i;
        if selected {
            rect(-249., y, 498., 46., 0x224450, 255);
            rect(-249., y, 4., 46., MINT, 255);
        }
        let c = if selected { MINT } else { WHITE };
        text(-230., y + 16., 2., c, label);
        if i >= 5 {
            text(211., y + 16., 2., c, ">");
            continue;
        }
        let value = match i {
            _ if selected && !m.entry.is_empty() => format!("{}_", m.entry),
            0 => if s.horizontal {
                "HORIZONTAL"
            } else {
                "VERTICAL"
            }
            .into(),
            4 => if s.sound { "ON" } else { "OFF" }.into(),
            2 => s.dpi.to_string(),
            _ => format!("{:.6}", s.value(i)),
        };
        let k = 2.0_f32.min(25. / value.len() as f32);
        text(124. - value.len() as f32 * 3. * k, y + 16., k, c, &value);
        text(18., y + 16., 2., GRAY, "<");
        text(211., y + 16., 2., GRAY, ">");
    }
    if m.invalid {
        text(-230., 216., 2., RED, "INVALID VALUE")
    } else if m.save_failed {
        text(-230., 216., 2., RED, "CANNOT WRITE VECTOR.INI")
    }
}
pub unsafe fn draw(g: &Game, s: Settings, menu: Option<&Menu>, w: i32, h: i32, fps: u32) {
    let k = scale(w, h);
    let (x, y) = (w as f32 * 0.5 / k, h as f32 * 0.5 / k);
    glMatrixMode(GL_PROJECTION);
    glLoadIdentity();
    glOrtho(-x as f64, x as f64, y as f64, -y as f64, -1., 1.);
    glMatrixMode(GL_MODELVIEW);
    glLoadIdentity();
    glEnable(GL_BLEND);
    if g.hurt > 0. {
        rect(-x, -y, 2. * x, 2. * y, RED, (g.hurt * 280.) as u8);
    }
    rect(-x + 25., -y + 24., 149., 32., INK, 206);
    text(-x + 37., -y + 33., 2., MINT, "FPS");
    number(-x + 90., -y + 33., 2., fps);
    rect(-95., -y + 20., 190., 43., INK, 227);
    text(-79., -y + 34., 2., GRAY, "KILLS");
    number(4., -y + 31., 3., g.kills);
    rect(-x + 26., y - 87., 234., 63., INK, 226);
    let c = if g.hp > 30 { MINT } else { RED };
    text(-x + 42., y - 73., 3., c, "+");
    number(-x + 69., y - 76., 4., g.hp as u32);
    for i in 0..10 {
        rect(
            -x + 42. + 20. * i as f32,
            y - 42.,
            17.,
            7.,
            if g.hp > 10 * i { c } else { 0x425460 },
            255,
        );
    }
    rect(x - 212., y - 87., 186., 63., INK, 226);
    text(x - 196., y - 71., 2., WHITE, "DASH");
    if g.dash <= 0. {
        text(x - 103., y - 71., 2., MINT, "READY")
    }
    rect(x - 196., y - 42., 154., 7., 0x425460, 255);
    rect(
        x - 196.,
        y - 42.,
        154. * (1. - g.dash / DASH),
        7.,
        MINT,
        255,
    );
    if menu.is_some() || g.hp == 0 {
        rect(-x, -y, 2. * x, 2. * y, INK, 154);
    }
    if let Some(m) = menu {
        panel(m, s, w as f64 / h as f64, g.hp == 0);
    } else if g.hp == 0 {
        rect(-212., -105., 424., 210., INK, 244);
        text(-159., -67., 6., RED, "GAME OVER");
        text(
            -153.,
            1.,
            2.,
            WHITE,
            &format!(
                "KILLS {}   ACCURACY {:.1}%",
                g.kills,
                100. * g.hits as f32 / g.shots.max(1) as f32
            ),
        );
        rect(-101., 39., 202., 48., MINT, 255);
        text(-62., 53., 3., INK, "RESTART");
    } else {
        for _ in 0..4 {
            rect(3., -2., 10., 4., INK, 219);
            rect(4., -1., 8., 2., WHITE, 255);
            if g.hit > 0. {
                glPushMatrix();
                glRotatef(45., 0., 0., 1.);
                rect(
                    10.,
                    -1.5,
                    9.,
                    3.,
                    if g.hit > 0.12 { RED } else { WHITE },
                    255,
                );
                glPopMatrix();
            }
            glRotatef(90., 0., 0., 1.);
        }
        rect(-1., -1., 2., 2., WHITE, 255);
    }
    glDisable(GL_BLEND);
}
