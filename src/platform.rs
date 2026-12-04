//! What the desktop lets the app do. Only Linux under Wayland is limited.

/// Whether this is a Linux Wayland session. Wayland doesn't let apps grab
/// global hotkeys or see the cursor outside their own windows.
pub fn is_wayland() -> bool {
    cfg!(target_os = "linux") && std::env::var_os("WAYLAND_DISPLAY").is_some()
}

/// Whether the app can see where the cursor is anywhere on screen, which
/// stop-on-mouse-move needs. Not under Wayland.
pub fn can_track_cursor() -> bool {
    !is_wayland()
}
