use std::ptr::{null, null_mut};
use windows_sys::{
    core::w,
    Win32::{
        Foundation::*,
        Graphics::{Gdi::*, OpenGL::*},
        System::LibraryLoader::GetModuleHandleW,
        UI::{HiDpi::*, Input::*, WindowsAndMessaging::*},
    },
};

pub struct Window {
    pub handle: HWND,
    pub dc: HDC,
    context: HGLRC,
    captured: bool,
    bounds: RECT,
    fullscreen: bool,
}
unsafe extern "system" fn wnd_proc(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    if msg == WM_CLOSE {
        PostQuitMessage(0);
        return 0;
    }
    DefWindowProcW(hwnd, msg, w, l)
}

impl Window {
    pub unsafe fn create() -> Result<Self, &'static str> {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let name = w!("Vector");
        let class = WNDCLASSW {
            style: CS_OWNDC,
            lpfnWndProc: Some(wnd_proc),
            hInstance: GetModuleHandleW(null()),
            hCursor: LoadCursorW(null_mut(), IDC_ARROW),
            lpszClassName: name,
            ..Default::default()
        };
        RegisterClassW(&class);
        let width = GetSystemMetrics(SM_CXSCREEN);
        let height = GetSystemMetrics(SM_CYSCREEN);
        let mut r = RECT {
            right: 1280.min(width * 9 / 10),
            bottom: 720.min(height * 8 / 10),
            ..Default::default()
        };
        AdjustWindowRect(&mut r, WS_OVERLAPPEDWINDOW, 0);
        let (w, h) = (r.right - r.left, r.bottom - r.top);
        let handle = CreateWindowExW(
            0,
            name,
            w!("VECTOR"),
            WS_OVERLAPPEDWINDOW | WS_CLIPSIBLINGS | WS_CLIPCHILDREN,
            (width - w) / 2,
            (height - h) / 2,
            w,
            h,
            null_mut(),
            null_mut(),
            class.hInstance,
            null(),
        );
        if handle.is_null() {
            return Err("Cannot create window");
        }
        let dc = GetDC(handle);
        let pfd = PIXELFORMATDESCRIPTOR {
            nSize: size_of::<PIXELFORMATDESCRIPTOR>() as u16,
            nVersion: 1,
            dwFlags: PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER,
            iPixelType: PFD_TYPE_RGBA,
            cColorBits: 24,
            cDepthBits: 24,
            ..Default::default()
        };
        let format = ChoosePixelFormat(dc, &pfd);
        if format == 0 || SetPixelFormat(dc, format, &pfd) == 0 {
            return Err("No OpenGL pixel format");
        }
        let context = wglCreateContext(dc);
        if context.is_null() || wglMakeCurrent(dc, context) == 0 {
            return Err("OpenGL initialization failed");
        }
        if let Some(proc) = wglGetProcAddress(c"wglSwapIntervalEXT".as_ptr().cast()) {
            if (4..usize::MAX).contains(&(proc as usize)) {
                let interval: unsafe extern "system" fn(i32) -> i32 = std::mem::transmute(proc);
                interval(0);
            }
        }
        Ok(Self {
            handle,
            dc,
            context,
            captured: false,
            bounds: r,
            fullscreen: false,
        })
    }
    pub unsafe fn register_mouse(&self) -> Result<(), &'static str> {
        let mouse = RAWINPUTDEVICE {
            usUsagePage: 1,
            usUsage: 2,
            dwFlags: 0,
            hwndTarget: self.handle,
        };
        if RegisterRawInputDevices(&mouse, 1, size_of::<RAWINPUTDEVICE>() as u32) == 0 {
            return Err("Raw Input unavailable");
        }
        Ok(())
    }
    pub unsafe fn size(&self) -> (i32, i32) {
        let mut r = RECT::default();
        GetClientRect(self.handle, &mut r);
        (r.right.max(1), r.bottom.max(1))
    }
    pub unsafe fn capture(&mut self, on: bool) {
        if on == self.captured {
            return;
        }
        self.captured = on;
        ShowCursor((!on) as i32);
        if on {
            let (w, h) = self.size();
            let mut p = POINT { x: w / 2, y: h / 2 };
            ClientToScreen(self.handle, &mut p);
            ClipCursor(&RECT {
                left: p.x,
                top: p.y,
                right: p.x + 1,
                bottom: p.y + 1,
            });
        } else {
            ClipCursor(null());
        }
    }
    pub unsafe fn toggle(&mut self) {
        self.capture(false);
        let r = if !self.fullscreen {
            GetWindowRect(self.handle, &mut self.bounds);
            let mut info = MONITORINFO {
                cbSize: size_of::<MONITORINFO>() as u32,
                ..Default::default()
            };
            GetMonitorInfoW(
                MonitorFromWindow(self.handle, MONITOR_DEFAULTTONEAREST),
                &mut info,
            );
            SetWindowLongW(self.handle, GWL_STYLE, (WS_POPUP | WS_VISIBLE) as i32);
            info.rcMonitor
        } else {
            SetWindowLongW(
                self.handle,
                GWL_STYLE,
                (WS_OVERLAPPEDWINDOW | WS_VISIBLE) as i32,
            );
            self.bounds
        };
        SetWindowPos(
            self.handle,
            null_mut(),
            r.left,
            r.top,
            r.right - r.left,
            r.bottom - r.top,
            SWP_NOZORDER | SWP_FRAMECHANGED,
        );
        self.fullscreen = !self.fullscreen;
    }
}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe {
            self.capture(false);
            wglMakeCurrent(null_mut(), null_mut());
            wglDeleteContext(self.context);
            ReleaseDC(self.handle, self.dc);
            DestroyWindow(self.handle);
        }
    }
}

pub unsafe fn raw(l: LPARAM) -> Option<(i32, i32)> {
    let mut data = RAWINPUT::default();
    let mut len = size_of::<RAWINPUT>() as u32;
    let got = GetRawInputData(
        l as HRAWINPUT,
        RID_INPUT,
        (&raw mut data).cast(),
        &mut len,
        size_of::<RAWINPUTHEADER>() as u32,
    );
    if got == u32::MAX || data.header.dwType != RIM_TYPEMOUSE {
        return None;
    }
    let m = data.data.mouse;
    (m.usFlags & MOUSE_MOVE_ABSOLUTE == 0).then_some((m.lLastX, m.lLastY))
}
