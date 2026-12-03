use crate::config::ClickerConfig;
use crate::timer::{PrecisionTimer, StatusUpdate};
use iced::Task;
use std::time::Duration;

#[derive(Debug, Clone)]
pub enum ClickerMessage {
    Started,
    ClickError(String),
    MouseMoved,
}

impl From<StatusUpdate> for ClickerMessage {
    fn from(update: StatusUpdate) -> Self {
        match update {
            StatusUpdate::Started => ClickerMessage::Started,
            StatusUpdate::Error(e) => ClickerMessage::ClickError(e),
            StatusUpdate::MouseMoved => ClickerMessage::MouseMoved,
        }
    }
}

/// A status message from a particular clicking session.
#[derive(Debug, Clone)]
pub struct ClickerEvent {
    session: u64,
    pub message: ClickerMessage,
}

pub struct Clicker {
    config: ClickerConfig,
    timer: PrecisionTimer,
    running: bool,
    /// Distinguishes sessions, so news from a stopped one is ignored.
    session: u64,
}

impl Clicker {
    pub fn new(config: ClickerConfig) -> Self {
        Self {
            config,
            timer: PrecisionTimer::new(),
            running: false,
            session: 0,
        }
    }

    /// Starts clicking after `start_delay`. The returned task delivers the
    /// session's status messages and finishes when the session ends.
    pub fn start(&mut self, start_delay: Duration) -> Task<ClickerEvent> {
        self.session += 1;
        self.running = true;
        let session = self.session;
        let updates = self.timer.start(self.config.clone(), start_delay);
        Task::run(updates, move |update| ClickerEvent {
            session,
            message: update.into(),
        })
    }

    pub fn stop(&mut self) {
        self.timer.stop();
        self.running = false;
    }

    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Whether `event` belongs to the session that's running now.
    pub fn is_current(&self, event: &ClickerEvent) -> bool {
        self.running && event.session == self.session
    }

    pub fn config(&self) -> &ClickerConfig {
        &self.config
    }

    pub fn config_mut(&mut self) -> &mut ClickerConfig {
        &mut self.config
    }
}
