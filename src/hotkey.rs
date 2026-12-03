use crate::constants::*;
use global_hotkey::hotkey::HotKey;
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
use iced::Subscription;
use std::sync::{Mutex, Once};

/// Where hotkey events go: the sender for the live subscription, if any.
static EVENT_SINK: Mutex<Option<UnboundedSender<HotkeyEvent>>> = Mutex::new(None);
static INSTALL_HANDLER: Once = Once::new();

/// Routes global-hotkey's events to `EVENT_SINK` instead of its polled
/// channel, so the app is woken only when a hotkey is actually pressed.
///
/// global-hotkey keeps its handler in a set-once cell, and an event arriving
/// before the handler is set fixes the cell at "no handler" for good. So this
/// must run once, before any hotkey is registered.
fn install_event_handler() {
    INSTALL_HANDLER.call_once(|| {
        GlobalHotKeyEvent::set_event_handler(Some(|event: GlobalHotKeyEvent| {
            let event = match event.state() {
                HotKeyState::Pressed => HotkeyEvent::Pressed,
                HotKeyState::Released => HotkeyEvent::Released,
            };
            if let Some(sink) = EVENT_SINK.lock().unwrap().as_ref() {
                let _ = sink.unbounded_send(event);
            }
        }));
    });
}

/// The stream behind the hotkey subscription: points `EVENT_SINK` at itself.
fn hotkey_events() -> UnboundedReceiver<HotkeyEvent> {
    let (sender, receiver) = mpsc::unbounded();
    *EVENT_SINK.lock().unwrap() = Some(sender);
    receiver
}

pub struct HotkeyManager {
    manager: Option<GlobalHotKeyManager>,
    current_hotkey: Option<HotKey>,
    enabled: bool,
    combination: String,
}

impl Clone for HotkeyManager {
    fn clone(&self) -> Self {
        Self {
            manager: GlobalHotKeyManager::new().ok(),
            current_hotkey: self.current_hotkey,
            enabled: self.enabled,
            combination: self.combination.clone(),
        }
    }
}

impl HotkeyManager {
    pub fn new() -> Self {
        install_event_handler();
        Self {
            manager: GlobalHotKeyManager::new().ok(),
            current_hotkey: None,
            enabled: false,
            combination: DEFAULT_HOTKEY.to_string(),
        }
    }

    pub fn with_config(combination: String, enabled: bool) -> Self {
        let mut manager = Self::new();
        manager.combination = combination;
        manager.enabled = enabled;

        if let Ok(hotkey) = Self::parse_hotkey(&manager.combination) {
            manager.current_hotkey = Some(hotkey);
            if enabled {
                manager.register_current_hotkey();
            }
        }

        manager
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled
    }

    pub fn get_combination(&self) -> &str {
        &self.combination
    }

    pub fn parse_hotkey(combination: &str) -> Result<HotKey, String> {
        HotKey::try_from(combination).map_err(|_| ERROR_HOTKEY_PARSE.to_string())
    }

    pub fn is_valid_hotkey(combination: &str) -> bool {
        HotKey::try_from(combination).is_ok()
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<String, String> {
        if enabled == self.enabled {
            return Ok(self.get_status_message());
        }

        if enabled {
            self.enabled = true;
            if self.register_current_hotkey() {
                Ok(STATUS_HOTKEY_REGISTERED.to_string())
            } else {
                Err(STATUS_HOTKEY_FAILED.to_string())
            }
        } else {
            self.unregister_current_hotkey();
            self.enabled = false;
            Ok("Hotkeys disabled".to_string())
        }
    }

    pub fn update_combination(&mut self, new_combination: String) -> Result<String, String> {
        let parsed_hotkey = Self::parse_hotkey(&new_combination)?;

        if self.enabled {
            self.unregister_current_hotkey();
        }

        self.combination = new_combination;
        self.current_hotkey = Some(parsed_hotkey);

        if self.enabled {
            if self.register_current_hotkey() {
                Ok(STATUS_HOTKEY_REGISTERED.to_string())
            } else {
                Err(ERROR_HOTKEY_REGISTER.to_string())
            }
        } else {
            Ok("Hotkey updated (disabled)".to_string())
        }
    }

    fn register_current_hotkey(&self) -> bool {
        if let (Some(ref manager), Some(hotkey)) = (&self.manager, &self.current_hotkey) {
            if self.enabled {
                return manager.register(*hotkey).is_ok();
            }
        }
        false
    }

    fn unregister_current_hotkey(&self) -> bool {
        if let (Some(ref manager), Some(hotkey)) = (&self.manager, &self.current_hotkey) {
            return manager.unregister(*hotkey).is_ok();
        }
        false
    }

    pub fn get_status_message(&self) -> String {
        if self.enabled {
            if self.current_hotkey.is_some() {
                STATUS_HOTKEY_REGISTERED.to_string()
            } else {
                STATUS_HOTKEY_FAILED.to_string()
            }
        } else {
            STATUS_READY.to_string()
        }
    }

    pub fn create_subscription(&self) -> Subscription<HotkeyEvent> {
        if self.enabled && self.current_hotkey.is_some() {
            Subscription::run(hotkey_events)
        } else {
            Subscription::none()
        }
    }
}

impl Default for HotkeyManager {
    fn default() -> Self {
        Self::new()
    }
}

#[derive(Debug, Clone)]
pub enum HotkeyEvent {
    Pressed,
    Released,
}
