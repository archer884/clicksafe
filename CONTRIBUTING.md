# Contributing to Clicker

Thank you for considering contributing to the Clicker autoclicker project! This guide will help you get started with development and contribution.

## Prerequisites

Before you begin development, ensure you have:

- Rust 1.85+ (install from [rustup.rs](https://rustup.rs/))
- On macOS: Xcode Command Line Tools
- Git for version control

## Getting Started

### Clone and Build
```bash
git clone https://github.com/MarshalX/clicker-rs.git
cd clicker-rs
cargo build --release
```

### Run the Application
```bash
cargo run
```

## Development

### Project Structure
```
src/
├── main.rs       # App state, messages, update logic, and page views
├── ui.rs         # Reusable widgets (nav rows, input rows, status line)
├── config.rs     # Settings, validation, and summaries; saved between runs
├── clicker.rs    # Starts/stops clicking sessions and relays their status
├── timer.rs      # The click thread: scheduling, stop handling, mouse-move check
├── hotkey.rs     # Global hotkey registration and event delivery
├── icons.rs      # Icon font glyphs
├── art.rs        # Draws the app and menu bar icons (a mouse) in code
├── tray.rs       # Menu bar / notification area icon (not on Linux)
└── constants.rs  # UI text, sizes, defaults, and limits
```

### Dependencies

- **iced**: Cross-platform GUI framework for the user interface
- **enigo**: Cross-platform mouse simulation and cursor position
- **global-hotkey**: Cross-platform global hotkey detection
- **abseil**: Saves settings to the platform's config directory
- **tray-icon**: Menu bar (macOS) and notification area (Windows) icon
- **rand**: Random number generation for jitter mode timing

### Icons

The app icon and menu bar icon are drawn by `src/art.rs`. The bundle's PNGs in
`assets/icons/` are generated from it; after changing the artwork, regenerate them:

```bash
cargo run --example render_icons
```

### Debugging the UI

iced's debug overlay (toggle with F12) is behind a feature flag so it stays out of
release builds:

```bash
cargo run --features debug
```

## Building for Different Platforms

### macOS

#### Regular Binary
```bash
# Intel-based Macs
cargo build --release --target x86_64-apple-darwin

# Apple Silicon Macs
cargo build --release --target aarch64-apple-darwin
```

#### macOS App Bundle
For a proper macOS app bundle:

```bash
# Install cargo-bundle (one-time setup)
cargo install cargo-bundle

# Build the app bundle
cargo bundle --release
```

The app bundle will be created in `target/release/bundle/osx/Clicker.app`

### Windows (Cross-compilation from macOS)
```bash
# Install cross-compilation toolchain (one-time setup)
brew install mingw-w64
rustup target add x86_64-pc-windows-gnu

# Build
cargo build --release --target x86_64-pc-windows-gnu
```

### Linux

#### AppImage
On Linux, build an AppImage with:

```bash
packaging/linux/appimage.sh
```

The result is `target/appimage/Clicker-x86_64.AppImage`. The script uses
`appimagetool` from your PATH or downloads it into `target/appimage/`. The AppImage
runs only on distros whose glibc is at least as new as the build machine's, so
release builds are made on Ubuntu 22.04 in CI.

#### Cross-compiling from macOS
```bash
# Install cross-compilation toolchain (one-time setup)
brew install SergioBenitez/osxct/x86_64-unknown-linux-gnu
rustup target add x86_64-unknown-linux-gnu

# Build (may fail due to GUI dependencies - recommended to build on Linux directly)
cargo build --release --target x86_64-unknown-linux-gnu
```

## Development Guidelines

### Code Style
- Follow standard Rust formatting using `cargo fmt`
- Run `cargo clippy` to catch common mistakes and improve code quality
- Write clear, descriptive commit messages
- Add comments for complex logic, especially in timing-critical sections

### Testing
- Test your changes on your target platform
- Verify that the GUI responds correctly to user input
- Test hotkey functionality across different scenarios
- Ensure click timing accuracy for both CPS and jitter modes

### Safety Considerations
- Maintain the 10ms minimum delay safety limit
- Ensure proper input validation for all user inputs
- Test accessibility permissions on macOS
- Verify that error handling works correctly

## Contributing Process

1. **Fork the repository** on GitHub
2. **Create a feature branch** from `main`:
   ```bash
   git checkout -b feature/your-feature-name
   ```
3. **Make your changes** following the guidelines above
4. **Test thoroughly** on your target platform
5. **Commit your changes** with clear, descriptive messages:
   ```bash
   git commit -m "Add: Brief description of your changes"
   ```
6. **Push to your fork**:
   ```bash
   git push origin feature/your-feature-name
   ```
7. **Open a Pull Request** with:
   - Clear description of changes
   - Screenshots if UI changes are involved
   - Testing information (platform tested, scenarios covered)

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
