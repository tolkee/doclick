//! Reads Ganymède's own "next step" hotkey so the travel shortcut can advance
//! the guide after submitting `/travel`. Ganymède registers its hotkeys
//! globally (RegisterHotKey), so a synthetic chord reaches it while Dofus
//! keeps the foreground.

use std::path::PathBuf;

use windows::core::BOOL;
use windows::Win32::Foundation::{HWND, LPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_LWIN, VK_MENU, VK_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetWindowThreadProcessId, IsWindowVisible,
};

use crate::windows::enumerate::process_basename;
use crate::windows::focus::COMPANION_PROCESS_NAMES;

/// Modifier virtual-keys + main virtual-key of a hotkey chord.
#[derive(Debug, PartialEq, Eq)]
pub struct Chord {
    pub modifiers: Vec<u32>,
    pub key: u32,
}

/// Ganymède's configured "next step" chord, or `None` when its config is
/// missing, unreadable, or the hotkey is unbound.
pub fn next_step_chord() -> Option<Chord> {
    let raw = std::fs::read_to_string(conf_path()?).ok()?;
    let conf: serde_json::Value = serde_json::from_str(&raw).ok()?;
    parse_accelerator(conf.get("shortcuts")?.get("goNextStep")?.as_str()?)
}

/// True when a visible Ganymède window exists. Without it nobody owns the
/// hotkey and the chord would land in Dofus instead.
pub fn is_running() -> bool {
    let mut found = false;
    unsafe {
        let _ = EnumWindows(
            Some(find_companion_window),
            LPARAM(&mut found as *mut bool as isize),
        );
    }
    found
}

fn conf_path() -> Option<PathBuf> {
    let appdata = std::env::var_os("APPDATA")?;
    Some(
        PathBuf::from(appdata)
            .join("com.ganymede.ganymede-app")
            .join("conf.json"),
    )
}

unsafe extern "system" fn find_companion_window(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if !IsWindowVisible(hwnd).as_bool() {
        return true.into();
    }
    let mut pid: u32 = 0;
    GetWindowThreadProcessId(hwnd, Some(&mut pid));
    let is_companion = pid != 0
        && process_basename(pid).is_some_and(|exe| {
            COMPANION_PROCESS_NAMES
                .iter()
                .any(|n| n.eq_ignore_ascii_case(&exe))
        });
    if is_companion {
        *(lparam.0 as *mut bool) = true;
        return false.into();
    }
    true.into()
}

/// Parses a Tauri/Electron accelerator ("CommandOrControl+Shift+E").
fn parse_accelerator(accel: &str) -> Option<Chord> {
    let mut modifiers = Vec::new();
    let mut key = None;
    for tok in accel.split('+').map(str::trim) {
        let modifier = match tok.to_ascii_lowercase().as_str() {
            "commandorcontrol" | "cmdorctrl" | "cmdorcontrol" | "commandorctrl" | "control"
            | "ctrl" => Some(VK_CONTROL.0 as u32),
            "shift" => Some(VK_SHIFT.0 as u32),
            "alt" | "option" | "altgr" => Some(VK_MENU.0 as u32),
            "super" | "meta" | "command" | "cmd" => Some(VK_LWIN.0 as u32),
            _ => None,
        };
        match modifier {
            Some(m) if !modifiers.contains(&m) => modifiers.push(m),
            Some(_) => {}
            None if key.is_none() => key = Some(key_vk(tok)?),
            None => return None,
        }
    }
    Some(Chord {
        modifiers,
        key: key?,
    })
}

fn key_vk(tok: &str) -> Option<u32> {
    let name = tok
        .strip_prefix("Key")
        .or_else(|| tok.strip_prefix("Digit"))
        .unwrap_or(tok);
    crate::shortcuts::vk_from_key_name(name)
}

#[cfg(test)]
mod tests {
    use super::{parse_accelerator, Chord};

    #[test]
    fn parses_ganymede_default() {
        assert_eq!(
            parse_accelerator("CommandOrControl+Shift+E"),
            Some(Chord {
                modifiers: vec![0x11, 0x10],
                key: 0x45
            })
        );
    }

    #[test]
    fn parses_code_style_keys_and_function_keys() {
        assert_eq!(parse_accelerator("Alt+KeyN").map(|c| c.key), Some(0x4E));
        assert_eq!(parse_accelerator("Digit3").map(|c| c.key), Some(0x33));
        assert_eq!(parse_accelerator("F5").map(|c| c.key), Some(0x74));
    }

    #[test]
    fn rejects_unusable_accelerators() {
        for accel in ["", "Shift", "Ctrl+Shift", "Ctrl+E+F", "Ctrl+Pouet"] {
            assert_eq!(parse_accelerator(accel), None, "{accel:?}");
        }
    }
}
