use crate::constants::*;
use serde::{Deserialize, Serialize};

/// Everything the user can set. Saved between runs; fields missing from a
/// saved file (e.g. one written by an older version) take their defaults.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ClickerConfig {
    pub delay_mode: DelayMode,
    pub cps: f64,
    pub min_delay_ms: u64,
    pub max_delay_ms: u64,
    pub click_type: ClickType,
    pub click_button: ClickButton,
    pub hotkeys_enabled: bool,
    pub hotkey_combination: String,
    pub stop_on_mouse_move: bool,
    pub mouse_move_tolerance_px: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum DelayMode {
    Cps,
    Jitter,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClickType {
    Single,
    Double,
    Hold,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub enum ClickButton {
    Left,
    Right,
    Middle,
}

impl std::fmt::Display for DelayMode {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DelayMode::Cps => write!(f, "CPS (Clicks Per Second)"),
            DelayMode::Jitter => write!(f, "Jitter (Random Delay)"),
        }
    }
}

impl std::fmt::Display for ClickType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClickType::Single => write!(f, "Single Click"),
            ClickType::Double => write!(f, "Double Click"),
            ClickType::Hold => write!(f, "Hold"),
        }
    }
}

impl std::fmt::Display for ClickButton {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ClickButton::Left => write!(f, "Left"),
            ClickButton::Right => write!(f, "Right"),
            ClickButton::Middle => write!(f, "Middle"),
        }
    }
}

impl DelayMode {
    pub fn all() -> Vec<DelayMode> {
        vec![DelayMode::Cps, DelayMode::Jitter]
    }
}

impl ClickType {
    pub fn all() -> Vec<ClickType> {
        vec![ClickType::Single, ClickType::Double, ClickType::Hold]
    }
}

impl ClickButton {
    pub fn all() -> Vec<ClickButton> {
        vec![ClickButton::Left, ClickButton::Right, ClickButton::Middle]
    }
}

impl Default for ClickerConfig {
    fn default() -> Self {
        Self {
            delay_mode: DelayMode::Cps,
            cps: DEFAULT_CPS,
            min_delay_ms: DEFAULT_MIN_DELAY,
            max_delay_ms: DEFAULT_MAX_DELAY,
            click_type: ClickType::Single,
            click_button: ClickButton::Left,
            hotkeys_enabled: HOTKEY_ENABLED_DEFAULT,
            hotkey_combination: DEFAULT_HOTKEY.to_string(),
            stop_on_mouse_move: STOP_ON_MOUSE_MOVE_DEFAULT,
            mouse_move_tolerance_px: DEFAULT_MOUSE_MOVE_TOLERANCE_PX,
        }
    }
}

/// The highest CPS allowed by the minimum interval.
pub fn max_cps() -> f64 {
    1000.0 / MIN_INTERVAL_MS as f64
}

pub fn is_valid_cps(cps: f64) -> bool {
    cps > 0.0 && cps <= max_cps()
}

pub fn is_valid_jitter_range(min_delay: u64, max_delay: u64) -> bool {
    min_delay >= MIN_INTERVAL_MS && min_delay <= max_delay
}

pub fn is_valid_tolerance(tolerance: u32) -> bool {
    tolerance <= MAX_MOUSE_MOVE_TOLERANCE_PX
}

impl ClickerConfig {
    /// Replaces any out-of-range values (say, from a hand-edited settings
    /// file) with defaults.
    pub fn sanitized(mut self) -> Self {
        let defaults = Self::default();
        if !is_valid_cps(self.cps) {
            self.cps = defaults.cps;
        }
        if !is_valid_jitter_range(self.min_delay_ms, self.max_delay_ms) {
            self.min_delay_ms = defaults.min_delay_ms;
            self.max_delay_ms = defaults.max_delay_ms;
        }
        if !is_valid_tolerance(self.mouse_move_tolerance_px) {
            self.mouse_move_tolerance_px = defaults.mouse_move_tolerance_px;
        }
        self
    }

    pub fn parse_cps_string(&mut self, cps_str: &str) -> Result<(), String> {
        match cps_str.trim().parse::<f64>() {
            Ok(cps) if is_valid_cps(cps) => {
                self.cps = cps;
                Ok(())
            }
            Ok(_) => Err(format!("CPS must be above 0 and at most {}", max_cps())),
            Err(_) => Err(ERROR_INVALID_NUMBER.to_string()),
        }
    }

    pub fn parse_jitter_strings(&mut self, min_str: &str, max_str: &str) -> Result<(), String> {
        let (Ok(min_delay), Ok(max_delay)) =
            (min_str.trim().parse::<u64>(), max_str.trim().parse::<u64>())
        else {
            return Err(ERROR_INVALID_NUMBER.to_string());
        };
        if min_delay < MIN_INTERVAL_MS {
            return Err(format!("Delays must be at least {}ms", MIN_INTERVAL_MS));
        }
        if min_delay > max_delay {
            return Err("Min delay is greater than max delay".to_string());
        }
        self.min_delay_ms = min_delay;
        self.max_delay_ms = max_delay;
        Ok(())
    }

    pub fn parse_tolerance_string(&mut self, tolerance_str: &str) -> Result<(), String> {
        match tolerance_str.trim().parse::<u32>() {
            Ok(tolerance) if is_valid_tolerance(tolerance) => {
                self.mouse_move_tolerance_px = tolerance;
                Ok(())
            }
            Ok(_) => Err(format!(
                "Tolerance must be at most {}px",
                MAX_MOUSE_MOVE_TOLERANCE_PX
            )),
            Err(_) => Err(ERROR_INVALID_NUMBER.to_string()),
        }
    }

    /// One-line description of the timing, e.g. "11.0 CPS" or "60–110ms".
    pub fn timing_summary(&self) -> String {
        match self.delay_mode {
            DelayMode::Cps => format!("{:.1} CPS", self.cps),
            DelayMode::Jitter => format!("{}–{}ms random", self.min_delay_ms, self.max_delay_ms),
        }
    }

    pub fn clicking_summary(&self) -> String {
        format!("{} · {}", self.click_button, self.click_type)
    }

    pub fn safety_summary(&self) -> String {
        if self.stop_on_mouse_move {
            format!("Stop on move · ±{}px", self.mouse_move_tolerance_px)
        } else {
            "Off".to_string()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cps_is_capped_by_minimum_interval() {
        let mut config = ClickerConfig::default();
        assert!(config.parse_cps_string("100").is_ok());
        assert!(config.parse_cps_string("100.5").is_err());
        assert!(config.parse_cps_string("0").is_err());
        assert!(config.parse_cps_string("-3").is_err());
        assert!(config.parse_cps_string("abc").is_err());
        assert!(config.parse_cps_string(" 2.5 ").is_ok());
        assert_eq!(config.cps, 2.5);
    }

    #[test]
    fn jitter_range_respects_minimum_and_order() {
        let mut config = ClickerConfig::default();
        assert!(config.parse_jitter_strings("10", "10").is_ok());
        assert!(config.parse_jitter_strings("9", "100").is_err());
        assert!(config.parse_jitter_strings("200", "100").is_err());
        assert!(config.parse_jitter_strings("", "100").is_err());
        assert!(config.parse_jitter_strings("50", "80").is_ok());
        assert_eq!((config.min_delay_ms, config.max_delay_ms), (50, 80));
    }

    #[test]
    fn rejected_input_keeps_previous_value() {
        let mut config = ClickerConfig::default();
        config.parse_tolerance_string("25").unwrap();
        assert!(config.parse_tolerance_string("5000").is_err());
        assert!(config.parse_tolerance_string("-1").is_err());
        assert_eq!(config.mouse_move_tolerance_px, 25);
    }

    #[test]
    fn sanitized_replaces_only_invalid_values() {
        let config = ClickerConfig {
            cps: 5000.0,
            min_delay_ms: 1,
            max_delay_ms: 50,
            mouse_move_tolerance_px: 42,
            ..ClickerConfig::default()
        }
        .sanitized();
        let defaults = ClickerConfig::default();
        assert_eq!(config.cps, defaults.cps);
        assert_eq!(
            (config.min_delay_ms, config.max_delay_ms),
            (defaults.min_delay_ms, defaults.max_delay_ms)
        );
        assert_eq!(config.mouse_move_tolerance_px, 42);
    }

    #[test]
    fn partial_settings_fill_in_defaults() {
        let config: ClickerConfig =
            serde_json::from_str(r#"{ "cps": 20.0, "stop_on_mouse_move": false }"#).unwrap();
        assert_eq!(config.cps, 20.0);
        assert!(!config.stop_on_mouse_move);
        assert_eq!(config.hotkey_combination, DEFAULT_HOTKEY);
    }

    #[test]
    fn settings_roundtrip_through_abseil() {
        let dir = std::env::temp_dir().join(format!("clicksafe-test-{}", std::process::id()));
        let provider = abseil::Provider::builder("clicksafe-test")
            .with_path(&dir)
            .build()
            .unwrap();
        let config = ClickerConfig {
            delay_mode: DelayMode::Jitter,
            click_button: ClickButton::Right,
            mouse_move_tolerance_px: 25,
            ..ClickerConfig::default()
        };
        provider.store(&config).unwrap();
        let loaded: ClickerConfig = provider.load().unwrap();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(loaded, config);
    }

    #[test]
    fn summaries() {
        let mut config = ClickerConfig::default();
        assert_eq!(config.timing_summary(), "11.0 CPS");
        assert_eq!(config.clicking_summary(), "Left · Single Click");
        assert_eq!(config.safety_summary(), "Stop on move · ±10px");
        config.delay_mode = DelayMode::Jitter;
        config.stop_on_mouse_move = false;
        assert_eq!(config.timing_summary(), "60–110ms random");
        assert_eq!(config.safety_summary(), "Off");
    }
}
