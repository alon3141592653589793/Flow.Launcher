use std::collections::HashMap;

use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};

#[derive(Clone)]
pub enum Binding {
    Toggle,
    Query(String),
}

pub struct Manager {
    _manager: GlobalHotKeyManager,
    bindings: HashMap<u32, Binding>,
}

impl Manager {
    pub fn next(&self) -> Option<Binding> {
        while let Ok(event) = GlobalHotKeyEvent::receiver().try_recv() {
            if event.state != HotKeyState::Pressed {
                continue;
            }
            if let Some(binding) = self.bindings.get(&event.id) {
                return Some(binding.clone());
            }
        }
        None
    }
}

pub fn install(toggle: &str, custom: &[(String, String)]) -> Option<Manager> {
    let manager = GlobalHotKeyManager::new().ok()?;
    let mut bindings: HashMap<u32, Binding> = HashMap::new();
    let mut have_toggle = false;

    if let Some(hotkey) = parse(toggle) {
        let id = hotkey.id();
        if manager.register(hotkey).is_ok() {
            bindings.insert(id, Binding::Toggle);
            have_toggle = true;
        }
    }

    if !have_toggle {
        let fallback = HotKey::new(Some(Modifiers::CONTROL | Modifiers::ALT), Code::Space);
        let id = fallback.id();
        if manager.register(fallback).is_ok() {
            bindings.insert(id, Binding::Toggle);
        }
    }

    for (spec, query) in custom {
        if let Some(hotkey) = parse(spec) {
            let id = hotkey.id();
            if manager.register(hotkey).is_ok() {
                bindings.insert(id, Binding::Query(query.clone()));
            }
        }
    }

    Some(Manager {
        _manager: manager,
        bindings,
    })
}

fn parse(spec: &str) -> Option<HotKey> {
    let mut modifiers = Modifiers::empty();
    let mut code: Option<Code> = None;

    for part in spec.split('+') {
        let part = part.trim().to_lowercase();
        match part.as_str() {
            "" => {}
            "ctrl" | "control" => modifiers |= Modifiers::CONTROL,
            "alt" => modifiers |= Modifiers::ALT,
            "shift" => modifiers |= Modifiers::SHIFT,
            "win" | "super" | "meta" => modifiers |= Modifiers::META,
            other => {
                code = code_for(other);
                if code.is_none() {
                    return None;
                }
            }
        }
    }

    let code = code?;
    let modifiers = if modifiers.is_empty() {
        None
    } else {
        Some(modifiers)
    };
    Some(HotKey::new(modifiers, code))
}

fn code_for(name: &str) -> Option<Code> {
    Some(match name {
        "space" => Code::Space,
        "enter" | "return" => Code::Enter,
        "tab" => Code::Tab,
        "escape" | "esc" => Code::Escape,
        "backspace" => Code::Backspace,
        "delete" | "del" => Code::Delete,
        "insert" | "ins" => Code::Insert,
        "home" => Code::Home,
        "end" => Code::End,
        "pageup" => Code::PageUp,
        "pagedown" => Code::PageDown,
        "up" => Code::ArrowUp,
        "down" => Code::ArrowDown,
        "left" => Code::ArrowLeft,
        "right" => Code::ArrowRight,
        "f1" => Code::F1,
        "f2" => Code::F2,
        "f3" => Code::F3,
        "f4" => Code::F4,
        "f5" => Code::F5,
        "f6" => Code::F6,
        "f7" => Code::F7,
        "f8" => Code::F8,
        "f9" => Code::F9,
        "f10" => Code::F10,
        "f11" => Code::F11,
        "f12" => Code::F12,
        "a" => Code::KeyA,
        "b" => Code::KeyB,
        "c" => Code::KeyC,
        "d" => Code::KeyD,
        "e" => Code::KeyE,
        "f" => Code::KeyF,
        "g" => Code::KeyG,
        "h" => Code::KeyH,
        "i" => Code::KeyI,
        "j" => Code::KeyJ,
        "k" => Code::KeyK,
        "l" => Code::KeyL,
        "m" => Code::KeyM,
        "n" => Code::KeyN,
        "o" => Code::KeyO,
        "p" => Code::KeyP,
        "q" => Code::KeyQ,
        "r" => Code::KeyR,
        "s" => Code::KeyS,
        "t" => Code::KeyT,
        "u" => Code::KeyU,
        "v" => Code::KeyV,
        "w" => Code::KeyW,
        "x" => Code::KeyX,
        "y" => Code::KeyY,
        "z" => Code::KeyZ,
        "0" => Code::Digit0,
        "1" => Code::Digit1,
        "2" => Code::Digit2,
        "3" => Code::Digit3,
        "4" => Code::Digit4,
        "5" => Code::Digit5,
        "6" => Code::Digit6,
        "7" => Code::Digit7,
        "8" => Code::Digit8,
        "9" => Code::Digit9,
        _ => return None,
    })
}
