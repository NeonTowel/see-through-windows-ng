use std::collections::HashMap;
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::WindowsAndMessaging::{
    GetDesktopWindow, GetForegroundWindow, GetShellWindow, GetWindowLongW, SetWindowLongW,
    SetWindowPos, GWL_EXSTYLE, HWND_NOTOPMOST, HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE,
};

const WS_EX_LAYERED: i32 = 0x80000;
const WS_EX_TRANSPARENT: i32 = 0x20;
const LWA_ALPHA: u32 = 2;
const OPAQUE: u8 = 255;

#[link(name = "user32")]
unsafe extern "system" {
    fn SetLayeredWindowAttributes(hwnd: HWND, crkey: u32, balpha: u8, dwflags: u32) -> i32;
    fn GetLayeredWindowAttributes(
        hwnd: HWND,
        pcrkey: *mut u32,
        pbalpha: *mut u8,
        pdwflags: *mut u32,
    ) -> i32;
}

pub struct WindowInfo {
    pub original_style: i32,
    pub original_alpha: u8,
    pub current_alpha: u8,
}

pub struct WindowTracker {
    windows: HashMap<isize, WindowInfo>,
}

impl WindowTracker {
    pub fn new() -> Self {
        Self {
            windows: HashMap::new(),
        }
    }

    pub fn track(&mut self, hwnd: HWND, style: i32, alpha: u8) {
        let key = hwnd.0 as isize;
        self.windows.entry(key).or_insert(WindowInfo {
            original_style: style,
            original_alpha: alpha,
            current_alpha: alpha,
        });
    }

    pub fn get_mut(&mut self, hwnd: HWND) -> Option<&mut WindowInfo> {
        self.windows.get_mut(&(hwnd.0 as isize))
    }

    pub fn remove(&mut self, hwnd: HWND) -> Option<WindowInfo> {
        self.windows.remove(&(hwnd.0 as isize))
    }

    pub fn restore_all(&mut self) {
        for (hwnd_key, info) in self.windows.drain() {
            let hwnd = HWND(hwnd_key as *mut std::ffi::c_void);
            WindowApi::set_layered_alpha(hwnd, info.original_alpha);
            if (info.original_style & WS_EX_LAYERED) == 0 {
                let current = WindowApi::get_ex_style(hwnd);
                WindowApi::set_ex_style(hwnd, current & !WS_EX_LAYERED & !WS_EX_TRANSPARENT);
            }
        }
    }

    pub fn count(&self) -> usize {
        self.windows.len()
    }
}

pub struct WindowApi;

impl WindowApi {
    pub fn get_foreground() -> HWND {
        unsafe { GetForegroundWindow() }
    }

    pub fn get_desktop() -> HWND {
        unsafe { GetDesktopWindow() }
    }

    pub fn get_shell() -> HWND {
        unsafe { GetShellWindow() }
    }

    pub fn get_ex_style(hwnd: HWND) -> i32 {
        unsafe { GetWindowLongW(hwnd, GWL_EXSTYLE) }
    }

    pub fn set_ex_style(hwnd: HWND, style: i32) {
        unsafe {
            SetWindowLongW(hwnd, GWL_EXSTYLE, style);
        }
    }

    pub fn set_layered_alpha(hwnd: HWND, alpha: u8) -> bool {
        unsafe { SetLayeredWindowAttributes(hwnd, 0, alpha, LWA_ALPHA) != 0 }
    }

    pub fn get_layered_alpha(hwnd: HWND) -> Option<u8> {
        let mut alpha: u8 = 0;
        let mut flags: u32 = 0;
        let mut color: u32 = 0;
        unsafe {
            if GetLayeredWindowAttributes(hwnd, &mut color, &mut alpha, &mut flags) != 0 {
                Some(alpha)
            } else {
                None
            }
        }
    }

    pub fn set_topmost(hwnd: HWND, topmost: bool) {
        let insert_after = if topmost { HWND_TOPMOST } else { HWND_NOTOPMOST };
        unsafe {
            let _ = SetWindowPos(hwnd, insert_after, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE);
        }
    }

    pub fn is_valid(hwnd: HWND) -> bool {
        !hwnd.0.is_null()
    }
}

pub struct TransparencyController {
    tracker: WindowTracker,
    pub default_alpha: u8,
    pub click_through: bool,
    pub topmost: bool,
}

impl TransparencyController {
    pub fn new(default_alpha: u8, click_through: bool, topmost: bool) -> Self {
        Self {
            tracker: WindowTracker::new(),
            default_alpha,
            click_through,
            topmost,
        }
    }

    pub fn toggle_foreground(&mut self) -> Result<(), &'static str> {
        let hwnd = WindowApi::get_foreground();

        if !WindowApi::is_valid(hwnd) {
            return Err("No foreground window");
        }

        if hwnd == WindowApi::get_shell() || hwnd == WindowApi::get_desktop() {
            return Err("Cannot make desktop transparent");
        }

        if let Some(info) = self.tracker.get_mut(hwnd)
            && info.current_alpha < OPAQUE
        {
            WindowApi::set_layered_alpha(hwnd, OPAQUE);
            info.current_alpha = OPAQUE;
            let orig_style = info.original_style;
            if (orig_style & WS_EX_LAYERED) == 0 {
                let current = WindowApi::get_ex_style(hwnd);
                WindowApi::set_ex_style(hwnd, current & !WS_EX_LAYERED & !WS_EX_TRANSPARENT);
            }
            if self.topmost {
                WindowApi::set_topmost(hwnd, false);
            }
            self.tracker.remove(hwnd);
            return Ok(());
        }

        let original_style = WindowApi::get_ex_style(hwnd);
        let original_alpha = WindowApi::get_layered_alpha(hwnd).unwrap_or(OPAQUE);

        let mut new_style = original_style | WS_EX_LAYERED;
        if self.click_through {
            new_style |= WS_EX_TRANSPARENT;
        }

        if original_style != new_style {
            WindowApi::set_ex_style(hwnd, new_style);
        }

        if !WindowApi::set_layered_alpha(hwnd, self.default_alpha) {
            return Err("Failed to set transparency");
        }

        self.tracker.track(hwnd, original_style, original_alpha);
        if let Some(info) = self.tracker.get_mut(hwnd) {
            info.current_alpha = self.default_alpha;
        }

        if self.click_through && self.topmost {
            WindowApi::set_topmost(hwnd, true);
        }

        Ok(())
    }

    pub fn restore_all(&mut self) {
        self.tracker.restore_all();
    }

    pub fn tracked_count(&self) -> usize {
        self.tracker.count()
    }
}
