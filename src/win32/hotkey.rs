use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread::{self, JoinHandle};
use std::time::Duration;
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::Input::KeyboardAndMouse::{
    HOT_KEY_MODIFIERS, MOD_ALT, MOD_CONTROL, MOD_SHIFT, MOD_WIN, RegisterHotKey, UnregisterHotKey,
    VK_NEXT, VK_PRIOR,
};
use windows::Win32::UI::WindowsAndMessaging::{
    CS_HREDRAW, CS_VREDRAW, CW_USEDEFAULT, CreateWindowExW, DefWindowProcW, DestroyWindow,
    DispatchMessageW, HWND_MESSAGE, MSG, PM_REMOVE, PeekMessageW, RegisterClassW, TranslateMessage,
    WM_HOTKEY, WNDCLASSW, WS_OVERLAPPEDWINDOW,
};
use windows::core::w;

const HOTKEY_ID_TOGGLE: i32 = 1;
const HOTKEY_ID_INCREASE: i32 = 2;
const HOTKEY_ID_DECREASE: i32 = 3;

pub enum HotkeyEvent {
    Pressed,
    IncreaseTransparency,
    DecreaseTransparency,
    Shutdown,
}

#[allow(dead_code)]
pub enum HotkeyCommand {
    Register {
        id: i32,
        key: u32,
        shift: bool,
        ctrl: bool,
        alt: bool,
        win: bool,
    },
    Shutdown,
}

unsafe extern "system" fn wndproc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn create_message_window() -> Option<HWND> {
    unsafe {
        let hinstance: HINSTANCE = GetModuleHandleW(None).ok()?.into();
        let class_name = w!("STW_HotkeyMsgWindow");

        let wc = WNDCLASSW {
            style: CS_HREDRAW | CS_VREDRAW,
            lpfnWndProc: Some(wndproc),
            hInstance: hinstance,
            lpszClassName: class_name,
            ..Default::default()
        };

        RegisterClassW(&wc);

        let hwnd = CreateWindowExW(
            Default::default(),
            class_name,
            w!("STW Hotkey"),
            WS_OVERLAPPEDWINDOW,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            HWND_MESSAGE,
            None,
            hinstance,
            None,
        )
        .ok()?;

        Some(hwnd)
    }
}

fn register_hotkey(
    hwnd: HWND,
    id: i32,
    key: u32,
    shift: bool,
    ctrl: bool,
    alt: bool,
    win: bool,
) -> bool {
    let mut modifiers = HOT_KEY_MODIFIERS(0);
    if shift {
        modifiers |= MOD_SHIFT;
    }
    if ctrl {
        modifiers |= MOD_CONTROL;
    }
    if alt {
        modifiers |= MOD_ALT;
    }
    if win {
        modifiers |= MOD_WIN;
    }

    unsafe { RegisterHotKey(hwnd, id, modifiers, key).is_ok() }
}

fn unregister_hotkey(hwnd: HWND, id: i32) {
    unsafe {
        let _ = UnregisterHotKey(hwnd, id);
    }
}

pub struct HotkeyManager {
    cmd_tx: Sender<HotkeyCommand>,
    event_rx: Receiver<HotkeyEvent>,
    thread_handle: Option<JoinHandle<()>>,
}

impl HotkeyManager {
    pub fn new() -> Self {
        let (cmd_tx, cmd_rx) = channel::<HotkeyCommand>();
        let (event_tx, event_rx) = channel::<HotkeyEvent>();

        let thread_handle = thread::spawn(move || {
            Self::hotkey_thread(cmd_rx, event_tx);
        });

        Self {
            cmd_tx,
            event_rx,
            thread_handle: Some(thread_handle),
        }
    }

    fn hotkey_thread(cmd_rx: Receiver<HotkeyCommand>, event_tx: Sender<HotkeyEvent>) {
        let hwnd = match create_message_window() {
            Some(h) => h,
            None => return,
        };

        let mut registered_ids = Vec::new();
        if register_hotkey(
            hwnd,
            HOTKEY_ID_INCREASE,
            VK_PRIOR.0 as u32,
            true,
            true,
            false,
            false,
        ) {
            registered_ids.push(HOTKEY_ID_INCREASE);
        }
        if register_hotkey(
            hwnd,
            HOTKEY_ID_DECREASE,
            VK_NEXT.0 as u32,
            true,
            true,
            false,
            false,
        ) {
            registered_ids.push(HOTKEY_ID_DECREASE);
        }

        loop {
            while let Ok(cmd) = cmd_rx.try_recv() {
                match cmd {
                    HotkeyCommand::Register {
                        id,
                        key,
                        shift,
                        ctrl,
                        alt,
                        win,
                    } => {
                        if registered_ids.contains(&id) {
                            unregister_hotkey(hwnd, id);
                            registered_ids.retain(|&existing| existing != id);
                        }
                        if register_hotkey(hwnd, id, key, shift, ctrl, alt, win) {
                            registered_ids.push(id);
                        }
                    }
                    HotkeyCommand::Shutdown => {
                        for id in registered_ids.drain(..) {
                            unregister_hotkey(hwnd, id);
                        }
                        unsafe {
                            let _ = DestroyWindow(hwnd);
                        }
                        let _ = event_tx.send(HotkeyEvent::Shutdown);
                        return;
                    }
                }
            }

            unsafe {
                let mut msg = MSG::default();
                while PeekMessageW(&mut msg, hwnd, 0, 0, PM_REMOVE).as_bool() {
                    if msg.message == WM_HOTKEY {
                        if let Some(event) = Self::map_hotkey_id(msg.wParam.0 as i32) {
                            let _ = event_tx.send(event);
                        }
                    }
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }

            thread::sleep(Duration::from_millis(10));
        }
    }

    fn map_hotkey_id(id: i32) -> Option<HotkeyEvent> {
        match id {
            HOTKEY_ID_TOGGLE => Some(HotkeyEvent::Pressed),
            HOTKEY_ID_INCREASE => Some(HotkeyEvent::DecreaseTransparency),
            HOTKEY_ID_DECREASE => Some(HotkeyEvent::IncreaseTransparency),
            _ => None,
        }
    }

    pub fn register(&self, key: u32, shift: bool, ctrl: bool, alt: bool, win: bool) {
        let _ = self.cmd_tx.send(HotkeyCommand::Register {
            id: HOTKEY_ID_TOGGLE,
            key,
            shift,
            ctrl,
            alt,
            win,
        });
    }

    pub fn try_recv(&self) -> Option<HotkeyEvent> {
        self.event_rx.try_recv().ok()
    }

    pub fn shutdown(&mut self) {
        let _ = self.cmd_tx.send(HotkeyCommand::Shutdown);
        if let Some(handle) = self.thread_handle.take() {
            let _ = handle.join();
        }
    }
}

impl Drop for HotkeyManager {
    fn drop(&mut self) {
        self.shutdown();
    }
}

pub fn key_name_to_vk(name: &str) -> Option<u32> {
    match name.to_uppercase().as_str() {
        "A" => Some(0x41),
        "B" => Some(0x42),
        "C" => Some(0x43),
        "D" => Some(0x44),
        "E" => Some(0x45),
        "F" => Some(0x46),
        "G" => Some(0x47),
        "H" => Some(0x48),
        "I" => Some(0x49),
        "J" => Some(0x4A),
        "K" => Some(0x4B),
        "L" => Some(0x4C),
        "M" => Some(0x4D),
        "N" => Some(0x4E),
        "O" => Some(0x4F),
        "P" => Some(0x50),
        "Q" => Some(0x51),
        "R" => Some(0x52),
        "S" => Some(0x53),
        "T" => Some(0x54),
        "U" => Some(0x55),
        "V" => Some(0x56),
        "W" => Some(0x57),
        "X" => Some(0x58),
        "Y" => Some(0x59),
        "Z" => Some(0x5A),
        "0" | "D0" => Some(0x30),
        "1" | "D1" => Some(0x31),
        "2" | "D2" => Some(0x32),
        "3" | "D3" => Some(0x33),
        "4" | "D4" => Some(0x34),
        "5" | "D5" => Some(0x35),
        "6" | "D6" => Some(0x36),
        "7" | "D7" => Some(0x37),
        "8" | "D8" => Some(0x38),
        "9" | "D9" => Some(0x39),
        "F1" => Some(0x70),
        "F2" => Some(0x71),
        "F3" => Some(0x72),
        "F4" => Some(0x73),
        "F5" => Some(0x74),
        "F6" => Some(0x75),
        "F7" => Some(0x76),
        "F8" => Some(0x77),
        "F9" => Some(0x78),
        "F10" => Some(0x79),
        "F11" => Some(0x7A),
        "F12" => Some(0x7B),
        "PAGEUP" | "PRIOR" => Some(VK_PRIOR.0 as u32),
        "PAGEDOWN" | "NEXT" => Some(VK_NEXT.0 as u32),
        _ => None,
    }
}
