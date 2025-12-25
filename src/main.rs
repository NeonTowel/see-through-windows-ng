#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

#[cfg(target_os = "windows")]
mod settings;
#[cfg(target_os = "windows")]
mod win32;

slint::slint! {
    import { CheckBox, Slider, VerticalBox, HorizontalBox, GroupBox, ComboBox } from "std-widgets.slint";

    export component AppWindow inherits Window {
        width: 420px;
        height: 520px;
        title: "See-Through Windows NG";

        callback transparency-changed(int);
        callback click-through-changed(bool);
        callback topmost-changed(bool);
        callback auto-apply-changed(bool);
        callback adjust-transparency-changed(bool);

        in-out property <int> transparency-value: 64;
        in-out property <bool> click-through-checked: false;
        in-out property <bool> topmost-checked: true;
        in-out property <bool> topmost-enabled: false;
        in-out property <bool> auto-apply-checked: false;
        in-out property <bool> adjust-transparency-checked: true;
        in-out property <string> hotkey-text: "Shift+Ctrl+Z";
        in-out property <int> tracked-windows: 0;
        in-out property <string> version-text: "";

        Rectangle {
            width: parent.width;
            height: parent.height;
            background: @linear-gradient(180deg, #1e2127, #282c34);

            VerticalLayout {
                padding: 20px;
                spacing: 16px;

                Text {
                    text: "See-Through Windows NG";
                    font-size: 22px;
                    font-weight: 600;
                    color: #61afef;
                    horizontal-alignment: center;
                }

                Rectangle {
                    background: #2c313a;
                    border-radius: 8px;
                    height: 80px;

                    VerticalLayout {
                        padding: 12px;
                        spacing: 8px;

                        Text {
                            text: "Hotkey";
                            font-size: 12px;
                            color: #5c6370;
                        }

                        HorizontalLayout {
                            spacing: 8px;
                            alignment: start;

                            Rectangle {
                                background: #21252b;
                                border-radius: 4px;
                                height: 32px;
                                width: 160px;

                                Text {
                                    text: hotkey-text;
                                    font-size: 14px;
                                    color: #98c379;
                                    vertical-alignment: center;
                                    horizontal-alignment: center;
                                }
                            }

                            Text {
                                text: "Toggle transparency";
                                font-size: 13px;
                                color: #abb2bf;
                                vertical-alignment: center;
                            }
                        }
                    }
                }

                Rectangle {
                    background: #2c313a;
                    border-radius: 8px;
                    height: 90px;

                    VerticalLayout {
                        padding: 12px;
                        spacing: 8px;

                        HorizontalLayout {
                            Text {
                                text: "Transparency Level";
                                font-size: 12px;
                                color: #5c6370;
                            }
                            Rectangle { horizontal-stretch: 1; }
                            Text {
                                text: transparency-value;
                                font-size: 12px;
                                color: #e5c07b;
                            }
                        }

                        Slider {
                            minimum: 10;
                            maximum: 250;
                            value: transparency-value;
                            changed(val) => {
                                transparency-value = round(val);
                                root.transparency-changed(transparency-value);
                            }
                        }

                        HorizontalLayout {
                            Text {
                                text: "Transparent";
                                font-size: 11px;
                                color: #5c6370;
                            }
                            Rectangle { horizontal-stretch: 1; }
                            Text {
                                text: "Opaque";
                                font-size: 11px;
                                color: #5c6370;
                            }
                        }
                    }
                }

                HorizontalLayout {
                    spacing: 12px;

                    Rectangle {
                        background: #2c313a;
                        border-radius: 8px;
                        horizontal-stretch: 1;
                        height: 50px;

                        HorizontalLayout {
                            padding: 12px;
                            spacing: 8px;

                            CheckBox {
                                text: "Click-through";
                                checked: click-through-checked;
                                toggled => {
                                    click-through-checked = self.checked;
                                    topmost-enabled = self.checked;
                                    root.click-through-changed(self.checked);
                                }
                            }
                        }
                    }

                    Rectangle {
                        background: #2c313a;
                        border-radius: 8px;
                        horizontal-stretch: 1;
                        height: 50px;

                        HorizontalLayout {
                            padding: 12px;
                            spacing: 8px;

                            CheckBox {
                                text: "Keep on top";
                                checked: topmost-checked;
                                enabled: topmost-enabled;
                                toggled => {
                                    topmost-checked = self.checked;
                                    root.topmost-changed(self.checked);
                                }
                            }
                        }
                    }
                }

                Rectangle {
                    background: #2c313a;
                    border-radius: 8px;
                    height: 50px;

                    HorizontalLayout {
                        padding: 12px;
                        spacing: 8px;

                        CheckBox {
                            text: "Apply transparency to all windows on startup";
                            checked: auto-apply-checked;
                            toggled => {
                                auto-apply-checked = self.checked;
                                root.auto-apply-changed(self.checked);
                            }
                        }
                    }
                }

                Rectangle {
                    background: #2c313a;
                    border-radius: 8px;
                    height: 72px;

                    HorizontalLayout {
                        padding: 12px;
                        spacing: 8px;

                        CheckBox {
                            text: "Enable transparency adjustment\n(Ctrl+Shift+PageUp/PageDown)";
                            checked: adjust-transparency-checked;
                            toggled => {
                                adjust-transparency-checked = self.checked;
                                root.adjust-transparency-changed(self.checked);
                            }
                        }
                    }
                }
                Rectangle { vertical-stretch: 1; }

                HorizontalLayout {
                    alignment: center;
                    spacing: 8px;

                    Text {
                        text: tracked-windows == 0 ? "No transparent windows" :
                              tracked-windows == 1 ? "1 transparent window" :
                              tracked-windows + " transparent windows";
                        font-size: 12px;
                        color: #5c6370;
                    }
                }
                Text {
                    text: version-text;
                    font-size: 10px;
                    color: #5c6370;
                    horizontal-alignment: center;
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
fn main() -> Result<(), Box<dyn std::error::Error>> {
    windows_app::run()
}

#[cfg(not(target_os = "windows"))]
fn main() {
    eprintln!("This build targets Windows only.");
}

#[cfg(target_os = "windows")]
mod windows_app {
    const APP_VERSION: &str = env!("SEE_THROUGH_WINDOWS_VERSION");
    use super::AppWindow;
    use crate::settings::Settings;
    use crate::win32::hotkey::{HotkeyEvent, HotkeyManager, key_name_to_vk};
    use crate::win32::window::{TransparencyController, WindowEventHook, WindowFilter};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use slint::winit_030::{EventResult, WinitWindowAccessor, winit};
    use slint::{CloseRequestResponse, ComponentHandle, SharedString};
    use std::cell::RefCell;
    use std::collections::HashSet;
    use std::error::Error;
    use std::rc::Rc;
    use std::sync::mpsc::Receiver;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    use std::time::Duration;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
    use tray_icon::{Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};
    use windows::Win32::Foundation::{ERROR_ALREADY_EXISTS, GetLastError, HWND};
    use windows::Win32::System::Threading::CreateMutexW;
    use windows::Win32::UI::WindowsAndMessaging::GetWindowThreadProcessId;
    use windows::core::w;
    use winit::event::WindowEvent;

    const OPTIONS_MENU_ID: &str = "options";
    const EXIT_MENU_ID: &str = "exit";

    pub fn run() -> Result<(), Box<dyn Error>> {
        if !check_single_instance() {
            return Err("See Through Windows is already running!".into());
        }

        let settings = Rc::new(RefCell::new(Settings::load()));
        let transparency = Rc::new(RefCell::new(TransparencyController::new(
            settings.borrow().transparency,
            settings.borrow().click_through,
            settings.borrow().topmost,
        )));
        let hotkey_manager = Rc::new(RefCell::new(HotkeyManager::new()));

        let s = settings.borrow();
        if let Some(vk) = key_name_to_vk(&s.hotkey_key) {
            hotkey_manager.borrow().register(
                vk,
                s.hotkey_shift,
                s.hotkey_ctrl,
                s.hotkey_alt,
                s.hotkey_win,
            );
        }
        drop(s);

        let ui = AppWindow::new()?;
        sync_ui_from_settings(&ui, &settings.borrow());
        ui.set_version_text(SharedString::from(format!("Version {}", version())));

        let vis_controller = Arc::new(VisibilityController::new(ui.as_weak()));
        setup_close_handler(&ui, vis_controller.clone());
        setup_winit_filter(&ui, vis_controller.clone());

        let (window_hook, window_show_receiver) = WindowEventHook::new();
        let window_hook = Rc::new(RefCell::new(window_hook));
        let window_show_receiver = Rc::new(RefCell::new(window_show_receiver));

        setup_ui_callbacks(
            &ui,
            settings.clone(),
            transparency.clone(),
            window_hook.clone(),
            window_show_receiver.clone(),
        );

        let own_hwnd = get_own_hwnd(&ui);
        let auto_apply_startup = { settings.borrow().auto_apply_on_startup };
        if auto_apply_startup {
            {
                transparency.borrow_mut().apply_to_all_visible(own_hwnd);
            }
            ui.set_tracked_windows(transparency.borrow().tracked_count() as i32);
            let _ = window_hook.borrow_mut().install();
        }

        let menu = build_tray_menu();
        let icon = build_icon()?;
        let tooltip = format!("See-Through Windows NG v{}", version());
        let _tray: TrayIcon = TrayIconBuilder::new()
            .with_tooltip(&tooltip)
            .with_icon(icon)
            .with_menu(Box::new(menu))
            .build()?;

        let exiting = Arc::new(AtomicBool::new(false));

        TrayIconEvent::set_event_handler(Some({
            let controller = vis_controller.clone();
            move |event| handle_tray_event(event, &controller)
        }));

        MenuEvent::set_event_handler(Some({
            let controller = vis_controller.clone();
            let exiting = exiting.clone();
            move |event| handle_menu_event(event, &controller, &exiting)
        }));

        let own_hwnd = get_own_hwnd(&ui);
        let auto_applied_windows: Rc<RefCell<HashSet<(u32, isize)>>> = Rc::new(RefCell::new(HashSet::new()));
        let timer = slint::Timer::default();
        let scan_timer = slint::Timer::default();
        {
            let hotkey_manager = hotkey_manager.clone();
            let transparency = transparency.clone();
            let ui_weak = ui.as_weak();
            let window_show_receiver = window_show_receiver.clone();
            let settings = settings.clone();
            let auto_applied_windows = auto_applied_windows.clone();
            timer.start(
                slint::TimerMode::Repeated,
                Duration::from_millis(16),
                move || {
                    let hk = hotkey_manager.borrow();
                    while let Some(event) = hk.try_recv() {
                        match event {
                            HotkeyEvent::Pressed => {
                                let mut t = transparency.borrow_mut();
                                let _ = t.toggle_foreground();
                                if let Some(ui) = ui_weak.upgrade() {
                                    ui.set_tracked_windows(t.tracked_count() as i32);
                                }
                            }
                            HotkeyEvent::IncreaseTransparency => {
                                if settings.borrow().adjust_transparency_enabled {
                                    let mut t = transparency.borrow_mut();
                                    let _ = t.increase_active_window_transparency(10);
                                }
                            }
                            HotkeyEvent::DecreaseTransparency => {
                                if settings.borrow().adjust_transparency_enabled {
                                    let mut t = transparency.borrow_mut();
                                    let _ = t.decrease_active_window_transparency(10);
                                }
                            }
                            HotkeyEvent::Shutdown => {}
                        }
                    }

                    if settings.borrow().auto_apply_on_startup {
                        let receiver = window_show_receiver.borrow_mut();
                        while let Ok(hwnd_isize) = receiver.try_recv() {
                            let hwnd = HWND(hwnd_isize as *mut _);
                            if Some(hwnd) != own_hwnd && WindowFilter::is_valid_target(hwnd) {
                                let mut pid = 0u32;
                                unsafe {
                                    let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
                                }
                                let mut auto_applied = auto_applied_windows.borrow_mut();
                                if !auto_applied.contains(&(pid, hwnd_isize)) {
                                    auto_applied.insert((pid, hwnd_isize));
                                    drop(auto_applied);
                                    let mut t = transparency.borrow_mut();
                                    let _ = t.apply_transparency(hwnd);
                                    if let Some(ui) = ui_weak.upgrade() {
                                        ui.set_tracked_windows(t.tracked_count() as i32);
                                    }
                                }
                            }
                        }
                    }
                },
            );
        }

        {
            let transparency = transparency.clone();
            let ui_weak = ui.as_weak();
            let settings = settings.clone();
            let auto_applied_windows = auto_applied_windows.clone();
            scan_timer.start(
                slint::TimerMode::Repeated,
                Duration::from_millis(250),
                move || {
                    if settings.borrow().auto_apply_on_startup {
                        let visible_windows = WindowFilter::enumerate_visible_windows();
                        for hwnd in visible_windows {
                            if Some(hwnd) != own_hwnd {
                                let hwnd_isize = hwnd.0 as isize;
                                let mut pid = 0u32;
                                unsafe {
                                    let _ = GetWindowThreadProcessId(hwnd, Some(&mut pid));
                                }
                                let mut auto_applied = auto_applied_windows.borrow_mut();
                                if !auto_applied.contains(&(pid, hwnd_isize)) {
                                    auto_applied.insert((pid, hwnd_isize));
                                    drop(auto_applied);
                                    let mut t = transparency.borrow_mut();
                                    let _ = t.apply_transparency(hwnd);
                                    if let Some(ui) = ui_weak.upgrade() {
                                        ui.set_tracked_windows(t.tracked_count() as i32);
                                    }
                                }
                            }
                        }
                    }
                },
            );
        }

        ui.window().hide()?;
        vis_controller.set_visible_flag(false);

        slint::run_event_loop_until_quit()?;

        transparency.borrow_mut().restore_all();
        settings.borrow().save();

        Ok(())
    }

    fn check_single_instance() -> bool {
        unsafe {
            let _ = CreateMutexW(None, true, w!("MOBZystems.SeeThroughWindows"));
            GetLastError() != ERROR_ALREADY_EXISTS
        }
    }

    fn sync_ui_from_settings(ui: &AppWindow, settings: &Settings) {
        ui.set_transparency_value(settings.transparency as i32);
        ui.set_click_through_checked(settings.click_through);
        ui.set_topmost_checked(settings.topmost);
        ui.set_topmost_enabled(settings.click_through);
        ui.set_auto_apply_checked(settings.auto_apply_on_startup);

        let hotkey_text = format!(
            "{}{}{}{}{}",
            if settings.hotkey_shift { "Shift+" } else { "" },
            if settings.hotkey_ctrl { "Ctrl+" } else { "" },
            if settings.hotkey_alt { "Alt+" } else { "" },
            if settings.hotkey_win { "Win+" } else { "" },
            settings.hotkey_key
        );
        ui.set_hotkey_text(SharedString::from(hotkey_text));
    }

    fn setup_ui_callbacks(
        ui: &AppWindow,
        settings: Rc<RefCell<Settings>>,
        transparency: Rc<RefCell<TransparencyController>>,
        window_hook: Rc<RefCell<WindowEventHook>>,
        _window_show_receiver: Rc<RefCell<Receiver<isize>>>,
    ) {
        let s = settings.clone();
        let t = transparency.clone();
        ui.on_transparency_changed(move |val| {
            s.borrow_mut().transparency = val as u8;
            t.borrow_mut().default_alpha = val as u8;
        });

        let s = settings.clone();
        let t = transparency.clone();
        ui.on_click_through_changed(move |checked| {
            s.borrow_mut().click_through = checked;
            t.borrow_mut().click_through = checked;
        });

        let s = settings.clone();
        let t = transparency.clone();
        ui.on_topmost_changed(move |checked| {
            s.borrow_mut().topmost = checked;
            t.borrow_mut().topmost = checked;
        });

        let s = settings.clone();
        let hook = window_hook.clone();
        ui.on_auto_apply_changed(move |checked| {
            s.borrow_mut().auto_apply_on_startup = checked;
            let mut h = hook.borrow_mut();
            if checked && !h.is_installed() {
                let _ = h.install();
            } else if !checked && h.is_installed() {
                h.uninstall();
            }
        });

        let s = settings.clone();
        ui.on_adjust_transparency_changed(move |checked| {
            s.borrow_mut().adjust_transparency_enabled = checked;
        });
    }

    fn build_tray_menu() -> Menu {
        let menu = Menu::new();
        let options_item = MenuItem::with_id(OPTIONS_MENU_ID, "Options...", true, None);
        let exit_item = MenuItem::with_id(EXIT_MENU_ID, "Exit", true, None);

        let _ = menu.append(&options_item);
        let _ = menu.append(&PredefinedMenuItem::separator());
        let _ = menu.append(&exit_item);

        menu
    }

    struct VisibilityController {
        window: slint::Weak<AppWindow>,
        visible: AtomicBool,
    }

    impl VisibilityController {
        fn new(window: slint::Weak<AppWindow>) -> Self {
            Self {
                window,
                visible: AtomicBool::new(false),
            }
        }

        fn hide_now(&self) {
            if self.visible.swap(false, Ordering::SeqCst)
                && let Some(app) = self.window.upgrade()
            {
                let _ = app.window().hide();
            }
        }

        fn show_now(&self) {
            if !self.visible.swap(true, Ordering::SeqCst) {
                if let Some(app) = self.window.upgrade() {
                    let window = app.window();
                    let _ = window.show();
                    window.set_minimized(false);
                }
            } else if let Some(app) = self.window.upgrade() {
                let window = app.window();
                let _ = window.show();
                window.set_minimized(false);
            }
        }

        fn request_show(controller: &Arc<Self>) {
            let weak = Arc::downgrade(controller);
            let _ = slint::invoke_from_event_loop(move || {
                if let Some(ctrl) = weak.upgrade() {
                    ctrl.show_now();
                }
            });
        }

        fn set_visible_flag(&self, value: bool) {
            self.visible.store(value, Ordering::SeqCst);
        }
    }

    fn setup_close_handler(ui: &AppWindow, controller: Arc<VisibilityController>) {
        let window = ui.window();
        window.on_close_requested(move || {
            controller.hide_now();
            CloseRequestResponse::HideWindow
        });
    }

    fn setup_winit_filter(ui: &AppWindow, controller: Arc<VisibilityController>) {
        let window = ui.window();
        window.on_winit_window_event(move |_, event| match event {
            WindowEvent::CloseRequested => {
                controller.hide_now();
                EventResult::PreventDefault
            }
            WindowEvent::Resized(size) if size.width == 0 || size.height == 0 => {
                controller.hide_now();
                EventResult::PreventDefault
            }
            WindowEvent::Occluded(true) => {
                controller.hide_now();
                EventResult::PreventDefault
            }
            _ => EventResult::Propagate,
        });
    }

    fn handle_tray_event(event: TrayIconEvent, controller: &Arc<VisibilityController>) {
        match event {
            TrayIconEvent::Click {
                button: MouseButton::Left,
                ..
            } => VisibilityController::request_show(controller),
            TrayIconEvent::DoubleClick { .. } => VisibilityController::request_show(controller),
            _ => {}
        }
    }

    fn handle_menu_event(
        event: MenuEvent,
        controller: &Arc<VisibilityController>,
        exiting: &Arc<AtomicBool>,
    ) {
        match event.id().0.as_str() {
            OPTIONS_MENU_ID => VisibilityController::request_show(controller),
            EXIT_MENU_ID => {
                exiting.store(true, Ordering::SeqCst);
                let _ = slint::quit_event_loop();
            }
            _ => {}
        }
    }

    fn build_icon() -> Result<Icon, tray_icon::BadIcon> {
        const SIZE: u32 = 32;
        let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let cx = (x as f32 - 16.0).abs();
                let cy = (y as f32 - 16.0).abs();
                let dist = (cx * cx + cy * cy).sqrt();
                if dist < 14.0 && dist > 8.0 {
                    rgba.extend_from_slice(&[97, 175, 239, 255]);
                } else if dist <= 8.0 {
                    rgba.extend_from_slice(&[152, 195, 121, 200]);
                } else {
                    rgba.extend_from_slice(&[0, 0, 0, 0]);
                }
            }
        }
        Icon::from_rgba(rgba, SIZE, SIZE)
    }

    fn get_own_hwnd(ui: &AppWindow) -> Option<HWND> {
        ui.window()
            .with_winit_window(|w| {
                if let Ok(handle) = w.window_handle()
                    && let RawWindowHandle::Win32(h) = handle.as_raw()
                {
                    return Some(HWND(h.hwnd.get() as *mut _));
                }
                None
            })
            .flatten()
    }

    fn version() -> &'static str {
        APP_VERSION
    }
}
