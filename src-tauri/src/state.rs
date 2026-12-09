use std::sync::Arc;

use parking_lot::RwLock;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// Receives broadcasts (the default for any detected Dofus window).
    /// `main` from older profile files is silently coerced to this.
    #[serde(alias = "main")]
    Follower,
    Ignored,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value")]
pub enum MatchStrategy {
    /// Match by a substring of the window title (typically the character name).
    WindowTitleContains(String),
    /// Match by PID (only stable within a session).
    Pid(u32),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CharacterProfile {
    pub id: String,
    pub display_name: String,
    pub role: Role,
    pub match_strategy: MatchStrategy,
    /// Class slug captured at import time so the avatar still renders when no
    /// live Dofus window matches the profile.
    #[serde(default)]
    pub dofus_class: Option<String>,
}

impl CharacterProfile {
    pub fn matches_window(&self, title: &str, pid: u32) -> bool {
        match &self.match_strategy {
            MatchStrategy::WindowTitleContains(needle) => {
                !needle.is_empty() && title.contains(needle.as_str())
            }
            MatchStrategy::Pid(p) => *p == pid,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct LiveWindow {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
    pub class_name: String,
    /// Dofus class slug parsed from the title (e.g. "iop", "cra"), if recognisable.
    pub dofus_class: Option<String>,
    /// Character name parsed from the title (first " - " segment).
    pub character_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WindowEntry {
    pub hwnd: isize,
    pub pid: u32,
    pub title: String,
    pub class_name: String,
    pub dofus_class: Option<String>,
    pub character_name: Option<String>,
    pub profile: Option<CharacterProfile>,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BroadcastReason {
    User,
    AutoDisabledForegroundMismatch,
    PanicHotkey,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Orientation {
    #[default]
    Horizontal,
    Vertical,
}

#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum OverlayScale {
    Small,
    #[default]
    Medium,
    Large,
}

/// How aggressively the dispatcher paces the focus-cycle. The inter-step
/// delays exist because Unity drops input that arrives before a window has
/// settled focus; "safe" grows them for setups where clicks get lost.
/// Concrete values live next to the dispatcher (`timings_for`).
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum DispatchSpeed {
    /// "turbo" existed briefly on pre-release builds; coerce it silently.
    #[default]
    #[serde(alias = "turbo")]
    Normal,
    Safe,
}

/// Persisted user-resized overlay dimensions, per orientation. Stored in
/// logical pixels so the size is DPI-independent across reboots / monitor
/// swaps. Each orientation's resize handle only adjusts the main axis
/// (width in horizontal mode, height in vertical). The locked axis is
/// recomputed at apply time, so its stored value is ignored; we keep both
/// values for serialization stability.
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct OverlaySizes {
    pub horizontal: Option<(u32, u32)>,
    pub vertical: Option<(u32, u32)>,
}

/// Configurable global-shortcut bindings. Each value is an accelerator string
/// (e.g. "Ctrl+Alt+B") or `None` if unbound. Defaults to all-`None` so the user
/// opts in explicitly.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ShortcutBindings {
    pub toggle_broadcast: Option<String>,
    pub open_settings: Option<String>,
    pub close_app: Option<String>,
    /// Posts WM_CLOSE to every running Dofus / Ganymede window, then exits
    /// Doclick. Escape-hatch: fires regardless of foreground window.
    pub close_all: Option<String>,
    /// 1-based slots for "switch to char N". Index 0 = char 1.
    pub focus_char: Vec<Option<String>>,
    pub focus_next: Option<String>,
    pub focus_prev: Option<String>,
    pub focus_main: Option<String>,
    /// Reads `/travel X,Y` from the clipboard, focuses the main character's
    /// window, and submits the command via Space → Ctrl+V → Enter.
    pub send_travel_command: Option<String>,
    /// After a submitted `/travel`, fire Ganymède's "next step" hotkey.
    pub ganymede_next_step_after_travel: bool,
}

impl ShortcutBindings {
    pub fn ensure_focus_char_slots(&mut self) {
        while self.focus_char.len() < 8 {
            self.focus_char.push(None);
        }
    }
}

#[derive(Debug)]
pub struct InnerState {
    pub profiles: Vec<CharacterProfile>,
    pub live_windows: Vec<LiveWindow>,
    pub broadcast_enabled: bool,
    pub broadcast_keys_enabled: bool,
    pub panic_hotkey: String, // accelerator string, e.g. "Ctrl+Shift+F12"
    pub pvp_warning_acknowledged: bool,
    pub overlay_position: Option<(i32, i32)>,
    pub overlay_sizes: OverlaySizes,
    pub settings_size: Option<(u32, u32)>,
    pub settings_position: Option<(i32, i32)>,
    pub main_character_id: Option<String>,
    pub profile_order: Vec<String>,
    pub orientation: Orientation,
    pub overlay_scale: OverlayScale,
    pub shortcuts: ShortcutBindings,
    pub dispatch_speed: DispatchSpeed,
    /// Runtime-only — never persisted. Guards against concurrent
    /// `check_for_update` invocations (user mashes the manual button while
    /// the startup check is still in flight).
    pub update_check_in_flight: bool,
    /// Runtime-only — used to throttle the startup auto-check to at most
    /// once every 6h within a single process lifetime.
    pub last_update_check: Option<std::time::Instant>,
}

impl Default for InnerState {
    fn default() -> Self {
        let mut shortcuts = ShortcutBindings::default();
        shortcuts.ensure_focus_char_slots();
        Self {
            profiles: Vec::new(),
            live_windows: Vec::new(),
            broadcast_enabled: false,
            broadcast_keys_enabled: true,
            panic_hotkey: "Ctrl+Shift+F12".into(),
            pvp_warning_acknowledged: false,
            overlay_position: None,
            overlay_sizes: OverlaySizes::default(),
            settings_size: None,
            settings_position: None,
            main_character_id: None,
            profile_order: Vec::new(),
            orientation: Orientation::default(),
            overlay_scale: OverlayScale::default(),
            shortcuts,
            dispatch_speed: DispatchSpeed::default(),
            update_check_in_flight: false,
            last_update_check: None,
        }
    }
}

impl InnerState {
    /// The imported profile matching a live window, if any. Single source of
    /// truth for profile resolution — every "is this window tracked?" check
    /// must go through here.
    pub fn profile_for(&self, title: &str, pid: u32) -> Option<&CharacterProfile> {
        self.profiles.iter().find(|p| p.matches_window(title, pid))
    }

    /// HWNDs of every live Dofus window linked to an imported profile.
    pub fn tracked_hwnds(&self) -> Vec<isize> {
        self.live_windows
            .iter()
            .filter(|w| self.profile_for(&w.title, w.pid).is_some())
            .map(|w| w.hwnd)
            .collect()
    }
}

#[derive(Debug, Clone)]
pub struct AppState(Arc<RwLock<InnerState>>, Arc<ConfigReady>);

impl Default for AppState {
    fn default() -> Self {
        Self(
            Arc::new(RwLock::new(InnerState::default())),
            Arc::new(ConfigReady::default()),
        )
    }
}

/// One-shot "persisted config is loaded and applied" latch, flipped by
/// `setup` once. Snapshot reads await it so the webview's first hydrate can
/// never observe default state — without this the overlay briefly painted at
/// default size before snapping to the saved one.
#[derive(Debug, Default)]
pub struct ConfigReady {
    flag: std::sync::atomic::AtomicBool,
    notify: tokio::sync::Notify,
}

impl AppState {
    pub fn read(&self) -> parking_lot::RwLockReadGuard<'_, InnerState> {
        self.0.read()
    }

    pub fn write(&self) -> parking_lot::RwLockWriteGuard<'_, InnerState> {
        self.0.write()
    }

    pub fn mark_config_loaded(&self) {
        self.1
            .flag
            .store(true, std::sync::atomic::Ordering::Release);
        self.1.notify.notify_waiters();
    }

    /// Resolves once `mark_config_loaded` has run. Immediate afterwards.
    pub async fn config_loaded(&self) {
        // Create the notified future before re-checking the flag so a
        // notify_waiters firing in between cannot be lost.
        let notified = self.1.notify.notified();
        if self.1.flag.load(std::sync::atomic::Ordering::Acquire) {
            return;
        }
        notified.await;
    }

    /// Resolve every live window against profiles for the React store.
    pub fn snapshot_windows(&self) -> Vec<WindowEntry> {
        let inner = self.0.read();
        inner
            .live_windows
            .iter()
            .map(|w| WindowEntry {
                hwnd: w.hwnd,
                pid: w.pid,
                title: w.title.clone(),
                class_name: w.class_name.clone(),
                dofus_class: w.dofus_class.clone(),
                character_name: w.character_name.clone(),
                profile: inner.profile_for(&w.title, w.pid).cloned(),
            })
            .collect()
    }

    /// Returns the HWNDs that should receive a broadcast click whose source
    /// (the focused window when the user clicked) is `source_hwnd`.
    ///
    /// Every tracked Dofus window other than `source_hwnd` counts as a
    /// target as long as it matches an imported profile.
    pub fn broadcast_targets(&self, source_hwnd: isize) -> Vec<isize> {
        let mut targets = self.all_hwnds();
        targets.retain(|h| *h != source_hwnd);
        targets
    }

    /// HWND of the live window matching `main_character_id`, if any.
    /// Returns `None` when no main is set, the profile is gone, or no live
    /// window currently matches it.
    pub fn main_character_hwnd(&self) -> Option<isize> {
        let inner = self.0.read();
        let id = inner.main_character_id.as_ref()?;
        let profile = inner.profiles.iter().find(|p| &p.id == id)?;
        inner
            .live_windows
            .iter()
            .find(|w| profile.matches_window(&w.title, w.pid))
            .map(|w| w.hwnd)
    }

    /// All Dofus HWNDs we know about that are linked to an imported profile.
    pub fn all_hwnds(&self) -> Vec<isize> {
        self.0.read().tracked_hwnds()
    }

    /// Visible windows ordered by `profile_order`. Only windows linked to an
    /// imported profile are included.
    pub fn ordered_visible_hwnds(&self) -> Vec<isize> {
        let inner = self.0.read();
        let mut items: Vec<(isize, Option<usize>, &str)> = inner
            .live_windows
            .iter()
            .filter_map(|w| {
                let profile = inner.profile_for(&w.title, w.pid)?;
                let idx = inner.profile_order.iter().position(|id| id == &profile.id);
                Some((w.hwnd, idx, w.title.as_str()))
            })
            .collect();
        items.sort_by(|a, b| match (a.1, b.1) {
            (Some(x), Some(y)) => x.cmp(&y),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.2.cmp(b.2),
        });
        items.into_iter().map(|(h, _, _)| h).collect()
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StateSnapshot {
    pub windows: Vec<WindowEntry>,
    pub profiles: Vec<CharacterProfile>,
    pub broadcast_enabled: bool,
    pub broadcast_keys_enabled: bool,
    pub panic_hotkey: String,
    pub pvp_warning_acknowledged: bool,
    pub main_character_id: Option<String>,
    pub profile_order: Vec<String>,
    pub orientation: Orientation,
    pub overlay_scale: OverlayScale,
    pub overlay_sizes: OverlaySizes,
    pub settings_size: Option<(u32, u32)>,
    pub shortcuts: ShortcutBindings,
    pub dispatch_speed: DispatchSpeed,
}

impl InnerState {
    pub fn to_snapshot(&self, windows: Vec<WindowEntry>) -> StateSnapshot {
        StateSnapshot {
            windows,
            profiles: self.profiles.clone(),
            broadcast_enabled: self.broadcast_enabled,
            broadcast_keys_enabled: self.broadcast_keys_enabled,
            panic_hotkey: self.panic_hotkey.clone(),
            pvp_warning_acknowledged: self.pvp_warning_acknowledged,
            main_character_id: self.main_character_id.clone(),
            profile_order: self.profile_order.clone(),
            orientation: self.orientation,
            overlay_scale: self.overlay_scale,
            overlay_sizes: self.overlay_sizes,
            settings_size: self.settings_size,
            shortcuts: self.shortcuts.clone(),
            dispatch_speed: self.dispatch_speed,
        }
    }
}
