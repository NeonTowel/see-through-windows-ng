use std::collections::HashMap;
use winreg::RegKey;
use winreg::enums::*;

const REG_PATH: &str = r"Software\MOBZystems\MOBZXRay";
const APP_OVERRIDES_REG_PATH: &str = r"Software\MOBZystems\MOBZXRay\AppOverrides";

pub fn load_app_overrides() -> HashMap<String, u8> {
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(APP_OVERRIDES_REG_PATH) else {
        return HashMap::new();
    };
    key.enum_values()
        .filter_map(Result::ok)
        .filter_map(|(name, _)| {
            let alpha = key.get_value::<String, _>(&name).ok()?.parse::<u8>().ok()?;
            Some((name, alpha))
        })
        .collect()
}

pub fn save_app_override(exe_name: &str, alpha: u8) {
    if let Ok((key, _)) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(APP_OVERRIDES_REG_PATH) {
        let _ = key.set_value(exe_name, &alpha.to_string());
    }
}

pub fn remove_app_override(exe_name: &str) {
    if let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey_with_flags(APP_OVERRIDES_REG_PATH, KEY_SET_VALUE)
    {
        let _ = key.delete_value(exe_name);
    }
}

#[derive(Clone)]
pub struct Settings {
    pub transparency: u8,
    pub click_through: bool,
    pub topmost: bool,
    pub hotkey_key: String,
    pub hotkey_shift: bool,
    pub hotkey_ctrl: bool,
    pub hotkey_alt: bool,
    pub hotkey_win: bool,
    pub auto_apply_on_startup: bool,
    pub adjust_transparency_enabled: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            transparency: 64,
            click_through: false,
            topmost: true,
            hotkey_key: "Z".to_string(),
            hotkey_shift: true,
            hotkey_ctrl: true,
            hotkey_alt: false,
            hotkey_win: false,
            auto_apply_on_startup: false,
            adjust_transparency_enabled: true,
        }
    }
}

impl Settings {
    pub fn load() -> Self {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let key = hkcu.open_subkey(REG_PATH).ok();

        let transparency = key
            .as_ref()
            .and_then(|k| k.get_value::<String, _>("Transparency").ok())
            .and_then(|v| v.parse::<u8>().ok())
            .unwrap_or(64)
            .clamp(10, 250);

        let click_through = Self::read_bool(&key, "ClickThrough", false);
        let topmost = Self::read_bool(&key, "TopMost", true);

        let hotkey_key = key
            .as_ref()
            .and_then(|k| k.get_value::<String, _>("Hotkey").ok())
            .unwrap_or_else(|| "Z".to_string());

        let hotkey_shift = Self::read_bool(&key, "Shift", true);
        let hotkey_ctrl = Self::read_bool(&key, "Control", true);
        let hotkey_alt = Self::read_bool(&key, "Alt", false);
        let hotkey_win = Self::read_bool(&key, "Windows", false);
        let auto_apply_on_startup = Self::read_bool(&key, "AutoApplyOnStartup", false);
        let adjust_transparency_enabled = Self::read_bool(&key, "AdjustTransparencyEnabled", true);

        Self {
            transparency,
            click_through,
            topmost,
            hotkey_key,
            hotkey_shift,
            hotkey_ctrl,
            hotkey_alt,
            hotkey_win,
            auto_apply_on_startup,
            adjust_transparency_enabled,
        }
    }

    pub fn save(&self) {
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        if let Ok((key, _)) = hkcu.create_subkey(REG_PATH) {
            let _ = key.set_value("Transparency", &self.transparency.to_string());
            let _ = key.set_value("ClickThrough", &Self::bool_to_string(self.click_through));
            let _ = key.set_value("TopMost", &Self::bool_to_string(self.topmost));
            let _ = key.set_value("Hotkey", &self.hotkey_key);
            let _ = key.set_value("Shift", &Self::bool_to_string(self.hotkey_shift));
            let _ = key.set_value("Control", &Self::bool_to_string(self.hotkey_ctrl));
            let _ = key.set_value("Alt", &Self::bool_to_string(self.hotkey_alt));
            let _ = key.set_value("Windows", &Self::bool_to_string(self.hotkey_win));
            let _ = key.set_value(
                "AutoApplyOnStartup",
                &Self::bool_to_string(self.auto_apply_on_startup),
            );
            let _ = key.set_value(
                "AdjustTransparencyEnabled",
                &Self::bool_to_string(self.adjust_transparency_enabled),
            );
        }
    }

    fn read_bool(key: &Option<RegKey>, name: &str, default: bool) -> bool {
        key.as_ref()
            .and_then(|k| k.get_value::<String, _>(name).ok())
            .map(|v| v == "1")
            .unwrap_or(default)
    }

    fn bool_to_string(b: bool) -> &'static str {
        if b { "1" } else { "0" }
    }
}
