#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]

slint::slint! {
    export component AppWindow inherits Window {
        width: 360px;
        height: 260px;
        title: "See-Through Windows NG";

        Rectangle {
            width: parent.width;
            height: parent.height;
            background: @linear-gradient(0deg, #1d1f21, #2c313a);

            VerticalLayout {
                spacing: 12px;
                alignment: center;

                Text {
                    text: "See-Through Windows NG";
                    font-size: 20px;
                    color: #f5f7ff;
                    horizontal-alignment: center;
                }

                Text {
                    text: "Use the tray icon to hide or restore the app.";
                    wrap: word-wrap;
                    width: parent.width * 0.8;
                    color: #cdd3e0;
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
    use super::AppWindow;
    use slint::winit_030::{EventResult, WinitWindowAccessor, winit};
    use winit::event::WindowEvent;
    use slint::{CloseRequestResponse, ComponentHandle};
    use std::error::Error;
    use std::sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    };
    use tray_icon::{Icon, MouseButton, TrayIcon, TrayIconBuilder, TrayIconEvent};

    pub fn run() -> Result<(), Box<dyn Error>> {
        let ui = AppWindow::new()?;
        let controller = Arc::new(VisibilityController::new(ui.as_weak()));
        setup_close_handler(&ui, controller.clone());
        setup_winit_filter(&ui, controller.clone());
        TrayIconEvent::set_event_handler(Some({
            let controller = controller.clone();
            move |event| handle_tray_event(event, &controller)
        }));
        let icon = build_icon()?;
        let _tray: TrayIcon = TrayIconBuilder::new()
            .with_tooltip("See-Through Windows NG")
            .with_icon(icon)
            .build()?;
        ui.window().show()?;
        controller.set_visible_flag(true);
        slint::run_event_loop_until_quit()?;
        Ok(())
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
            TrayIconEvent::Click { button: MouseButton::Left, .. } => {
                VisibilityController::request_show(controller)
            }
            TrayIconEvent::DoubleClick { .. } => VisibilityController::request_show(controller),
            _ => {}
        }
    }

    fn build_icon() -> Result<Icon, tray_icon::BadIcon> {
        const SIZE: u32 = 32;
        let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let r = (x * 8).min(255) as u8;
                let g = (y * 8).min(255) as u8;
                rgba.extend_from_slice(&[r, g, 200, 255]);
            }
        }
        Icon::from_rgba(rgba, SIZE, SIZE)
    }
}
