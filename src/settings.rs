use std::{f64::consts::TAU, fs, io, path::PathBuf};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub horizontal: bool,
    pub angle: f64,
    pub dpi: f64,
    pub cm: f64,
    pub sound: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            horizontal: true,
            angle: 106.0,
            dpi: 800.0,
            cm: 35.0,
            sound: true,
        }
    }
}

impl Settings {
    pub fn radians_per_count(self) -> f64 {
        TAU * 2.54 / (self.dpi * self.cm)
    }

    // Half extents of the frustum at unit distance. Never round the derived axis.
    pub fn projection(self, aspect: f64) -> (f64, f64) {
        let t = (self.angle.to_radians() * 0.5).tan();
        if self.horizontal {
            (t, t / aspect)
        } else {
            (t * aspect, t)
        }
    }

    pub fn other_angle(self, aspect: f64) -> f64 {
        let (x, y) = self.projection(aspect);
        2.0 * (if self.horizontal { y } else { x }).atan().to_degrees()
    }

    pub fn switch(&mut self, aspect: f64) {
        self.angle = self.other_angle(aspect);
        self.horizontal = !self.horizontal;
    }

    pub fn value(self, row: usize) -> f64 {
        match row {
            1 => self.angle,
            2 => self.dpi,
            3 => self.cm,
            _ => 0.0,
        }
    }

    pub fn set(&mut self, row: usize, v: f64) -> bool {
        match row {
            1 if v > 0.0 && v < 180.0 => self.angle = v,
            2 if (1.0..=100000.0).contains(&v) && v.fract() == 0.0 => self.dpi = v,
            3 if (0.01..=9999.0).contains(&v) => self.cm = v,
            _ => return false,
        }
        true
    }

    fn path() -> io::Result<PathBuf> {
        Ok(std::env::current_exe()?.with_file_name("vector.ini"))
    }

    pub fn load() -> Self {
        Self::parse(
            &Self::path()
                .and_then(fs::read_to_string)
                .unwrap_or_default(),
        )
    }

    fn parse(text: &str) -> Self {
        let mut s = Self::default();
        for (key, value) in text.lines().filter_map(|l| l.split_once('=')) {
            let value = value.trim();
            let row = match key.trim() {
                "axis" => {
                    s.horizontal = value != "vertical";
                    continue;
                }
                "sound" => {
                    s.sound = value != "off";
                    continue;
                }
                "fov" => 1,
                "dpi" => 2,
                "cm360" => 3,
                _ => continue,
            };
            if let Ok(v) = value.replace(',', ".").parse() {
                s.set(row, v);
            }
        }
        s
    }

    fn encode(self) -> String {
        let axis = if self.horizontal {
            "horizontal"
        } else {
            "vertical"
        };
        let sound = if self.sound { "on" } else { "off" };
        format!(
            "axis={axis}\nfov={}\ndpi={}\ncm360={}\nsound={sound}\n",
            self.angle, self.dpi, self.cm
        )
    }
    pub fn save(self) -> io::Result<()> {
        fs::write(Self::path()?, self.encode())
    }
}

#[derive(Default)]
pub struct Menu {
    pub row: usize,
    pub entry: String,
    pub invalid: bool,
    pub save_failed: bool,
}

impl Menu {
    pub fn commit(&mut self, s: &mut Settings) -> bool {
        if self.entry.is_empty() {
            return true;
        }
        self.invalid = !self.entry.parse().is_ok_and(|v| s.set(self.row, v));
        if !self.invalid {
            self.entry.clear();
        }
        !self.invalid
    }

    pub fn digit(&mut self, c: char) {
        if !(1..=3).contains(&self.row) || self.entry.len() >= 14 {
            return;
        }
        if c == '.' && (self.row == 2 || self.entry.contains('.')) {
            return;
        }
        self.invalid = false;
        self.entry.push(c);
    }

    pub fn adjust(&mut self, s: &mut Settings, aspect: f64, dir: f64, fine: bool) {
        if !self.commit(s) {
            return;
        }
        match self.row {
            0 => s.switch(aspect),
            1..=3 => {
                let step = match (self.row, fine) {
                    (2, true) => 1.0,
                    (2, false) => 50.0,
                    (_, true) => 0.001,
                    _ => 0.1,
                };
                s.set(
                    self.row,
                    ((s.value(self.row) + dir * step) * 1e6).round() / 1e6,
                );
            }
            4 => s.sound = !s.sound,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn axis_round_trip() {
        for a in [4. / 3., 16. / 9., 32. / 9., 9. / 16.] {
            let mut s = Settings::default();
            let (x, y) = s.projection(a);
            s.switch(a);
            let (u, v) = s.projection(a);
            assert!((x - u).abs() < 1e-12 && (y - v).abs() < 1e-12);
            assert_eq!(v, s.projection(a * 2.).1);
            s.switch(a);
            assert!((s.angle - 106.).abs() < 1e-11);
        }
    }
    #[test]
    fn full_turn() {
        let mut s = Settings {
            cm: 25.4,
            ..Settings::default()
        };
        for dpi in [400., 800., 3200.] {
            s.dpi = dpi;
            assert!((s.radians_per_count() * dpi * 10. - TAU).abs() < 1e-12);
            s.switch(1.6);
        }
    }
    #[test]
    fn custom_distance_from_keyboard() {
        let mut s = Settings::default();
        let mut m = Menu {
            row: 3,
            ..Menu::default()
        };
        for ch in "27.123456".chars() {
            m.digit(ch);
        }
        assert!(m.commit(&mut s));
        assert_eq!(s.cm, 27.123456);
        m.adjust(&mut s, 1.7, 1., true);
        assert_eq!(s.cm, 27.124456);
        m.row = 1;
        for ch in "180".chars() {
            m.digit(ch);
        }
        assert!(!m.commit(&mut s));
        assert_eq!(s.angle, 106.);
    }
    #[test]
    fn raw_input_packet_sizes() {
        let s = Settings {
            dpi: 1600.,
            cm: 25.4,
            ..Settings::default()
        };
        let mut game = crate::game::Game::new();
        for _ in 0..16000 {
            game.look(s.radians_per_count(), 0.);
        }
        assert!(game.yaw.sin().abs() < 1e-10);
        assert!(game.yaw.cos() > 0.999999);
        game.look(-4000. * s.radians_per_count(), 0.);
        assert!((game.aim().0 + 1.).abs() < 1e-6);
    }
    #[test]
    fn config() {
        let s = Settings::parse("fov=NaN\ndpi=0\ncm360=25,4321789\naxis=vertical");
        assert_eq!(
            s,
            Settings {
                horizontal: false,
                cm: 25.4321789,
                ..Settings::default()
            }
        );
        assert_eq!(s, Settings::parse(&s.encode()));
    }
}
