# Transparency Adjustment Hotkeys

## Overview

This feature adds convenient keyboard shortcuts to incrementally change the transparency of the currently active window without toggling it on/off. Users can fine-tune transparency levels using **Ctrl+Shift+PageUp** to make a window less transparent (increase opacity) and **Ctrl+Shift+PageDown** to make it more transparent (decrease opacity). This feature works seamlessly with the auto-apply feature, allowing users to apply transparency to all windows at startup and then adjust individual windows as needed.

## User Story

> As a user, I want to adjust the transparency of individual windows using keyboard shortcuts so that I can fine-tune each window's transparency level without having to use the UI slider or toggle it on/off repeatedly.

## Feature Specification

| Property | Value |
|----------|-------|
| Setting Name | `adjust_transparency_enabled` |
| Default Value | `true` (on) |
| Registry Key | `AdjustTransparencyEnabled` |
| UI Control | Checkbox in settings window |
| Increase Hotkey | Ctrl+Shift+PageUp (fixed, not configurable; increases opacity/reduces transparency) |
| Decrease Hotkey | Ctrl+Shift+PageDown (fixed, not configurable; decreases opacity/increases transparency) |
| Adjustment Increment | 10 alpha units per keypress |
| Alpha Range | 10-250 (prevents fully transparent/opaque states) |

---

## Technical Implementation Plan

### 1. Extend HotkeyEvent Enum

**File:** `src/win32/hotkey.rs`

Add new variants to the `HotkeyEvent` enum to distinguish between the main toggle hotkey and the adjustment hotkeys:

```rust
pub enum HotkeyEvent {
    Pressed,                   // Main toggle hotkey (user-configurable)        
    IncreaseTransparency,      // Ctrl+Shift+PageDown (fixed, increases transparency)
    DecreaseTransparency,      // Ctrl+Shift+PageUp (fixed, decreases transparency)
    Shutdown,
}
```

### 2. Add PageUp/PageDown Key Support

**File:** `src/win32/hotkey.rs`

Update the `key_name_to_vk()` function to recognize PageUp and PageDown keys:

```rust
fn key_name_to_vk(key_name: &str) -> Option<u32> {
    match key_name.to_uppercase().as_str() {
        // ... existing keys ...
        "PAGEUP" | "PRIOR" => Some(VK_PRIOR as u32),
        "PAGEDOWN" | "NEXT" => Some(VK_NEXT as u32),
        _ => None,
    }
}
```

**Win32 Constants needed:**
- `VK_PRIOR` (0x21) - PageUp key
- `VK_NEXT` (0x22) - PageDown key

### 3. Register Hardcoded Adjustment Hotkeys

**File:** `src/win32/hotkey.rs`

In the `HotkeyManager::new()` or initialization, register the two fixed hotkeys:

```rust
impl HotkeyManager {
    pub fn new() -> Self {
        // ... existing initialization ...

        // Register fixed adjustment hotkeys
        let _ = manager.register_hotkey("PAGEUP", true, true, false, false);    // Ctrl+Shift+PageUp
        let _ = manager.register_hotkey("PAGEDOWN", true, true, false, false);  // Ctrl+Shift+PageDown

        manager
    }
}
```

These hotkeys are separate from the user's configurable main toggle hotkey.

### 4. Add Settings Field

**File:** `src/settings.rs`

Add a new boolean field to the `Settings` struct:

```rust
pub struct Settings {
    // existing fields...
    pub adjust_transparency_enabled: bool,
}
```

**Changes required:**

1. Add `adjust_transparency_enabled: bool` field to `Settings` struct
2. Update `Default` impl to set `adjust_transparency_enabled: true`
3. Update `load()` to read `AdjustTransparencyEnabled` from registry using `read_bool()`
4. Update `save()` to write `AdjustTransparencyEnabled` to registry

### 5. Add Transparency Adjustment Methods

**File:** `src/win32/window.rs`

Add two new methods to `TransparencyController` to handle transparency adjustments:

```rust
impl TransparencyController {
    pub fn increase_active_window_transparency(&mut self, step: u8) -> Result<(), String> {
        let hwnd = self.get_foreground_window()?;
        self.adjust_window_transparency(hwnd, -(step as i16))
    }

    pub fn decrease_active_window_transparency(&mut self, step: u8) -> Result<(), String> {
        let hwnd = self.get_foreground_window()?;
        self.adjust_window_transparency(hwnd, step as i16)
    }

    fn adjust_window_transparency(&mut self, hwnd: HWND, delta: i16) -> Result<(), String> {
        // Get current alpha from tracker, or apply transparency first if not tracked
        let current_alpha = match self.tracker.get(&hwnd) {
            Some(info) => info.current_alpha,
            None => {
                // Window not yet transparent, make it transparent with default_alpha
                self.apply_transparency(hwnd)?;
                self.default_alpha
            }
        };

        // Calculate new alpha, clamped to 10-250 range
        let new_alpha = ((current_alpha as i16) + delta)
            .max(10)
            .min(250) as u8;

        // Apply the new alpha value
        if WindowApi::set_layered_alpha(hwnd, new_alpha) {
            if let Some(info) = self.tracker.get_mut(&hwnd) {
                info.current_alpha = new_alpha;
            }
            Ok(())
        } else {
            Err("Failed to adjust window transparency".to_string())
        }
    }

    fn get_foreground_window(&self) -> Result<HWND, String> {
        let hwnd = unsafe { GetForegroundWindow() };
        if hwnd.0.is_null() {
            Err("No foreground window".to_string())
        } else {
            Ok(hwnd)
        }
    }
}
```

### 6. Update Main Event Loop

**File:** `src/main.rs`

Update the hotkey event handling to process the new IncreaseTransparency and DecreaseTransparency events:

```rust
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
```

### 7. UI Changes

**File:** `src/ui.slint`

Add a checkbox to enable/disable the adjustment hotkey feature:

```slint
// Add to AppWindow component properties:
in-out property <bool> adjust-transparency-checked: false;
callback adjust-transparency-changed(bool);

// Add UI element in the settings panel (after other checkboxes):
Rectangle {
    background: #2c313a;
    border-radius: 8px;
    height: 50px;

    HorizontalLayout {
        padding: 12px;
        spacing: 8px;

        CheckBox {
            text: "Enable transparency adjustment (Ctrl+Shift+PageUp/Down)";
            checked: adjust-transparency-checked;
            toggled => {
                adjust-transparency-checked = self.checked;
                root.adjust-transparency-changed(self.checked);
            }
        }
    }
}
```

Update window height to accommodate new control (increase by ~50px).

### 8. UI Callbacks

**File:** `src/main.rs`

Wire up the UI checkbox callbacks:

**In `sync_ui_from_settings`:**

```rust
fn sync_ui_from_settings(ui: &AppWindow, settings: &Settings) {
    // existing code...
    ui.set_adjust_transparency_checked(settings.adjust_transparency_enabled);
}
```

**In `setup_ui_callbacks`:**

```rust
let s = settings.clone();
ui.on_adjust_transparency_changed(move |checked| {
    s.borrow_mut().adjust_transparency_enabled = checked;
});
```

---

## Implementation Order

1. **Add HotkeyEvent variants** - modify enum in hotkey system
2. **Add PageUp/PageDown key support** - update key name parsing
3. **Register adjustment hotkeys** - hook up hardcoded hotkey registration
4. **Extend Settings struct** - add new field and registry persistence
5. **Add adjustment methods to TransparencyController** - core transparency logic
6. **Update event loop** - handle new hotkey events
7. **Update UI** - add checkbox and bind callbacks
8. **Test all scenarios** - validation

---

## Testing Considerations

### Manual Test Cases

1. **Increase transparency**: Press Ctrl+Shift+PageDown on a transparent window, verify it becomes more transparent (alpha decreases)
2. **Decrease transparency**: Press Ctrl+Shift+PageUp on a transparent window, verify it becomes less transparent (alpha increases)
3. **Non-transparent window**: Focus a non-transparent window, press Ctrl+Shift+PageDown, verify it becomes transparent at the default level and then responds to further adjustments
4. **Alpha bounds**: Press Ctrl+Shift+PageUp/PageDown repeatedly, verify alpha never goes below 10 or above 250
5. **Feature toggle**: Disable the setting, press hotkeys, verify nothing happens; enable and verify it works again
6. **Setting persistence**: Toggle the checkbox, restart app, verify setting is remembered
7. **Integration with auto-apply**: Enable auto-apply and adjustment hotkeys, restart, verify all windows become transparent, then adjust individual windows with hotkeys
8. **Hotkey isolation**: Verify adjustment hotkeys work independently from the main toggle hotkey

### Edge Cases

- Window closes while adjusting
- Rapidly pressing hotkeys
- Foreground window changes between keypresses
- Feature disabled while holding keys
- Multiple windows at same transparency level

---

## Security Considerations

- Hotkeys are global but only affect the currently foreground window
- No escalation or system modification required
- Window enumeration uses standard, unprivileged Win32 APIs
- All changes are reversible via the toggle hotkey or `restore_all()` on exit
- Fixed hotkey bindings prevent accidental conflicts (users can disable if needed)

---

## Rollback Plan

If issues arise:

1. Setting defaults to `true`, but can be disabled via checkbox
2. Users can disable the feature if it conflicts with other applications
3. Registry value `AdjustTransparencyEnabled` can be manually deleted
4. Hotkey functionality can be removed by setting to `false` in code
5. Main toggle hotkey (Ctrl+Shift+T or user-configured) remains independent
6. All window state is preserved in `WindowTracker` and reversible
