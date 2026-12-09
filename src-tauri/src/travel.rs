//! Reads `/travel X,Y` from the clipboard and submits it to the main
//! character's Dofus window via Space → Ctrl+V → Enter.

use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, State};
use windows::Win32::UI::Input::KeyboardAndMouse::{VK_CONTROL, VK_RETURN, VK_SPACE, VK_V};

use crate::broadcast::dispatcher::{send_key, send_key_chord, send_key_combo};
use crate::events::{BroadcastStatePayload, EVT_BROADCAST_STATE};
use crate::state::{AppState, BroadcastReason};
use crate::windows::focus::focus_window;

const FOCUS_WAIT: Duration = Duration::from_millis(120);

/// Wait for Dofus to actually focus the chat input after Space is pressed.
/// If we paste before the chat is open, the command lands in the game world
/// (e.g. as a movement input) instead of in chat. 80ms covers Unity's input
/// pipeline at 30 FPS with margin.
const CHAT_OPEN_DELAY: Duration = Duration::from_millis(80);

/// Settle gap between Ctrl+V and Enter so the pasted text is committed to
/// the chat input before we submit. Without it, Enter occasionally fires on
/// an empty input.
const POST_PASTE_DELAY: Duration = Duration::from_millis(30);

/// Lets Dofus consume Enter before the Ganymède chord presses Ctrl/Shift,
/// which would otherwise turn the submit into a modified Enter.
const PRE_GANYMEDE_DELAY: Duration = Duration::from_millis(50);

static TRAVEL_IN_FLIGHT: AtomicBool = AtomicBool::new(false);

struct InFlightGuard;

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        TRAVEL_IN_FLIGHT.store(false, Ordering::Release);
    }
}

/// Runs the travel sequence on its own thread. It sleeps ~250ms and may be
/// triggered from the LL mouse hook, which Windows silently unhooks if a
/// callback outlives `LowLevelHooksTimeout`. Presses during a running
/// sequence are dropped so two sequences never interleave their keys.
pub fn spawn_travel_from_clipboard(app: &AppHandle) {
    if TRAVEL_IN_FLIGHT.swap(true, Ordering::AcqRel) {
        tracing::debug!("travel: previous sequence still running, ignored");
        return;
    }
    let app = app.clone();
    let spawned = std::thread::Builder::new()
        .name("doclick-travel".into())
        .spawn(move || {
            let _guard = InFlightGuard;
            run_travel_from_clipboard(&app, app.state::<AppState>());
        });
    if let Err(err) = spawned {
        TRAVEL_IN_FLIGHT.store(false, Ordering::Release);
        tracing::warn!(?err, "travel: could not spawn worker thread");
    }
}

fn run_travel_from_clipboard(app: &AppHandle, state: State<'_, AppState>) {
    let Some(_command) = read_validated_travel_command() else {
        tracing::debug!("travel: clipboard does not contain a valid /travel command");
        return;
    };
    let Some(hwnd) = state.main_character_hwnd() else {
        tracing::debug!("travel: no main character set, or its window is not live");
        return;
    };

    // Disable broadcast before sending keys, otherwise our Space/Enter would
    // be replayed to followers and they'd all open chat. The user re-enables
    // manually after the trip — auto-restore would surprise the user mid-action.
    disable_broadcast_if_on(app, &state);

    if !focus_window(hwnd, FOCUS_WAIT) {
        tracing::warn!(
            target = format!("{hwnd:#x}"),
            "travel: could not focus main character window"
        );
        return;
    }

    if !send_key(VK_SPACE.0 as u32) {
        tracing::warn!("travel: SendInput rejected Space");
        return;
    }
    std::thread::sleep(CHAT_OPEN_DELAY);

    if !send_key_combo(VK_CONTROL.0 as u32, VK_V.0 as u32) {
        tracing::warn!("travel: SendInput rejected Ctrl+V");
        return;
    }
    std::thread::sleep(POST_PASTE_DELAY);

    if !send_key(VK_RETURN.0 as u32) {
        tracing::warn!("travel: SendInput rejected Enter");
        return;
    }

    if state.read().shortcuts.ganymede_next_step_after_travel {
        advance_ganymede_step();
    }
}

fn advance_ganymede_step() {
    if !crate::ganymede::is_running() {
        tracing::debug!("travel: Ganymède not running, next step skipped");
        return;
    }
    let Some(chord) = crate::ganymede::next_step_chord() else {
        tracing::warn!("travel: Ganymède next-step hotkey not found in its config");
        return;
    };
    std::thread::sleep(PRE_GANYMEDE_DELAY);
    if !send_key_chord(&chord.modifiers, chord.key) {
        tracing::warn!("travel: SendInput rejected Ganymède next-step chord");
    }
}

fn disable_broadcast_if_on(app: &AppHandle, state: &State<'_, AppState>) {
    let was_on = {
        let mut inner = state.write();
        let prev = inner.broadcast_enabled;
        inner.broadcast_enabled = false;
        prev
    };
    if was_on {
        let _ = app.emit(
            EVT_BROADCAST_STATE,
            BroadcastStatePayload {
                enabled: false,
                reason: BroadcastReason::User,
            },
        );
    }
}

/// Reads the clipboard and, when it holds a travel command in any accepted
/// form, rewrites it as the canonical `/travel X,Y` that Ctrl+V will paste.
fn read_validated_travel_command() -> Option<String> {
    let mut clipboard = arboard::Clipboard::new().ok()?;
    let raw = clipboard.get_text().ok()?;
    let command = parse_travel_command(&raw)?;
    if raw != command && clipboard.set_text(command.clone()).is_err() {
        return None;
    }
    Some(command)
}

/// Accepts `/travel X,Y`, `/travel X, Y` and `/travel X Y` (map-site copy
/// buttons disagree on the separator); anything else is rejected.
fn parse_travel_command(raw: &str) -> Option<String> {
    let rest = raw.trim().strip_prefix("/travel")?;
    if !rest.starts_with(char::is_whitespace) {
        return None;
    }
    let mut parts = rest
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|p| !p.is_empty());
    let x = parts.next()?.parse::<i32>().ok()?;
    let y = parts.next()?.parse::<i32>().ok()?;
    if parts.next().is_some() || rest.matches(',').count() > 1 {
        return None;
    }
    Some(format!("/travel {x},{y}"))
}

#[cfg(test)]
mod tests {
    use super::parse_travel_command;

    #[test]
    fn accepts_comma_and_space_separators() {
        for raw in [
            "/travel 6,-19",
            "/travel 6 -19",
            "/travel 6, -19",
            " /travel  6 , -19\r\n",
        ] {
            assert_eq!(parse_travel_command(raw).as_deref(), Some("/travel 6,-19"));
        }
    }

    #[test]
    fn rejects_malformed_input() {
        for raw in [
            "",
            "/travel",
            "/travel 6",
            "/travel6,-19",
            "/travel 6,,-19",
            "/travel 6,-19,3",
            "/travel a,b",
            "hello /travel 6,-19",
        ] {
            assert_eq!(parse_travel_command(raw), None, "{raw:?}");
        }
    }
}
