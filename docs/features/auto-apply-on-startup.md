# Auto-Apply Transparency on Startup

## Overview

When enabled, this feature automatically applies transparency to all visible, non-minimized windows upon application startup. This allows users to immediately have their preferred transparency level applied to their entire desktop without manually triggering the hotkey for each window.

## User Story

> As a user, when the app starts, I want all apps that I have currently running to automatically be transparent if I have enabled the feature in settings.

## Feature Specification

| Property | Value |
|----------|-------|
| Setting Name | `auto_apply_on_startup` |
| Default Value | `false` (off) |
| Registry Key | `AutoApplyOnStartup` |
| UI Control | Checkbox in settings window |

---

## Technical Implementation Plan

### 1. Settings Module Changes

**File:** `src/settings.rs`

Add a new boolean field to the `Settings` struct:

```rust
pub struct Settings {
    // existing fields...
    pub auto_apply_on_startup: bool,
}
```

**Changes required:**

1. Add `auto_apply_on_startup: bool` field to `Settings` struct
2. Update `Default` impl to set `auto_apply_on_startup: false`
3. Update `load()` to read `AutoApplyOnStartup` from registry using `read_bool()`
4. Update `save()` to write `AutoApplyOnStartup` to registry

### 2. Window Enumeration API

**File:** `src/win32/window.rs`

Add functions to enumerate all visible windows and apply transparency in batch.

**New Win32 API bindings required:**

```rust
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows,
    IsWindowVisible,
    IsIconic,
    GetWindowTextW,
    GetClassNameW,
    GetWindow,
    GetAncestor,
    GW_OWNER,
    GA_ROOTOWNER,
};
```

**New struct for window filtering:**

```rust
pub struct WindowFilter;

impl WindowFilter {
    pub fn is_valid_target(hwnd: HWND) -> bool;
    pub fn enumerate_visible_windows() -> Vec<HWND>;
}
```

**Callback for EnumWindows:**

```rust
unsafe extern "system" fn enum_windows_callback(
    hwnd: HWND,
    lparam: LPARAM,
) -> BOOL;
```

### 3. Safe Window Exclusions

Windows that must be excluded from auto-apply:

| Exclusion | Detection Method |
|-----------|------------------|
| Desktop window | `GetDesktopWindow()` comparison |
| Shell window | `GetShellWindow()` comparison |
| Minimized windows | `IsIconic()` returns true |
| Invisible windows | `IsWindowVisible()` returns false |
| Tool windows | `WS_EX_TOOLWINDOW` style check |
| This application's window | HWND comparison with own window |
| Taskbar | Class name `"Shell_TrayWnd"` |
| Start menu | Class name `"Windows.UI.Core.CoreWindow"` with specific title patterns |
| System tray flyouts | Class name `"NotifyIconOverflowWindow"` |
| Action Center | Class name `"Windows.UI.Core.CoreWindow"` |
| UWP overlay windows | `ApplicationFrameWindow` with cloaked attribute |
| Program Manager | Class name `"Progman"` |
| WorkerW (desktop layers) | Class name `"WorkerW"` |

**Implementation:**

```rust
const EXCLUDED_CLASS_NAMES: &[&str] = &[
    "Shell_TrayWnd",
    "Shell_SecondaryTrayWnd",
    "NotifyIconOverflowWindow",
    "Progman",
    "WorkerW",
    "Windows.UI.Core.CoreWindow",
    "ApplicationFrameWindow",
    "XamlExplorerHostIslandWindow",
];

impl WindowFilter {
    fn get_class_name(hwnd: HWND) -> Option<String>;
    fn is_excluded_class(class_name: &str) -> bool;
    fn is_cloaked(hwnd: HWND) -> bool;
    fn has_owner(hwnd: HWND) -> bool;
    fn is_alt_tab_window(hwnd: HWND) -> bool;
}
```

**Cloaked window detection (for UWP apps):**

Requires `DwmGetWindowAttribute` with `DWMWA_CLOAKED`:

```rust
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
```

Add to `Cargo.toml` features:

```toml
windows = { version = "0.58", features = [
    # existing features...
    "Win32_Graphics_Dwm",
]}
```

### 4. TransparencyController Extension

**File:** `src/win32/window.rs`

Add a new method to `TransparencyController`:

```rust
impl TransparencyController {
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

    fn apply_transparency(&mut self, hwnd: HWND) -> Result<(), &'static str> {
        // Similar to toggle_foreground but without toggle logic
        // Always applies transparency, never restores
    }
}
```

### 5. UI Changes

**File:** `src/main.rs` (Slint component)

Add checkbox to the settings window:

```slint
// Add to AppWindow component:
in-out property <bool> auto-apply-checked: false;
callback auto-apply-changed(bool);

// Add UI element in VerticalLayout after existing checkboxes:
Rectangle {
    background: #2c313a;
    border-radius: 8px;
    height: 50px;

    HorizontalLayout {
        padding: 12px;
        spacing: 8px;

        CheckBox {
            text: "Apply to all windows on startup";
            checked: auto-apply-checked;
            toggled => {
                auto-apply-checked = self.checked;
                root.auto-apply-changed(self.checked);
            }
        }
    }
}
```

**Window height adjustment:**

Increase window height to accommodate the new control:

```slint
height: 390px;  // was 340px
```

### 6. Main Application Logic

**File:** `src/main.rs` (windows_app module)

**Update `sync_ui_from_settings`:**

```rust
fn sync_ui_from_settings(ui: &AppWindow, settings: &Settings) {
    // existing code...
    ui.set_auto_apply_checked(settings.auto_apply_on_startup);
}
```

**Add callback handler in `setup_ui_callbacks`:**

```rust
let s = settings.clone();
ui.on_auto_apply_changed(move |checked| {
    s.borrow_mut().auto_apply_on_startup = checked;
});
```

**Add startup auto-apply in `run()` function:**

After UI is created and before event loop starts:

```rust
if settings.borrow().auto_apply_on_startup {
    let own_hwnd = get_own_hwnd(&ui);
    let count = transparency.borrow_mut().apply_to_all_visible(own_hwnd);
    ui.set_tracked_windows(count as i32);
}
```

**Helper to get own HWND:**

```rust
fn get_own_hwnd(ui: &AppWindow) -> Option<HWND> {
    ui.window().with_winit_window(|w| {
        use raw_window_handle::{HasWindowHandle, RawWindowHandle};
        if let Ok(handle) = w.window_handle() {
            if let RawWindowHandle::Win32(h) = handle.as_raw() {
                return Some(HWND(h.hwnd.get() as *mut _));
            }
        }
        None
    }).flatten()
}
```

Add dependency to `Cargo.toml`:

```toml
raw-window-handle = "0.6"
```

---

## Implementation Order

1. **Add setting to `Settings` struct** - storage layer
2. **Add Win32 window enumeration** - core functionality
3. **Implement window filtering/exclusions** - safety layer
4. **Add `apply_to_all_visible` to TransparencyController** - integration
5. **Update Slint UI** - user interface
6. **Wire up callbacks and startup logic** - final integration
7. **Test with various window configurations** - validation

---

## Testing Considerations

### Manual Test Cases

1. **Basic functionality**: Enable setting, restart app, verify all windows become transparent
2. **Exclusions work**: Taskbar, Start menu, Action Center remain opaque
3. **Minimized windows**: Minimized apps are not affected
4. **UWP apps**: Cloaked UWP windows are not affected
5. **Own window**: Settings window is not made transparent
6. **Setting persistence**: Toggle saves to registry correctly
7. **Default off**: Fresh install has feature disabled
8. **Count accuracy**: Tracked windows count reflects actual transparent windows

### Edge Cases

- No windows open at startup
- Only excluded windows present
- Mixed UWP and Win32 windows
- Multi-monitor setups
- High DPI configurations

---

## Security Considerations

- Window enumeration uses standard Win32 APIs
- No elevation required
- No modification to system windows (only user application windows)
- Exclusion list prevents interfering with shell components
- All changes are reversible via `restore_all()`

---

## Rollback Plan

If issues arise:

1. Setting defaults to `false`, so new users are unaffected
2. Users can disable via checkbox
3. Registry value can be manually deleted
4. `restore_all()` on app exit ensures no permanent changes
