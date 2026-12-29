use std::{
    f64::consts::{PI, TAU},
    ops::{Add, Mul, Sub},
};

pub const STEP: f32 = 1. / 240.;
pub const EDGE: f32 = 18.;
pub const RADIUS: f32 = 0.79;
pub const DASH: f32 = 1.2;
pub const FIRE: f32 = 0.09;
pub const BLOCKS: [[f32; 4]; 6] = [
    [-7., -6., 1.9, 1.6],
    [7., -6., 1.9, 1.6],
    [-7., 6., 1.9, 1.6],
    [7., 6., 1.9, 1.6],
    [-14., 0., 1.1, 2.5],
    [14., 0., 1.1, 2.5],
];

#[derive(Clone, Copy, Default, Debug, PartialEq)]
pub struct V(pub f32, pub f32, pub f32);
impl Add for V {
    type Output = Self;
    fn add(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1, self.2 + b.2)
    }
}
impl Sub for V {
    type Output = Self;
    fn sub(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1, self.2 - b.2)
    }
}
impl Mul<f32> for V {
    type Output = Self;
    fn mul(self, b: f32) -> Self {
        Self(self.0 * b, self.1 * b, self.2 * b)
    }
}
impl V {
    fn dot(self, b: Self) -> f32 {
        self.0 * b.0 + self.1 * b.1 + self.2 * b.2
    }
    fn unit(self) -> Self {
        self * (1. / self.dot(self).sqrt().max(0.0001))
    }
}

fn wall_distance(p: V, d: V) -> f32 {
    let mut best = 100.;
    if d.1 < 0. {
        best = (-p.1 / d.1).min(best);
    }
    for (x, v) in [(p.0, d.0), (p.2, d.2)] {
        if v != 0. {
            best = best.min((EDGE.copysign(v) - x) / v);
        }
    }
    // Slab test. A parallel ray can miss a slab without crossing either plane.
    for [x, z, w, l] in BLOCKS {
        let (mut enter, mut exit) = (0.0_f32, best);
        for (a, b, r) in [(p.0 - x, d.0, w), (p.2 - z, d.2, l), (p.1 - 2., d.1, 2.)] {
            if b.abs() < 1e-7 {
                if a.abs() > r {
                    exit = -1.;
                    break;
                }
            } else {
                let (u, v) = ((-r - a) / b, (r - a) / b);
                enter = enter.max(u.min(v));
                exit = exit.min(u.max(v));
            }
        }
        if enter <= exit {
            best = enter;
        }
    }
    best
}

#[derive(Default)]
pub struct Input {
    pub forward: f32,
    pub right: f32,
    pub jump: bool,
    pub dash: bool,
    pub shoot: bool,
}

#[derive(Clone, Copy, Default)]
pub struct Bot {
    pub pos: V,
    pub reload: f32,
    pub dead: f32,
    pub flash: f32,
    pub hp: u8,
}
#[derive(Clone, Copy)]
pub struct Bolt {
    pub pos: V,
    pub vel: V,
}
#[derive(Clone, Copy)]
pub struct Spark {
    pub pos: V,
    vel: V,
    pub life: f32,
}
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Sound {
    Shot,
    Hit,
    Kill,
    Hurt,
}

pub struct Game {
    pub pos: V,
    pub yaw: f64,
    pub pitch: f64,
    pub time: f32,
    pub bob: f32,
    pub dash: f32,
    pub cooldown: f32,
    pub hurt: f32,
    pub hit: f32,
    pub kills: u32,
    pub hp: i32,
    pub shots: u32,
    pub hits: u32,
    pub bots: [Bot; 8],
    pub bolts: Vec<Bolt>,
    pub sparks: Vec<Spark>,
    pub sound: Option<Sound>,
    pub impact: V,
    vy: f32,
    burst: V,
}

fn patrol(i: usize, t: f32) -> V {
    let phase = t * (0.63 + 0.038 * i as f32) + [0., -1., 1.6, 3., 2., -2., 1., 4.][i];
    let h = 1.65 + 0.75 * (1. - (phase * 1.6).cos());
    let x = 11.5 * phase.sin();
    match i {
        0 => V(x, h, -12.),
        1 => V(x, h, -1.),
        2 => V(x, h, 1.),
        3 => V(x, h, 15.),
        4 => V(-11., h, x),
        5 => V(11., h, x),
        6 => V(-2.6, h, x),
        _ => V(2.6, h, x),
    }
}

impl Game {
    fn walk(&mut self, input: &Input) {
        let (s, c) = (self.yaw as f32).sin_cos();
        let dir = V(
            c * input.right + s * input.forward,
            0.,
            s * input.right - c * input.forward,
        )
        .unit();
        if input.dash && self.dash <= 0. {
            self.dash = DASH;
            self.burst = if dir == V::default() {
                V(s, 0., -c)
            } else {
                dir
            };
        }
        let v = if self.dash > DASH - 0.125 {
            self.burst * 36.
        } else {
            dir * 11.5
        };
        self.dash = (self.dash - STEP).max(0.);
        if input.jump && self.pos.1 <= 1.65 {
            self.vy = 9.;
        }
        self.vy -= 27. * STEP;
        self.pos.1 = (self.pos.1 + self.vy * STEP).max(1.65);
        if self.pos.1 <= 1.65 {
            self.vy = 0.;
        }
        let r = 0.36;
        let old = self.pos;
        self.pos.0 = (old.0 + v.0 * STEP).clamp(-EDGE + r, EDGE - r);
        self.pos.2 = (old.2 + v.2 * STEP).clamp(-EDGE + r, EDGE - r);
        for [x, z, w, l] in BLOCKS {
            if (self.pos.0 - x).abs() < w + r && (old.2 - z).abs() < l + r {
                self.pos.0 = old.0;
            }
            if (self.pos.0 - x).abs() < w + r && (self.pos.2 - z).abs() < l + r {
                self.pos.2 = old.2;
            }
        }
        self.bob += (self.pos - old).dot(self.pos - old).sqrt() * 1.4;
    }
    pub fn tick(&mut self, input: &Input) {
        if self.hp <= 0 {
            return;
        }
        self.time += STEP;
        self.walk(input);
        self.hurt = (self.hurt - STEP).max(0.);
        self.hit = (self.hit - STEP).max(0.);
        self.cooldown = (self.cooldown - STEP).max(0.);
        if input.shoot {
            self.shoot()
        }
        let difficulty = (self.kills as f32 / 50.).min(1.);
        for (i, b) in self.bots.iter_mut().enumerate() {
            b.pos = patrol(i, self.time);
            b.flash = (b.flash - STEP).max(0.);
            if b.dead > 0. {
                b.dead -= STEP;
                b.hp = 2;
                b.reload = 1.6;
                continue;
            }
            b.reload -= STEP;
            if b.reload <= 0. {
                let r = self.pos - b.pos;
                let d = r.unit();
                if r.dot(r) > 2.25 && wall_distance(b.pos, d) >= r.dot(d) {
                    self.bolts.push(Bolt {
                        pos: b.pos,
                        vel: d * (13. + difficulty * 10.),
                    });
                    b.reload = 3.2 + i as f32 * 0.09 - difficulty * 1.45;
                } else {
                    b.reload = 0.36;
                }
            }
        }
        self.bolts.retain_mut(|b| {
            b.pos = b.pos + b.vel * STEP;
            let V(x, y, z) = b.pos;
            if x.abs() > EDGE
                || z.abs() > EDGE
                || !(0.0..=8.0).contains(&y)
                || BLOCKS
                    .iter()
                    .any(|&[a, c, w, l]| y <= 4. && (x - a).abs() < w && (z - c).abs() < l)
            {
                return false;
            }
            let V(dx, dy, dz) = b.pos - self.pos;
            if dx * dx + dz * dz < 0.34 && (-1.7..0.45).contains(&dy) {
                self.hp = (self.hp - 16).max(0);
                self.hurt = 0.28;
                self.sound = Some(Sound::Hurt);
                return false;
            }
            true
        });
        self.sparks.retain_mut(|p| {
            p.pos = p.pos + p.vel * STEP;
            p.vel.1 -= 10. * STEP;
            p.life -= STEP;
            p.life > 0.
        });
    }

    pub fn new() -> Self {
        Self {
            pos: V(0., 1.65, 10.),
            yaw: 0.,
            pitch: 0.,
            time: 0.,
            bob: 0.,
            dash: 0.,
            cooldown: 0.,
            hurt: 0.,
            hit: 0.,
            hp: 100,
            kills: 0,
            shots: 0,
            hits: 0,
            vy: 0.,
            burst: V::default(),
            impact: V::default(),
            sound: None,
            bots: std::array::from_fn(|i| Bot {
                pos: patrol(i, 0.),
                reload: 2. + i as f32 * 0.41,
                hp: 2,
                ..Bot::default()
            }),
            bolts: Vec::with_capacity(32),
            sparks: Vec::with_capacity(128),
        }
    }
    pub fn look(&mut self, x: f64, y: f64) {
        self.yaw = (self.yaw + x) % TAU;
        self.pitch = (self.pitch - y).clamp(-PI * 0.4999, PI * 0.4999);
    }
    pub fn aim(&self) -> V {
        let (s, c) = (self.yaw as f32).sin_cos();
        let (u, v) = (self.pitch as f32).sin_cos();
        V(s * v, u, -c * v)
    }
    pub fn shoot(&mut self) {
        if self.hp <= 0 || self.cooldown > 0. {
            return;
        }
        self.cooldown += FIRE;
        self.shots += 1;
        let d = self.aim();
        let mut best = wall_distance(self.pos, d);
        let mut target = None;
        for (i, b) in self.bots.iter().enumerate() {
            if b.dead > 0. {
                continue;
            }
            let r = b.pos - self.pos;
            let t = d.dot(r);
            let det = RADIUS * RADIUS - r.dot(r) + t * t;
            if det >= 0. && t + det.sqrt() > 0. {
                let dist = (t - det.sqrt()).max(0.);
                if dist < best {
                    best = dist;
                    target = Some(i);
                }
            }
        }
        self.impact = self.pos + d * best;
        self.sound = Some(Sound::Shot);
        let mut count = 4;
        if let Some(i) = target {
            self.hits += 1;
            self.hit = 0.12;
            let b = &mut self.bots[i];
            b.hp -= 1;
            b.flash = 0.07;
            self.sound = Some(Sound::Hit);
            if b.hp == 0 {
                b.dead = 1.7;
                self.kills += 1;
                count = 24;
                self.hit = 0.23;
                self.hp = (self.hp + 6).min(100);
                self.sound = Some(Sound::Kill);
            }
        }
        for i in 0..count {
            let a = i as f32 * 2.4 + self.time;
            self.sparks.push(Spark {
                pos: self.impact - d * 0.03,
                vel: V(a.cos(), (a * 2.1).sin() + 0.4, a.sin()) * (2. + (a * 3.).cos()),
                life: 0.24,
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cover_and_nearest() {
        let mut g = Game::new();
        g.pos.0 = 7.;
        g.bots[0].pos = V(7., 1.65, 0.);
        g.shoot();
        assert_eq!(g.hits, 0);
        assert!((g.impact.2 - 7.6).abs() < 0.0001);
        g.pos.0 = 0.;
        g.bots[0].pos.0 = 0.;
        g.bots[1].pos = V(0., 1.65, 3.);
        g.cooldown = 0.;
        g.shoot();
        assert_eq!(g.bots[1].hp, 1);
        assert_eq!(g.bots[0].hp, 2);
    }
    #[test]
    fn dash_stops_at_wall() {
        let mut g = Game::new();
        g.pos.0 = 7.;
        for _ in 0..50 {
            g.tick(&Input {
                forward: 1.,
                dash: true,
                ..Input::default()
            })
        }
        assert!(g.pos.2 >= 7.96 && g.pos.2 < 8.2);
    }
    #[test]
    fn untouched_player_dies() {
        let mut g = Game::new();
        for _ in 0..4800 {
            g.tick(&Input::default())
        }
        assert_eq!(g.hp, 0);
    }
}
