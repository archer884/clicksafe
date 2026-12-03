use std::time::Duration;

pub const APP_TITLE: &str = "Clicker";

pub const STATUS_READY: &str = "Ready";
pub const STATUS_RUNNING: &str = "Clicking";
pub const STATUS_STOPPED: &str = "Stopped";
pub const STATUS_RESET: &str = "Reset complete";
pub const STATUS_STOPPED_MOUSE_MOVED: &str = "Stopped: mouse moved";
pub const STATUS_HOTKEY_REGISTERED: &str = "Hotkey registered";
pub const STATUS_HOTKEY_FAILED: &str = "Failed to register hotkey";

pub const ERROR_INVALID_NUMBER: &str = "Not a valid number";
pub const ERROR_CLICK_FAILED: &str = "Failed to click";
pub const ERROR_ENIGO_INIT: &str = "Failed to initialize Enigo";
pub const ERROR_MOUSE_LOCATION: &str = "Failed to read mouse position";
pub const ERROR_HOTKEY_PARSE: &str = "Invalid hotkey format";
pub const ERROR_HOTKEY_REGISTER: &str = "Failed to register hotkey";
#[cfg(target_os = "macos")]
pub const ERROR_PERMISSION_HINT: &str = "check Accessibility permissions";

pub const VALIDATION_VALID: &str = "Valid";
pub const VALIDATION_INVALID: &str = "Invalid";

pub const FONT_SIZE_TITLE: u16 = 24;
pub const FONT_SIZE_SMALL: u16 = 12;

pub const UI_TITLE_SIZE: u16 = FONT_SIZE_TITLE;
pub const UI_NOTE_SIZE: u16 = FONT_SIZE_SMALL;
pub const UI_VALIDATION_SIZE: u16 = FONT_SIZE_SMALL;

pub const UI_SPACING_LARGE: u16 = 20; // Major sections
pub const UI_SPACING_MEDIUM: u16 = 15; // Between form groups
pub const UI_SPACING_SMALL: u16 = 8; // Within form elements
pub const UI_SPACING_TINY: u16 = 5; // Icon-text spacing

pub const UI_WINDOW_WIDTH: f32 = 400.0;
pub const UI_WINDOW_HEIGHT: f32 = 360.0;
pub const UI_INPUT_WIDTH: f32 = 100.0;
pub const UI_LABEL_WIDTH: f32 = 140.0;
pub const UI_VALIDATION_WIDTH: f32 = 80.0;
pub const UI_NAV_LABEL_WIDTH: f32 = 90.0;
pub const UI_CONTAINER_PADDING: u16 = 20;
pub const WINDOW_ICON_SIZE: u32 = 64;

/// How fast the menu bar icon's left button blinks while clicking.
pub const TRAY_BLINK_INTERVAL: Duration = Duration::from_millis(500);

pub const UI_BUTTON_START: &str = "Start";
pub const UI_BUTTON_STOP: &str = "Stop";
pub const UI_BUTTON_RESET: &str = "Reset";
pub const UI_BUTTON_BACK: &str = "‹ Back";

pub const UI_PAGE_TIMING: &str = "Timing";
pub const UI_PAGE_CLICKING: &str = "Clicking";
pub const UI_PAGE_HOTKEY: &str = "Hotkey";
pub const UI_PAGE_SAFETY: &str = "Safety";

pub const UI_DELAY_MODE_LABEL: &str = "Delay Mode:";
pub const UI_CPS_LABEL: &str = "CPS:";
pub const UI_MIN_DELAY_LABEL: &str = "Min Delay (ms):";
pub const UI_MAX_DELAY_LABEL: &str = "Max Delay (ms):";
pub const UI_CLICK_BUTTON_LABEL: &str = "Mouse Button:";
pub const UI_CLICK_TYPE_LABEL: &str = "Click Type:";
pub const UI_HOTKEY_LABEL: &str = "Start/Stop Hotkey:";
pub const UI_HOTKEY_ENABLED_LABEL: &str = "Enable Hotkeys";
pub const UI_STOP_ON_MOUSE_MOVE_LABEL: &str = "Stop when mouse moves";
pub const UI_TOLERANCE_LABEL: &str = "Tolerance (px):";

pub const UI_CPS_PLACEHOLDER: &str = "11.0";
pub const UI_MIN_DELAY_PLACEHOLDER: &str = "60";
pub const UI_MAX_DELAY_PLACEHOLDER: &str = "110";
pub const UI_HOTKEY_PLACEHOLDER: &str = "e.g. F6";
pub const UI_TOLERANCE_PLACEHOLDER: &str = "10";

pub const UI_CLICKING_NOTE: &str =
    "Double clicks take 50ms and holds take 100ms, so at high rates they cap \
     how fast clicks can actually happen.";
pub const UI_SAFETY_NOTE: &str =
    "Clicking stops if the cursor moves more than this far from where it was \
     when clicking began. Starting with the Start button waits a few seconds \
     first, so you can move the cursor onto your target.";

pub const DEFAULT_CPS: f64 = 11.0;
pub const DEFAULT_MIN_DELAY: u64 = 60;
pub const DEFAULT_MAX_DELAY: u64 = 110;
pub const DEFAULT_HOTKEY: &str = "\\";
pub const HOTKEY_ENABLED_DEFAULT: bool = true;
pub const STOP_ON_MOUSE_MOVE_DEFAULT: bool = true;

/// No click may follow the previous one by less than this. Faster than this
/// outruns the frame rate of nearly anything you would click on, and risks the
/// target falling behind and still processing queued clicks after you stop.
pub const MIN_INTERVAL_MS: u64 = 10;

/// How far (in pixels, on either axis) the cursor may drift from where it was
/// when clicking started before "stop when mouse moves" kicks in.
pub const DEFAULT_MOUSE_MOVE_TOLERANCE_PX: u32 = 10;
pub const MAX_MOUSE_MOVE_TOLERANCE_PX: u32 = 1000;

/// When started from the Start button, how long to wait before clicking so the
/// user can move the cursor off the button and onto the target.
pub const BUTTON_START_DELAY: Duration = Duration::from_secs(3);

/// Name of the per-user settings folder, and the file in it.
pub const SETTINGS_APP_NAME: &str = "clicksafe";
pub const SETTINGS_FILENAME: &str = "settings.json";

pub const COLOR_SUCCESS: [f32; 3] = [0.0, 0.8, 0.0]; // Green
pub const COLOR_ERROR: [f32; 3] = [0.9, 0.2, 0.2]; // Red
pub const COLOR_WARNING: [f32; 3] = [0.9, 0.7, 0.0]; // Yellow/Orange
pub const COLOR_INFO: [f32; 3] = [0.2, 0.6, 0.9]; // Blue
