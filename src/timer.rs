use crate::config::{ClickButton, ClickType, ClickerConfig, DelayMode};
use crate::constants::*;
use enigo::{Button, Enigo, Mouse, Settings};
use iced::futures::channel::mpsc::{self as async_channel, UnboundedReceiver, UnboundedSender};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::thread;
use std::time::{Duration, Instant};

#[derive(Debug, Clone)]
pub enum StatusUpdate {
    /// The start delay (if any) has passed and clicking has begun.
    Started,
    Error(String),
    /// The cursor left its starting position, so clicking was stopped.
    MouseMoved,
}

/// Runs the click loop on a dedicated thread.
///
/// Each session's thread holds the receiving end of its own stop channel and
/// waits on it between clicks. Dropping the sender (via `stop`, a new
/// `start`, or dropping the timer) wakes the thread at once and ends it, and
/// a thread from an earlier session can never be revived by a later `start`.
#[derive(Default)]
pub struct PrecisionTimer {
    stop: Option<Sender<()>>,
}

impl PrecisionTimer {
    pub fn new() -> Self {
        Self::default()
    }

    /// Starts a session. The returned stream ends when the thread exits.
    pub fn start(
        &mut self,
        config: ClickerConfig,
        start_delay: Duration,
    ) -> UnboundedReceiver<StatusUpdate> {
        let (stop_tx, stop_rx) = mpsc::channel();
        let (status_tx, status_rx) = async_channel::unbounded();
        // Replacing the sender stops any previous session.
        self.stop = Some(stop_tx);

        thread::spawn(move || Self::timer_loop(config, start_delay, status_tx, stop_rx));

        status_rx
    }

    /// Stops the current session. Never blocks, and no click happens after
    /// this returns: the thread is woken immediately and checks for a stop
    /// right before every click.
    pub fn stop(&mut self) {
        self.stop = None;
    }

    fn timer_loop(
        config: ClickerConfig,
        start_delay: Duration,
        status: UnboundedSender<StatusUpdate>,
        stop: Receiver<()>,
    ) {
        let send = |update| {
            let _ = status.unbounded_send(update);
        };

        let mut enigo = match Enigo::new(&Settings::default()) {
            Ok(enigo) => enigo,
            Err(e) => {
                send(StatusUpdate::Error(format!("{}: {}", ERROR_ENIGO_INIT, e)));
                return;
            }
        };

        if !wait_until(Instant::now() + start_delay, &stop) {
            return;
        }

        // Where the cursor was when clicking started. If it wanders away from
        // here, the user has grabbed the mouse and we must stop clicking.
        // Under Wayland the cursor can't be seen, so stop-on-move is off there.
        let anchor = if config.stop_on_mouse_move && crate::platform::can_track_cursor() {
            match enigo.location() {
                Ok(position) => Some(position),
                Err(e) => {
                    // Fail safe: never click without the protection the user asked for.
                    send(StatusUpdate::Error(format!(
                        "{}: {}",
                        ERROR_MOUSE_LOCATION, e
                    )));
                    return;
                }
            }
        } else {
            None
        };
        let tolerance = config.mouse_move_tolerance_px as i32;

        send(StatusUpdate::Started);

        let mut rng = rand::rng();
        let cps_interval = Duration::from_nanos((1_000_000_000.0 / config.cps) as u64);
        let mut next_target_time = Instant::now();

        while wait_until(next_target_time, &stop) {
            if let Some(anchor) = anchor {
                match enigo.location() {
                    Ok(position) if moved_beyond_tolerance(anchor, position, tolerance) => {
                        send(StatusUpdate::MouseMoved);
                        return;
                    }
                    Ok(_) => {}
                    Err(e) => {
                        send(StatusUpdate::Error(format!(
                            "{}: {}",
                            ERROR_MOUSE_LOCATION, e
                        )));
                        return;
                    }
                }
            }

            if let Err(e) = Self::execute_click_with_enigo(&mut enigo, &config) {
                send(StatusUpdate::Error(e));
                return;
            }

            let delay = match config.delay_mode {
                DelayMode::Cps => cps_interval,
                DelayMode::Jitter => Duration::from_millis(rand::Rng::random_range(
                    &mut rng,
                    config.min_delay_ms..=config.max_delay_ms,
                )),
            };

            // Schedule against the previous target so timing doesn't drift, but
            // if we've fallen behind (a slow double/hold click, the system
            // sleeping) don't fire a burst of catch-up clicks.
            next_target_time = (next_target_time + delay).max(Instant::now());
        }
    }

    fn execute_click_with_enigo(enigo: &mut Enigo, config: &ClickerConfig) -> Result<(), String> {
        let mut click = |dir| {
            enigo
                .button(Self::get_enigo_button(&config.click_button), dir)
                .map_err(|e| format!("{}: {}", ERROR_CLICK_FAILED, e))
        };

        match config.click_type {
            ClickType::Single => {
                click(enigo::Direction::Click)?;
            }
            ClickType::Double => {
                click(enigo::Direction::Click)?;
                thread::sleep(Duration::from_millis(50));
                click(enigo::Direction::Click)?;
            }
            ClickType::Hold => {
                click(enigo::Direction::Press)?;
                thread::sleep(Duration::from_millis(100));
                click(enigo::Direction::Release)?;
            }
        }

        Ok(())
    }

    fn get_enigo_button(click_button: &ClickButton) -> Button {
        match click_button {
            ClickButton::Left => Button::Left,
            ClickButton::Right => Button::Right,
            ClickButton::Middle => Button::Middle,
        }
    }
}

/// Waits until `target`, or until the session is stopped. Returns false if
/// stopped. Wakes once, at the target, unless a stop arrives first.
///
/// Timer resolution varies by OS (~15ms on Windows); that's fine, since
/// clicks are scheduled against absolute targets and so never drift.
fn wait_until(target: Instant, stop: &Receiver<()>) -> bool {
    match stop.recv_timeout(target.saturating_duration_since(Instant::now())) {
        Err(RecvTimeoutError::Timeout) => true,
        Ok(()) | Err(RecvTimeoutError::Disconnected) => false,
    }
}

fn moved_beyond_tolerance((ax, ay): (i32, i32), (x, y): (i32, i32), tolerance: i32) -> bool {
    (x - ax).abs() > tolerance || (y - ay).abs() > tolerance
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn small_drift_is_tolerated() {
        assert!(!moved_beyond_tolerance((100, 100), (100, 100), 10));
        assert!(!moved_beyond_tolerance((100, 100), (110, 90), 10));
    }

    #[test]
    fn movement_past_tolerance_on_either_axis_counts() {
        assert!(moved_beyond_tolerance((100, 100), (111, 100), 10));
        assert!(moved_beyond_tolerance((100, 100), (100, 89), 10));
        assert!(moved_beyond_tolerance((100, 100), (900, 40), 10));
    }

    #[test]
    fn zero_tolerance_means_any_movement() {
        assert!(!moved_beyond_tolerance((5, 5), (5, 5), 0));
        assert!(moved_beyond_tolerance((5, 5), (6, 5), 0));
    }

    #[test]
    fn wait_until_wakes_immediately_on_stop() {
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        let start = Instant::now();
        thread::spawn(move || {
            thread::sleep(Duration::from_millis(20));
            drop(stop_tx);
        });
        assert!(!wait_until(start + Duration::from_secs(10), &stop_rx));
        assert!(start.elapsed() < Duration::from_millis(500));
    }

    #[test]
    fn wait_until_waits_for_target() {
        let (_stop_tx, stop_rx) = mpsc::channel::<()>();
        let target = Instant::now() + Duration::from_millis(20);
        assert!(wait_until(target, &stop_rx));
        assert!(Instant::now() >= target);
    }

    #[test]
    fn wait_until_checks_stop_even_when_already_due() {
        let (stop_tx, stop_rx) = mpsc::channel::<()>();
        drop(stop_tx);
        assert!(!wait_until(Instant::now(), &stop_rx));
    }
}
