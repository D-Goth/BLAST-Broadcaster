use std::collections::HashMap;
use std::sync::Mutex;

use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutEvent, ShortcutState};

use crate::config::Binding;

// [HOT-01]
pub const EV_HOTKEY: &str = "blast://hotkey";

// [HOT-02]
#[derive(Default)]
pub struct Hotkeys {
    actions: Mutex<HashMap<u32, String>>,
    errors: Mutex<Vec<String>>,
}

// [HOT-03]
#[derive(serde::Serialize, Clone)]
struct Fired<'a> {
    action: &'a str,
    pressed: bool,
}

// [HOT-04]
pub fn on_shortcut<R: Runtime>(app: &AppHandle<R>, shortcut: &Shortcut, event: ShortcutEvent) {
    let Some(state) = app.try_state::<Hotkeys>() else {
        return;
    };
    let Ok(actions) = state.actions.lock() else {
        return;
    };
    if let Some(action) = actions.get(&shortcut.id()) {
        let _ = app.emit(
            EV_HOTKEY,
            Fired {
                action,
                pressed: event.state == ShortcutState::Pressed,
            },
        );
    }
}

// [HOT-05]
pub fn wayland() -> bool {
    std::env::var("XDG_SESSION_TYPE").is_ok_and(|s| s.eq_ignore_ascii_case("wayland"))
        || std::env::var_os("WAYLAND_DISPLAY").is_some()
}

// [HOT-06]
pub fn apply<R: Runtime>(app: &AppHandle<R>, bindings: &[Binding]) {
    let Some(state) = app.try_state::<Hotkeys>() else {
        return;
    };
    let gs = app.global_shortcut();
    let _ = gs.unregister_all();
    let mut actions = HashMap::new();
    let mut errors = Vec::new();
    for b in bindings.iter().filter(|b| b.global && !b.code.is_empty()) {
        match b.code.parse::<Shortcut>() {
            Ok(sc) => match gs.register(sc) {
                Ok(()) => {
                    actions.insert(sc.id(), b.action.clone());
                }
                Err(e) => errors.push(format!("{} : {e}", b.label)),
            },
            Err(e) => errors.push(format!("{} : {e}", b.label)),
        }
    }
    if let Ok(mut a) = state.actions.lock() {
        *a = actions;
    };
    if let Ok(mut e) = state.errors.lock() {
        *e = errors;
    };
}

// [HOT-07]
pub fn errors<R: Runtime>(app: &AppHandle<R>) -> Vec<String> {
    app.try_state::<Hotkeys>()
        .and_then(|s| s.errors.lock().ok().map(|e| e.clone()))
        .unwrap_or_default()
}
