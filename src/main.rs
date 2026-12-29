#![windows_subsystem = "windows"]

mod audio;
mod game;
mod hud;
#[cfg(test)]
mod preview;
mod render;
mod settings;
mod window;

use game::*;
use settings::*;
use std::{
    ptr::null_mut,
    time::{Duration, Instant},
};
use window::Window;
use windows_sys::Win32::{
    Graphics::OpenGL::SwapBuffers,
    UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*},
};

struct App {
    game: Game,
    settings: Settings,
    menu: Option<Menu>,
    input: Input,
    quit: bool,
    elapsed: f64,
}

impl App {
    fn active(&self) -> bool {
        self.menu.is_none() && self.game.hp > 0
    }
    fn pause(&mut self) {
        self.input = Input::default();
        self.menu.get_or_insert_with(Menu::default);
    }
    fn resume(&mut self) {
        let Some(m) = self.menu.as_mut() else { return };
        if !m.commit(&mut self.settings) {
            return;
        }
        if !m.save_failed && self.settings.save().is_err() {
            m.save_failed = true;
            return;
        }
        self.menu = None;
        if self.game.hp == 0 {
            self.game = Game::new()
        }
    }
    fn select(&mut self, row: usize, dir: f64, aspect: f64, fine: bool) {
        let Some(m) = self.menu.as_mut() else { return };
        if row == 6 {
            self.quit = true;
            return;
        }
        if !m.commit(&mut self.settings) {
            return;
        }
        m.row = row;
        match row {
            5 => self.resume(),
            0 | 4 => m.adjust(&mut self.settings, aspect, 1., false),
            _ if dir != 0. => m.adjust(&mut self.settings, aspect, dir, fine),
            _ => {}
        }
    }
    fn key(&mut self, v: u16, repeat: bool, aspect: f64, fine: bool) {
        if repeat && !matches!(v, VK_LEFT | VK_RIGHT | VK_BACK | VK_UP | VK_DOWN) {
            return;
        }
        if matches!(v, VK_F1 | VK_ESCAPE) {
            if let Some(m) = &mut self.menu {
                if v == VK_ESCAPE && !m.entry.is_empty() {
                    m.entry.clear();
                    m.invalid = false;
                } else {
                    self.resume()
                }
            } else {
                self.pause()
            }
            return;
        }
        if let Some(m) = &mut self.menu {
            match v {
                VK_UP | VK_DOWN | VK_TAB => {
                    if m.commit(&mut self.settings) {
                        let up = v == VK_UP || (v == VK_TAB && fine);
                        m.row = if up { (m.row + 6) % 7 } else { (m.row + 1) % 7 };
                    }
                }
                VK_BACK => {
                    m.entry.pop();
                    m.invalid = false;
                }
                VK_LEFT | VK_RIGHT => m.adjust(
                    &mut self.settings,
                    aspect,
                    if v == VK_LEFT { -1. } else { 1. },
                    fine,
                ),
                VK_RETURN | VK_SPACE => {
                    let row = m.row;
                    self.select(row, 0., aspect, fine);
                }
                VK_OEM_PERIOD | VK_OEM_COMMA | VK_DECIMAL => m.digit('.'),
                48..=57 => m.digit(v as u8 as char),
                VK_NUMPAD0..=VK_NUMPAD9 => m.digit((v - VK_NUMPAD0 + 48) as u8 as char),
                _ => {}
            }
        } else if self.game.hp == 0 {
            if v == VK_RETURN {
                self.game = Game::new();
                self.input = Input::default();
            }
        } else if v == VK_SHIFT {
            self.input.dash = true;
        } else if v == VK_SPACE {
            self.input.jump = true;
        }
    }
    unsafe fn events(&mut self, win: &mut Window) {
        let mut msg = MSG::default();
        while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
            match msg.message {
                WM_QUIT => {
                    self.quit = true;
                    return;
                }
                WM_INPUT if self.active() => {
                    if let Some((x, y)) = window::raw(msg.lParam) {
                        let k = self.settings.radians_per_count();
                        self.game.look(x as f64 * k, y as f64 * k);
                    }
                }
                WM_KEYDOWN => {
                    let v = msg.wParam as u16;
                    let repeat = msg.lParam & (1 << 30) != 0;
                    if v == VK_F11 && !repeat {
                        win.toggle();
                    } else {
                        let (w, h) = win.size();
                        self.key(v, repeat, w as f64 / h as f64, down(VK_SHIFT));
                    }
                }
                WM_LBUTTONDOWN => {
                    if self.active() {
                        self.input.shoot = true;
                        self.game.shoot();
                    } else {
                        let (w, h) = win.size();
                        let x = msg.lParam as i16 as i32;
                        let y = (msg.lParam >> 16) as i16 as i32;
                        if self.menu.is_none() {
                            let k = hud::scale(w, h);
                            if ((x - w / 2) as f32 / k).abs() <= 101.
                                && (39.0..87.0).contains(&((y - h / 2) as f32 / k))
                            {
                                self.key(VK_RETURN, false, w as f64 / h as f64, false);
                            }
                        } else if let Some((row, dir)) = hud::click(w, h, x, y) {
                            self.select(row, dir, w as f64 / h as f64, down(VK_SHIFT));
                        }
                    }
                }
                WM_LBUTTONUP => self.input.shoot = false,
                _ => {}
            }
            DispatchMessageW(&msg);
        }
    }
    unsafe fn simulate(&mut self, dt: f64) {
        self.elapsed += dt.min(0.1);
        if self.elapsed < STEP as f64 {
            return;
        }
        self.input.forward = down(VK_W) as u8 as f32 - down(VK_S) as u8 as f32;
        self.input.right = down(VK_D) as u8 as f32 - down(VK_A) as u8 as f32;
        let jump = down(VK_SPACE);
        while self.elapsed >= STEP as f64 {
            self.input.jump |= jump;
            self.game.tick(&self.input);
            self.input.jump = false;
            self.input.dash = false;
            self.elapsed -= STEP as f64;
        }
    }
}
unsafe fn down(v: u16) -> bool {
    GetAsyncKeyState(v as i32) < 0
}

unsafe fn run() -> Result<(), &'static str> {
    let mut win = Window::create()?;
    render::init();
    let mut app = App {
        game: Game::new(),
        settings: Settings::load(),
        menu: None,
        input: Input::default(),
        quit: false,
        elapsed: 0.,
    };
    let audio = audio::start();
    win.register_mouse()?;
    ShowWindow(win.handle, SW_SHOW);
    let mut last = Instant::now();
    let mut sample = last;
    let (mut frames, mut fps) = (0u32, 0u32);
    loop {
        let was_active = app.active();
        app.events(&mut win);
        if app.quit {
            if let Some(m) = &mut app.menu {
                m.commit(&mut app.settings);
                let _ = app.settings.save();
            }
            return Ok(());
        }
        let now = Instant::now();
        let dt = now.duration_since(last).as_secs_f64();
        last = now;
        if GetForegroundWindow() != win.handle || IsIconic(win.handle) != 0 {
            win.capture(false);
            app.pause();
            std::thread::sleep(Duration::from_millis(40));
            continue;
        }
        if app.active() && was_active {
            app.simulate(dt);
        }
        win.capture(app.active());
        if let Some(sound) = app.game.sound.take() {
            if app.settings.sound {
                let _ = audio.try_send(sound);
            }
        }
        let (w, h) = win.size();
        render::scene(&app.game, app.settings, w, h);
        hud::draw(&app.game, app.settings, app.menu.as_ref(), w, h, fps);
        SwapBuffers(win.dc);
        frames += 1;
        let interval = now.duration_since(sample).as_secs_f64();
        if interval >= 0.35 {
            fps = (frames as f64 / interval).round() as u32;
            frames = 0;
            sample = now;
        }
        if !app.active() {
            std::thread::sleep(Duration::from_millis(15));
        }
    }
}

fn main() {
    unsafe {
        if let Err(reason) = run() {
            let message = std::ffi::CString::new(reason).unwrap();
            MessageBoxA(
                null_mut(),
                message.as_ptr().cast(),
                c"Vector".as_ptr().cast(),
                MB_ICONERROR,
            );
        }
    }
}
