# Known issues

## 1. The Dock icon doesn't change while clicking (macOS)

The menu bar icon blinks while clicking, but the Dock icon stays the same. This
was never built, not broken: the original request was for the Dock icon to change
the way an older (now defunct) clicker's did, and the menu bar indicator was built
instead.

**How to do it:** AppKit lets a running app replace its Dock icon:

- `NSApplication::sharedApplication(mtm).setApplicationIconImage(Some(&image))`
  shows `image` in the Dock (and Cmd-Tab) for as long as the app runs.
- `setApplicationIconImage(None)` restores the bundle's icon. Call it when
  clicking stops.
- It must run on the main thread. `update` already does (see `Message::CreateTray`
  in `src/main.rs`), so it can sit next to `update_tray`, which already tracks
  running/stopped.

`objc2-app-kit` is already in the dependency tree (via enigo and tray-icon). Add
it as a direct macOS-only dependency with the `NSApplication` and `NSImage`
features, plus `objc2-foundation` with `NSData`.

**Artwork:** add an "active" variant to `src/art.rs`, e.g. `app_icon_active(size)`
with the left button lit brighter or a small glow or badge. To make the `NSImage`,
either:

- encode the RGBA to PNG at runtime (move `png` from a dev-dependency to a
  regular dependency) and use `NSImage::initWithData`, or
- render the active variant to `assets/icons/` with
  `examples/render_icons.rs` and embed it with `include_bytes!`.

Render at 512 or 1024 px; the Dock scales it.

**Decide:** whether the Dock icon should blink like the menu bar or just switch to
the active look while clicking. Blinking means redrawing the Dock tile every
500ms; a steady "active" icon is probably enough, since the menu bar already
blinks.

**Caveats:**
- Only the running app's Dock tile changes. Finder and Launchpad keep the bundle
  icon.
- With `cargo run` (no bundle), `setApplicationIconImage(None)` restores the
  generic executable icon, not ours. Consider setting the normal app icon
  explicitly at startup when unbundled.

## 2. Two clickers on one hotkey can't be detected

If another autoclicker (including an old copy of this app) registers the same
global hotkey, both start and stop together. On macOS both registrations succeed,
so this app can't tell. This is how stop-on-move appeared broken during testing:
the old upstream `Clicker.app` was also running on `\` and kept clicking.

**Possible mitigations:**
- Ship a default hotkey that's less likely to collide than `\`.
- Mention it in the README's troubleshooting section.

## 3. Still branded as upstream

The window title, `Cargo.toml` (`name = "clicker"`, authors, description), the
bundle name and identifier (`Clicker`, `rs.clicker.clicker`), and the README/
CONTRIBUTING links (`MarshalX/clicker-rs`, clicker.rs) all still point at the
upstream project. The settings folder already uses `clicksafe`. Upstream looks
inactive, so if this becomes its own project, rename these together. Changing the
bundle identifier makes macOS treat it as a new app, so Accessibility permission
will need granting again.

## 4. No menu bar icon on Linux

`tray-icon` needs GTK on Linux, and CI doesn't install it, so `src/tray.rs` does
nothing there. To support Linux, add `libgtk-3-dev` and
`libayatana-appindicator3-dev` to the CI Linux job and enable tray-icon's default
features for Linux.
