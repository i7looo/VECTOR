use crate::{game::*, hud, render, settings::*, window::Window};
use std::{ffi::CStr, io::Write};
use windows_sys::Win32::Graphics::OpenGL::*;

#[test]
#[ignore = "requires a Windows desktop and OpenGL"]
fn preview() {
    unsafe {
        let mut win = Window::create().unwrap();
        win.register_mouse().unwrap();
        check_messages(&mut win);
        let (w, h) = win.size();
        println!(
            "{w}x{h} {:?}",
            CStr::from_ptr(glGetString(GL_RENDERER).cast())
        );
        render::init();
        let mut g = Game::new();
        let s = Settings::default();
        let mut previous = Vec::new();
        for (name, menu) in [
            ("arena", None),
            ("action", None),
            ("setup", Some(Menu::default())),
            ("narrow", Some(Menu::default())),
        ] {
            let w = if name == "narrow" {
                w.min(h * 9 / 16)
            } else {
                w
            };
            if name == "action" {
                for _ in 0..350 {
                    g.tick(&Input::default());
                }
                g.look(0.34, -0.03);
                g.shoot();
            }
            render::scene(&g, s, w, h);
            hud::draw(&g, s, menu.as_ref(), w, h, 0);
            let mut pixels = vec![0u8; (w * h * 3) as usize];
            glPixelStorei(GL_PACK_ALIGNMENT, 1);
            glReadPixels(
                0,
                0,
                w,
                h,
                GL_RGB,
                GL_UNSIGNED_BYTE,
                pixels.as_mut_ptr().cast(),
            );
            assert_eq!(glGetError(), GL_NO_ERROR);
            let marked = pixels
                .as_chunks::<3>()
                .0
                .iter()
                .filter(|p| {
                    if menu.is_some() {
                        p[0] < 80 && p[1] > 240
                    } else {
                        p[0] > 220 && p[1] < 70
                    }
                })
                .count();
            assert!(marked > 50, "missing highlights in {name}");
            assert!(pixels != previous);
            let mut file = std::fs::File::create(format!("target/{name}.ppm")).unwrap();
            write!(file, "P6\n{w} {h}\n255\n").unwrap();
            for row in pixels.chunks_exact(w as usize * 3).rev() {
                file.write_all(row).unwrap()
            }
            previous = pixels;
        }
        // Offscreen throughput only. Excludes window presentation and input polling.
        let input = Input {
            shoot: true,
            forward: 1.,
            right: 1.,
            ..Default::default()
        };
        for n in [120, 1200] {
            glFinish();
            let start = std::time::Instant::now();
            for _ in 0..n {
                g.look(0.004, 0.);
                g.tick(&input);
                render::scene(&g, s, w, h);
                hud::draw(&g, s, None, w, h, 123);
            }
            glFinish();
            println!(
                "{n} offscreen frames: {:.0} frames/s",
                n as f64 / start.elapsed().as_secs_f64()
            );
            assert_eq!(glGetError(), GL_NO_ERROR);
        }
    }
}

unsafe fn check_messages(win: &mut Window) {
    use windows_sys::Win32::UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*};
    let mut app = crate::App {
        game: Game::new(),
        settings: Settings::default(),
        input: Input::default(),
        menu: None,
        quit: false,
        elapsed: 0.,
    };
    PostMessageW(win.handle, WM_LBUTTONDOWN, 0, 0);
    PostMessageW(win.handle, WM_LBUTTONUP, 0, 0);
    for key in [
        VK_F1,
        VK_RIGHT,
        VK_DOWN,
        VK_7,
        VK_2,
        VK_OEM_COMMA,
        VK_5,
        VK_RETURN,
    ] {
        assert_ne!(PostMessageW(win.handle, WM_KEYDOWN, key as usize, 0), 0);
    }
    app.events(win);
    assert_eq!(app.game.shots, 1);
    assert!(!app.input.shoot);
    assert!(!app.settings.horizontal);
    assert_eq!(app.settings.angle, 72.5);
}
