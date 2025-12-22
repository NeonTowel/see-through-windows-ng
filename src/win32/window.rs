use std::collections::HashMap;
use std::mem;
use std::sync::mpsc::{channel, Sender};
use std::sync::Mutex;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetAncestor, GetClassNameW, GetDesktopWindow, GetForegroundWindow,
    GetShellWindow, GetWindow, GetWindowLongW, GetWindowTextW, IsIconic, IsWindowVisible,
    SetWindowLongW, SetWindowPos, GA_ROOTOWNER, GW_OWNER, GWL_EXSTYLE, HWND_NOTOPMOST,
    HWND_TOPMOST, SWP_NOMOVE, SWP_NOSIZE,
};

const WS_EX_LAYERED: i32 = 0x80000;
const WS_EX_TRANSPARENT: i32 = 0x20;
const LWA_ALPHA: u32 = 2;
const OPAQUE: u8 = 255;
const WS_EX_TOOLWINDOW: i32 = 0x80;
const EXCLUDED_CLASS_NAMES: &[&str] = &[
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "Progman",
    "WorkerW",
    "ApplicationFrameWindow",
    "XamlExplorerHostIslandWindow",
];
const CORE_WINDOW_CLASS: &str = "Windows.UI.Core.CoreWindow";
const CORE_WINDOW_EXCLUDE_PATTERNS: &[&str] =
    &["start", "action center", "notification", "search"];

const EVENT_OBJECT_SHOW: u32 = 3;
const WINEVENT_OUTOFCONTEXT: u32 = 0;

#[repr(transparent)]
#[derive(Clone, Copy)]
pub struct HWINEVENTHOOK(*mut std::ffi::c_void);

unsafe impl Send for HWINEVENTHOOK {}
unsafe impl Sync for HWINEVENTHOOK {}

impl HWINEVENTHOOK {
    pub fn is_invalid(&self) -> bool {
        self.0.is_null()
    }
}

pub type WindowShowEventCallback = unsafe extern "system" fn(
    hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    id_event_thread: u32,
    dwms_event_time: u32,
);

pub struct WindowEventHook {
    handle: Option<HWINEVENTHOOK>,
    sender: Option<Sender<isize>>,
}

static HOOK_SENDER: Mutex<Option<Sender<isize>>> = Mutex::new(None);

impl WindowEventHook {
    pub fn new() -> (Self, std::sync::mpsc::Receiver<isize>) {
        let (sender, receiver) = channel();
        (
            WindowEventHook {
                handle: None,
                sender: Some(sender.clone()),
            },
            receiver,
        )
    }

    pub fn install(&mut self) -> Result<(), &'static str> {
        if self.handle.is_some() {
            return Err("Hook already installed");
        }

        if let Some(sender) = &self.sender {
            *HOOK_SENDER.lock().unwrap() = Some(sender.clone());
        }

        unsafe {
            let hook = SetWinEventHook(
                EVENT_OBJECT_SHOW,
                EVENT_OBJECT_SHOW,
                None,
                Some(window_show_event_callback),
                0,
                0,
                WINEVENT_OUTOFCONTEXT,
            );

            if hook.is_invalid() {
                *HOOK_SENDER.lock().unwrap() = None;
                return Err("Failed to install window event hook");
            }

            self.handle = Some(hook);
        }

        Ok(())
    }

    pub fn uninstall(&mut self) {
        if let Some(hook) = self.handle {
            unsafe {
                let _ = UnhookWinEvent(hook);
            }
            self.handle = None;
            *HOOK_SENDER.lock().unwrap() = None;
        }
    }

    pub fn is_installed(&self) -> bool {
        self.handle.is_some()
    }
}

impl Drop for WindowEventHook {
    fn drop(&mut self) {
        self.uninstall();
    }
}

unsafe extern "system" fn window_show_event_callback(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    _id_object: i32,
    _id_child: i32,
    _id_event_thread: u32,
    _dwms_event_time: u32,
) {
    if event == EVENT_OBJECT_SHOW {
        if let Ok(guard) = HOOK_SENDER.lock() {
            if let Some(sender) = guard.as_ref() {
                let _ = sender.send(hwnd.0 as isize);
            }
        }
    }
}

#[link(name = "user32")]
unsafe extern "system" {
    fn SetLayeredWindowAttributes(hwnd: HWND, crkey: u32, balpha: u8, dwflags: u32) -> i32;
    fn GetLayeredWindowAttributes(
        hwnd: HWND,
        pcrkey: *mut u32,
        pbalpha: *mut u8,
        pdwflags: *mut u32,
    ) -> i32;
    fn SetWinEventHook(
        event_min: u32,
        event_max: u32,
        h_mod_win_event_hook: Option<*mut std::ffi::c_void>,
        lpfn_win_event_hook: Option<WindowShowEventCallback>,
        id_process: u32,
        id_thread: u32,
        dw_flags: u32,
    ) -> HWINEVENTHOOK;
    fn UnhookWinEvent(h_win_event_hook: HWINEVENTHOOK) -> i32;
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

pub struct WindowFilter;

impl WindowFilter {
    pub fn is_valid_target(hwnd: HWND) -> bool {
        if !WindowApi::is_valid(hwnd) {
            return false;
        }

        if hwnd == WindowApi::get_desktop() || hwnd == WindowApi::get_shell() {
            return false;
        }

        unsafe {
            if !IsWindowVisible(hwnd).as_bool() || IsIconic(hwnd).as_bool() {
                return false;
            }
        }

        if let Some(class_name) = Self::get_class_name(hwnd) {
            if Self::is_excluded_class(&class_name) {
                return false;
            }

            if class_name == CORE_WINDOW_CLASS && Self::is_core_window_excluded(hwnd) {
                return false;
            }
        }

        if Self::has_owner(hwnd) && !Self::is_alt_tab_window(hwnd) {
            return false;
        }

        if Self::is_cloaked(hwnd) {
            return false;
        }

        let style = WindowApi::get_ex_style(hwnd);
        if (style & WS_EX_TOOLWINDOW) != 0 {
            return false;
        }

        true
    }

    pub fn enumerate_visible_windows() -> Vec<HWND> {
        let mut windows = Vec::new();
        unsafe {
            let ptr = &mut windows as *mut Vec<HWND>;
            let _ = EnumWindows(Some(enum_windows_callback), LPARAM(ptr as isize));
        }
        windows
    }

    fn get_class_name(hwnd: HWND) -> Option<String> {
        let mut buffer = [0u16; 256];
        unsafe {
            let length = GetClassNameW(hwnd, &mut buffer);
            if length > 0 {
                return Some(String::from_utf16_lossy(&buffer[..length as usize]));
            }
        }
        None
    }

    fn is_excluded_class(class_name: &str) -> bool {
        EXCLUDED_CLASS_NAMES
            .iter()
            .any(|excluded| excluded.eq_ignore_ascii_case(class_name))
    }

    fn get_window_text(hwnd: HWND) -> Option<String> {
        let mut buffer = [0u16; 512];
        unsafe {
            let length = GetWindowTextW(hwnd, &mut buffer);
            if length > 0 {
                return Some(String::from_utf16_lossy(&buffer[..length as usize]));
            }
        }
        None
    }

    fn is_core_window_excluded(hwnd: HWND) -> bool {
        Self::get_window_text(hwnd)
            .map(|title| {
                let normalized = title.to_lowercase();
                CORE_WINDOW_EXCLUDE_PATTERNS
                    .iter()
                    .any(|pattern| normalized.contains(pattern))
            })
            .unwrap_or(false)
    }

    fn is_cloaked(hwnd: HWND) -> bool {
        let mut cloaked: u32 = 0;
        let size = mem::size_of::<u32>() as u32;
        unsafe {
            DwmGetWindowAttribute(
                hwnd,
                DWMWA_CLOAKED,
                &mut cloaked as *mut _ as *mut _,
                size,
            )
            .is_ok()
                && cloaked != 0
        }
    }

    fn has_owner(hwnd: HWND) -> bool {
        unsafe {
            if let Ok(owner) = GetWindow(hwnd, GW_OWNER) {
                !owner.0.is_null()
            } else {
                false
            }
        }
    }

    fn is_alt_tab_window(hwnd: HWND) -> bool {
        unsafe { GetAncestor(hwnd, GA_ROOTOWNER) == hwnd }
    }
}

unsafe extern "system" fn enum_windows_callback(hwnd: HWND, lparam: LPARAM) -> BOOL {
    let windows_ptr = lparam.0 as *mut Vec<HWND>;
    if let Some(windows) = unsafe { windows_ptr.as_mut() } {
        if WindowFilter::is_valid_target(hwnd) {
            windows.push(hwnd);
        }
    }
    BOOL(1)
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

    pub fn increase_active_window_transparency(&mut self, step: u8) -> Result<(), String> {
        let hwnd = self.get_foreground_window()?;
        self.adjust_window_transparency(hwnd, -(step as i16))
    }

    pub fn decrease_active_window_transparency(&mut self, step: u8) -> Result<(), String> {
        let hwnd = self.get_foreground_window()?;
        self.adjust_window_transparency(hwnd, step as i16)
    }

    fn adjust_window_transparency(&mut self, hwnd: HWND, delta: i16) -> Result<(), String> {
        let current_alpha = if let Some(info) = self.tracker.get_mut(hwnd) {
            info.current_alpha
        } else {
            self.apply_transparency(hwnd)?;
            self.default_alpha
        };
        let new_alpha = ((current_alpha as i16) + delta).max(10).min(250) as u8;
        if WindowApi::set_layered_alpha(hwnd, new_alpha) {
            if let Some(info) = self.tracker.get_mut(hwnd) {
                info.current_alpha = new_alpha;
            }
            Ok(())
        } else {
            Err("Failed to adjust window transparency".to_string())
        }
    }

    fn get_foreground_window(&self) -> Result<HWND, String> {
        let hwnd = WindowApi::get_foreground();
        if WindowApi::is_valid(hwnd) {
            Ok(hwnd)
        } else {
            Err("No foreground window".to_string())
        }
    }

    pub fn apply_to_all_visible(&mut self, own_hwnd: Option<HWND>) -> usize {
        let windows = WindowFilter::enumerate_visible_windows();
        let mut applied_count = 0;
        for hwnd in windows {
            if Some(hwnd) == own_hwnd {
                continue;
            }
            if self.apply_transparency(hwnd).is_ok() {
                applied_count += 1;
            }
        }
        applied_count
    }

    pub fn apply_transparency(&mut self, hwnd: HWND) -> Result<(), &'static str> {
        if self.tracker.get_mut(hwnd).is_some() {
            return Err("Already transparent");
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
