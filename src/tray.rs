//! The menu bar (macOS) or notification area (Windows) icon: a mouse whose
//! left button blinks while clicking. Linux has no icon; there it's a no-op.

use crate::art;

/// Pixel size of the glyph. On macOS it's drawn at scale 2, i.e. 18pt.
const GLYPH_SIZE: u32 = 36;

#[cfg(any(target_os = "macos", target_os = "windows"))]
pub struct Tray {
    tray: tray_icon::TrayIcon,
    idle: tray_icon::Icon,
    lit: tray_icon::Icon,
    showing_lit: bool,
    showing_running: bool,
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
impl Tray {
    /// Creates the icon. On macOS this must happen on the main thread after
    /// the event loop has started, so call it from `update`, not at startup.
    pub fn new() -> Result<Self, String> {
        let idle = glyph(false)?;
        let lit = glyph(true)?;
        let builder = tray_icon::TrayIconBuilder::new().with_tooltip(tooltip(false));
        #[cfg(target_os = "macos")]
        let builder = builder.with_icon_templated(idle.clone());
        #[cfg(not(target_os = "macos"))]
        let builder = builder.with_icon(idle.clone());
        let tray = builder.build().map_err(|e| e.to_string())?;
        Ok(Self {
            tray,
            idle,
            lit,
            showing_lit: false,
            showing_running: false,
        })
    }

    /// Shows whether clicking is running (in the tooltip) and whether the
    /// left button is lit. Only touches the system when something changed.
    pub fn show(&mut self, running: bool, lit: bool) {
        if running != self.showing_running {
            let _ = self.tray.set_tooltip(Some(tooltip(running)));
            self.showing_running = running;
        }
        if lit != self.showing_lit {
            let icon = if lit { &self.lit } else { &self.idle }.clone();
            #[cfg(target_os = "macos")]
            let _ = self.tray.set_icon_templated(Some(icon));
            #[cfg(not(target_os = "macos"))]
            let _ = self.tray.set_icon(Some(icon));
            self.showing_lit = lit;
        }
    }
}

#[cfg(any(target_os = "macos", target_os = "windows"))]
fn tooltip(running: bool) -> String {
    use crate::constants::{APP_TITLE, STATUS_READY, STATUS_RUNNING};
    let status = if running {
        STATUS_RUNNING
    } else {
        STATUS_READY
    };
    format!("{} · {}", APP_TITLE, status)
}

#[cfg(target_os = "macos")]
fn glyph(lit: bool) -> Result<tray_icon::Icon, String> {
    // Template images use only alpha, so the colour doesn't matter.
    let rgba = art::tray_glyph(GLYPH_SIZE, [0, 0, 0], lit);
    tray_icon::Icon::from_rgba_with_scale(rgba, GLYPH_SIZE, GLYPH_SIZE, 2.0)
        .map_err(|e| e.to_string())
}

#[cfg(target_os = "windows")]
fn glyph(lit: bool) -> Result<tray_icon::Icon, String> {
    // The Windows taskbar is dark by default.
    let rgba = art::tray_glyph(GLYPH_SIZE, [255, 255, 255], lit);
    tray_icon::Icon::from_rgba(rgba, GLYPH_SIZE, GLYPH_SIZE).map_err(|e| e.to_string())
}

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
pub struct Tray;

#[cfg(not(any(target_os = "macos", target_os = "windows")))]
impl Tray {
    pub fn new() -> Result<Self, String> {
        let _ = (art::tray_glyph, GLYPH_SIZE);
        Ok(Tray)
    }

    pub fn show(&mut self, _running: bool, _lit: bool) {}
}

/// Ticks every `interval` for as long as the returned stream is alive, from a
/// plain thread (the app has no async timer). The thread exits on the first
/// tick after the stream is dropped.
pub fn ticks(interval: std::time::Duration) -> iced::futures::channel::mpsc::UnboundedReceiver<()> {
    let (sender, receiver) = iced::futures::channel::mpsc::unbounded();
    std::thread::spawn(move || loop {
        std::thread::sleep(interval);
        if sender.unbounded_send(()).is_err() {
            break;
        }
    });
    receiver
}
