# Clicker - Universal Autoclicker

A cross-platform autoclicker built with Rust, designed for any game or application. Built using the [Iced](https://github.com/iced-rs/iced) GUI framework and [Enigo](https://github.com/enigo-rs/enigo) for precise mouse emulation.

> ⚠️ Use this autoclicker responsibly and ethically. Many online games and services have rules against automation tools. Always check and comply with the terms of service and rules of any game or application before using automation software. This tool should only be used where explicitly permitted or in offline/local environments.

## Features

- 🖱️ **Fully functional mouse clicking** with Enigo integration
- 🎯 **Two delay modes**: CPS (Clicks Per Second) and Jitter (Random Delay)
   - **CPS Mode**: Set exact clicks per second (e.g., 2.5 CPS = 400ms constant delay)
   - **Jitter Mode**: Random delay between min/max values for unpredictable timing
- ⌨️ **Global hotkey support** with configurable keys
- 🛑 **Stop when mouse moves**: grab the mouse and clicking stops
- 🖱️ **Menu bar indicator** (macOS; notification area on Windows): a little mouse
  whose left button blinks while clicking
- 🌙 **Dark theme** for comfortable use in low-light environments
- 💻 Cross-platform support (Windows, macOS, Linux)

## Demo

<img alt="Demo of clicker.rs" src="https://github.com/MarshalX/clicker-rs/raw/main/.github/images/demo_dark.png" width="480">

## Delay Modes

The autoclicker supports two distinct delay modes to suit different use cases:

### 🎯 CPS Mode (Clicks Per Second)
- **Constant timing**: Provides consistent, predictable click intervals
- **Easy configuration**: Simply set the desired clicks per second (e.g., 11.5 CPS)
- **Automatic conversion**: CPS is automatically converted to milliseconds (1000ms ÷ CPS)
- **Use case**: Perfect for tasks requiring steady, uniform clicking

### 🎲 Jitter Mode (Random Delay)
- **Variable timing**: Random delay between each click within your specified range
- **Anti-detection**: Mimics human-like clicking patterns with unpredictable timing
- **Customizable range**: Set minimum and maximum delay values (e.g., 100ms - 500ms)
- **Use case**: Ideal for scenarios where you want to avoid detection patterns

## Installation

### Download Pre-built Releases

The easiest way to get started is to download a pre-built binary from the [GitHub Releases page](https://github.com/MarshalX/clicker-rs/releases). 

Available for:
- **macOS**: Universal binary and app bundle
- **Windows**: Executable binary
- **Linux**: AppImage (`chmod +x` it, then run it) and a plain binary

Simply download the appropriate file for your platform and run it directly.

## macOS Setup

### Accessibility Permissions
On macOS, the application requires accessibility permissions to simulate mouse clicks:

1. Run the application once
2. Go to **System Preferences** → **Security & Privacy** → **Privacy** → **Accessibility**
3. Click the lock icon and enter your password
4. Add **Clicker** to the list of allowed applications
5. Restart the application

### Security & Gatekeeper Issues

When running unsigned applications on macOS, you may encounter security warnings. Here are solutions for common issues:

#### "Application is Damaged and Can't Be Opened"

If you see this error message, it's usually due to macOS quarantine attributes. Fix it by running:
```bash
xattr -c /path/to/Clicker.app
```
For example:
```bash
xattr -c ./target/release/bundle/osx/Clicker.app
```

#### "Cannot Open Because Developer Cannot Be Verified"
For unsigned applications, macOS will show this warning on first launch:

1. **First attempt**: Try to open the app normally - you'll get the warning dialog
2. **Go to System Settings**: Open **System Settings** → **Privacy & Security**
3. **Find the blocked app**: Scroll down to the "Security" section where you'll see a message about the blocked application
4. **Click "Open Anyway"**: Click the **"Open Anyway"** button next to the app warning
5. **Confirm**: In the confirmation dialog, click **"Open"** to permanently allow the application

Alternative method:
1. **Right-click** the application in Finder
2. **Hold Option key** and select **"Open"** from the context menu
3. **Click "Open"** in the dialog to confirm

These steps only need to be done once.

## Usage

The main window shows the current status, the Start/Stop button, and one row per
group of settings with a summary of what's set. Click a row to open its page.

1. **Timing**: choose CPS mode (steady rate, up to 100 CPS) or Jitter mode (a random
   delay between a min and max, each at least 10ms).
2. **Clicking**: choose the mouse button and click type (single, double or hold).
3. **Hotkey**: set the global start/stop hotkey (default: `\`) and turn hotkeys on
   or off. Function keys (F1–F12), letters, and combinations such as `Ctrl+F6` work.
4. **Safety**: "Stop when mouse moves" (on by default) and its tolerance in pixels.

**Starting.** Press the hotkey with the cursor over your target, and clicking starts
immediately. If you use the Start button instead, clicking starts after 3 seconds so
you have time to move the cursor off the button and onto the target.

**Stopping.** Press the hotkey or Stop. With "Stop when mouse moves" on, just grab
the mouse: if the cursor moves more than the tolerance (default 10px) away from where
it was when clicking started, the clicker stops before its next click.

Settings changes take effect the next time clicking starts. Settings are saved
automatically and restored the next time you open the app. They're stored in
`settings.json` in a `clicksafe` folder in your config directory: `~/.config` on
macOS and Linux (or `$XDG_CONFIG_HOME` if set), `%APPDATA%` on Windows.

### Safety Features
- **Stop when mouse moves**: moving the mouse stops clicking, so a forgotten clicker
  can't click wherever you drag the cursor. If the cursor position can't be read, the
  clicker refuses to start rather than clicking unprotected.
- **10ms minimum delay**: at most 100 clicks per second. Faster than this outruns the
  frame rate of nearly anything you'd click on, and risks the target falling behind
  and still processing queued clicks after you stop.
- **No catch-up bursts**: if clicking falls behind (a slow hold click, the computer
  sleeping), missed clicks are skipped rather than fired all at once.
- **Immediate stop**: no click fires after you press Stop or the hotkey.
- **Input validation**: invalid settings are flagged, and Start is disabled until
  they're fixed.
- **Current cursor position**: clicks wherever your mouse is positioned.

## Contributing

We welcome contributions to the Clicker project! For detailed information on how to contribute, including development setup, building for different platforms, and project structure, please see [CONTRIBUTING.md](CONTRIBUTING.md).

## Legal Notice

This software is intended for educational purposes and legitimate automation needs. Users are responsible for ensuring their use complies with the terms of service of any games or applications they use this tool with. The developers are not responsible for any account bans, penalties, or violations resulting from the use of this software.

## License

This project is licensed under the MIT License — see the [LICENSE](LICENSE) file for details.
