//! The global hotkey on Linux.
//!
//! Under X11 the global-hotkey crate works, so this wraps `hotkey.rs`, the
//! same code macOS and Windows use. Under Wayland apps can't grab keys, so it
//! asks the desktop for the shortcut through the XDG GlobalShortcuts portal
//! (GNOME 48+, KDE Plasma) instead. The desktop shows a dialog the first time,
//! remembers the key, and tells the app when it's pressed. The shortcut is
//! only live while the app is running.

#[path = "hotkey.rs"]
mod x11;

use crate::platform;
use iced::Subscription;

#[derive(Debug, Clone)]
pub enum HotkeyEvent {
    Pressed,
    Released,
    /// Wayland only: the desktop has assigned the shortcut (its description,
    /// e.g. "Backslash"), or couldn't.
    Bound(Result<String, String>),
}

impl From<x11::HotkeyEvent> for HotkeyEvent {
    fn from(event: x11::HotkeyEvent) -> Self {
        match event {
            x11::HotkeyEvent::Pressed => HotkeyEvent::Pressed,
            x11::HotkeyEvent::Released => HotkeyEvent::Released,
        }
    }
}

pub enum HotkeyManager {
    X11(x11::HotkeyManager),
    Portal(portal::Shortcut),
}

impl HotkeyManager {
    pub fn with_config(combination: String, enabled: bool) -> Self {
        if platform::is_wayland() {
            HotkeyManager::Portal(portal::Shortcut::new(combination, enabled))
        } else {
            HotkeyManager::X11(x11::HotkeyManager::with_config(combination, enabled))
        }
    }

    /// Whether the desktop, not this app, decides which key is the hotkey.
    pub fn desktop_assigned(&self) -> bool {
        matches!(self, HotkeyManager::Portal(_))
    }

    pub fn is_enabled(&self) -> bool {
        match self {
            HotkeyManager::X11(manager) => manager.is_enabled(),
            HotkeyManager::Portal(shortcut) => shortcut.enabled,
        }
    }

    /// The hotkey to show. Under Wayland, the key the desktop assigned once
    /// known, which may not be the one we suggested.
    pub fn get_combination(&self) -> String {
        match self {
            HotkeyManager::X11(manager) => manager.get_combination().to_string(),
            HotkeyManager::Portal(shortcut) => shortcut.description(),
        }
    }

    pub fn is_valid_hotkey(combination: &str) -> bool {
        x11::HotkeyManager::is_valid_hotkey(combination)
    }

    pub fn set_enabled(&mut self, enabled: bool) -> Result<String, String> {
        match self {
            HotkeyManager::X11(manager) => manager.set_enabled(enabled),
            HotkeyManager::Portal(shortcut) => Ok(shortcut.set_enabled(enabled)),
        }
    }

    pub fn update_combination(&mut self, new_combination: String) -> Result<String, String> {
        match self {
            HotkeyManager::X11(manager) => manager.update_combination(new_combination),
            // The hotkey page doesn't offer this under Wayland: the desktop
            // keeps the key it assigned. Just remember it as the suggestion.
            HotkeyManager::Portal(shortcut) => {
                x11::HotkeyManager::parse_hotkey(&new_combination)?;
                shortcut.combination = new_combination;
                Ok("Hotkey updated".to_string())
            }
        }
    }

    pub fn create_subscription(&self) -> Subscription<HotkeyEvent> {
        match self {
            HotkeyManager::X11(manager) => manager.create_subscription().map(HotkeyEvent::from),
            HotkeyManager::Portal(shortcut) if shortcut.enabled => {
                Subscription::run(portal::events)
            }
            HotkeyManager::Portal(_) => Subscription::none(),
        }
    }
}

mod portal {
    use super::{x11, HotkeyEvent};
    use ashpd::desktop::global_shortcuts::{BindShortcutsOptions, GlobalShortcuts, NewShortcut};
    use ashpd::desktop::CreateSessionOptions;
    use iced::futures::channel::mpsc::{self, UnboundedReceiver, UnboundedSender};
    use iced::futures::channel::oneshot;
    use iced::futures::{executor, future, stream, FutureExt, StreamExt};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    /// Who we tell the portal we are. Matches the macOS bundle identifier.
    const APP_ID: &str = "rs.clicker.clicker";
    const SHORTCUT_ID: &str = "start-stop";
    const SHORTCUT_DESCRIPTION: &str = "Start or stop clicking";

    /// Where events go: the live subscription's sender. Events sent while
    /// there's none (e.g. before the first subscription starts) wait in
    /// `pending`.
    static EVENT_SINK: Mutex<Sink> = Mutex::new(Sink {
        sender: None,
        pending: Vec::new(),
    });

    struct Sink {
        sender: Option<UnboundedSender<HotkeyEvent>>,
        pending: Vec<HotkeyEvent>,
    }

    fn send(event: HotkeyEvent) {
        let mut sink = EVENT_SINK.lock().unwrap();
        let unsent = match &sink.sender {
            Some(sender) => sender.unbounded_send(event).err().map(|e| e.into_inner()),
            None => Some(event),
        };
        if let Some(event) = unsent {
            sink.sender = None;
            sink.pending.push(event);
        }
    }

    /// The stream behind the hotkey subscription: points `EVENT_SINK` at itself.
    pub fn events() -> UnboundedReceiver<HotkeyEvent> {
        let (sender, receiver) = mpsc::unbounded();
        let mut sink = EVENT_SINK.lock().unwrap();
        for event in sink.pending.drain(..) {
            let _ = sender.unbounded_send(event);
        }
        sink.sender = Some(sender);
        receiver
    }

    pub struct Shortcut {
        pub enabled: bool,
        /// The key we suggest to the desktop.
        pub combination: String,
        /// The key the desktop assigned, once it has.
        assigned: Arc<Mutex<Option<String>>>,
        /// Dropping or sending on this ends the portal session.
        stop: Option<oneshot::Sender<()>>,
    }

    impl Shortcut {
        pub fn new(combination: String, enabled: bool) -> Self {
            let mut shortcut = Shortcut {
                enabled: false,
                combination,
                assigned: Arc::new(Mutex::new(None)),
                stop: None,
            };
            shortcut.set_enabled(enabled);
            shortcut
        }

        pub fn description(&self) -> String {
            self.assigned
                .lock()
                .unwrap()
                .clone()
                .unwrap_or_else(|| self.combination.clone())
        }

        pub fn set_enabled(&mut self, enabled: bool) -> String {
            self.enabled = enabled;
            self.stop = None;
            if enabled {
                let trigger = xdg_trigger(&self.combination);
                self.stop = Some(start(trigger, self.assigned.clone()));
                "Asking the desktop for the hotkey…".to_string()
            } else {
                "Hotkeys disabled".to_string()
            }
        }
    }

    /// Opens a portal session on its own thread and relays its events until
    /// the returned sender is used or dropped.
    fn start(trigger: Option<String>, assigned: Arc<Mutex<Option<String>>>) -> oneshot::Sender<()> {
        let (stop_sender, mut stop) = oneshot::channel();
        std::thread::spawn(move || {
            let result = executor::block_on(run(trigger, assigned, &mut stop));
            if let Err(e) = result {
                if let Ok(None) = stop.try_recv() {
                    send(HotkeyEvent::Bound(Err(format!(
                        "Couldn't set up the hotkey (needs GNOME 48+ or KDE Plasma): {}",
                        e
                    ))));
                }
            }
        });
        stop_sender
    }

    async fn run(
        trigger: Option<String>,
        assigned: Arc<Mutex<Option<String>>>,
        stop: &mut oneshot::Receiver<()>,
    ) -> ashpd::Result<()> {
        register_app().await;
        let portal = GlobalShortcuts::new().await?;
        let session = portal
            .create_session(CreateSessionOptions::default())
            .await?;
        let shortcut = NewShortcut::new(SHORTCUT_ID, SHORTCUT_DESCRIPTION)
            .preferred_trigger(trigger.as_deref());
        // The first time, the desktop shows a dialog here and waits for the user.
        let bound = portal
            .bind_shortcuts(&session, &[shortcut], None, BindShortcutsOptions::default())
            .await?
            .response();

        // Disabled (or the app closed) while the dialog was up.
        if !matches!(stop.try_recv(), Ok(None)) {
            let _ = session.close().await;
            return Ok(());
        }

        let description = bound.as_ref().ok().and_then(|bound| {
            bound
                .shortcuts()
                .iter()
                .find(|s| s.id() == SHORTCUT_ID)
                .map(|s| s.trigger_description().to_string())
                .filter(|d| !d.is_empty())
        });
        let Some(description) = description else {
            let _ = session.close().await;
            send(HotkeyEvent::Bound(Err(
                "No hotkey was assigned; turn hotkeys off and on to try again".to_string(),
            )));
            return Ok(());
        };
        *assigned.lock().unwrap() = Some(description.clone());
        send(HotkeyEvent::Bound(Ok(description)));

        let ours = |id: &str| id == SHORTCUT_ID;
        let pressed = portal
            .receive_activated()
            .await?
            .filter(move |a| future::ready(ours(a.shortcut_id())))
            .map(|_| HotkeyEvent::Pressed);
        let released = portal
            .receive_deactivated()
            .await?
            .filter(move |d| future::ready(ours(d.shortcut_id())))
            .map(|_| HotkeyEvent::Released);
        let mut events = stream::select(pressed, released).fuse();
        let mut stop = stop.fuse();
        loop {
            iced::futures::select! {
                event = events.next() => match event {
                    Some(event) => send(event),
                    None => break,
                },
                _ = stop => break,
            }
        }
        let _ = session.close().await;
        Ok(())
    }

    /// Tells the portal which app this is, so the desktop can remember its
    /// shortcut. Only needed (and only allowed) once per process; harmless to
    /// skip on desktops whose portal doesn't support it.
    async fn register_app() {
        static REGISTERED: AtomicBool = AtomicBool::new(false);
        if !REGISTERED.swap(true, Ordering::SeqCst) {
            if let Ok(app_id) = APP_ID.parse() {
                let _ = ashpd::register_host_app(app_id).await;
            }
        }
    }

    /// Converts our hotkey format ("Shift+F6") to the XDG shortcuts format
    /// ("SHIFT+F6") the portal takes as a suggestion. `None` if it has no
    /// equivalent; the desktop then asks the user to pick a key.
    pub fn xdg_trigger(combination: &str) -> Option<String> {
        use global_hotkey::hotkey::Modifiers;

        let hotkey = x11::HotkeyManager::parse_hotkey(combination).ok()?;
        let code = format!("{:?}", hotkey.key);
        let key = if let Some(letter) = code.strip_prefix("Key") {
            letter.to_lowercase()
        } else if let Some(digit) = code.strip_prefix("Digit") {
            digit.to_string()
        } else if let Some(digit) = code.strip_prefix("Numpad").filter(|d| d.len() == 1) {
            format!("KP_{}", digit)
        } else if code.starts_with('F') && code[1..].parse::<u8>().is_ok() {
            code.clone()
        } else {
            match code.as_str() {
                "Backslash" => "backslash",
                "Slash" => "slash",
                "Minus" => "minus",
                "Equal" => "equal",
                "BracketLeft" => "bracketleft",
                "BracketRight" => "bracketright",
                "Semicolon" => "semicolon",
                "Quote" => "apostrophe",
                "Backquote" => "grave",
                "Comma" => "comma",
                "Period" => "period",
                "Space" => "space",
                "Enter" => "Return",
                "Tab" => "Tab",
                "Escape" => "Escape",
                "Backspace" => "BackSpace",
                "Insert" => "Insert",
                "Delete" => "Delete",
                "Home" => "Home",
                "End" => "End",
                "PageUp" => "Page_Up",
                "PageDown" => "Page_Down",
                "ArrowUp" => "Up",
                "ArrowDown" => "Down",
                "ArrowLeft" => "Left",
                "ArrowRight" => "Right",
                "Pause" => "Pause",
                "ScrollLock" => "Scroll_Lock",
                "PrintScreen" => "Print",
                _ => return None,
            }
            .to_string()
        };

        let mut parts = Vec::new();
        for (modifier, name) in [
            (Modifiers::CONTROL, "CTRL"),
            (Modifiers::ALT, "ALT"),
            (Modifiers::SHIFT, "SHIFT"),
            (Modifiers::SUPER, "LOGO"),
            (Modifiers::META, "LOGO"),
        ] {
            if hotkey.mods.contains(modifier) && !parts.contains(&name) {
                parts.push(name);
            }
        }
        parts.push(&key);
        Some(parts.join("+"))
    }

    #[cfg(test)]
    mod tests {
        use super::xdg_trigger;

        #[test]
        fn converts_hotkeys_to_xdg_triggers() {
            assert_eq!(xdg_trigger("\\").as_deref(), Some("backslash"));
            assert_eq!(xdg_trigger("F6").as_deref(), Some("F6"));
            assert_eq!(xdg_trigger("Shift+KeyQ").as_deref(), Some("SHIFT+q"));
            assert_eq!(
                xdg_trigger("Control+Alt+Digit1").as_deref(),
                Some("CTRL+ALT+1")
            );
        }
    }
}
