mod art;
mod clicker;
mod config;
mod constants;
#[cfg(not(target_os = "linux"))]
mod hotkey;
// Linux needs another route to the hotkey under Wayland; under X11 it uses
// hotkey.rs like everywhere else.
#[cfg(target_os = "linux")]
#[path = "hotkey_linux.rs"]
mod hotkey;
mod icons;
mod platform;
mod timer;
mod tray;
mod ui;

use std::time::Duration;

use iced::widget::{column, container, row, text, vertical_space};
use iced::{window, Element, Length, Size, Subscription, Task};

use clicker::{Clicker, ClickerEvent, ClickerMessage};
use config::{
    is_valid_cps, is_valid_jitter_range, is_valid_tolerance, ClickButton, ClickType, ClickerConfig,
    DelayMode,
};
use constants::*;
use hotkey::{HotkeyEvent, HotkeyManager};
use icons::{Icon, ICONS_FONT};
use tray::Tray;
use ui::*;

fn main() -> iced::Result {
    iced::application(APP_TITLE, update, view)
        .subscription(subscription)
        .window(window::Settings {
            size: Size::new(UI_WINDOW_WIDTH, UI_WINDOW_HEIGHT),
            resizable: false,
            // Shown in the title bar and taskbar on Windows and Linux; macOS
            // uses the app bundle's icon instead.
            icon: window::icon::from_rgba(
                art::app_icon(WINDOW_ICON_SIZE),
                WINDOW_ICON_SIZE,
                WINDOW_ICON_SIZE,
            )
            .ok(),
            ..window::Settings::default()
        })
        .font(ICONS_FONT)
        .run_with(new)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    Home,
    Timing,
    Clicking,
    Hotkey,
    Safety,
}

/// What asked for clicking to start or stop.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trigger {
    /// The Start button: the cursor is on our window, so give the user time
    /// to move it onto the target.
    Button,
    /// The global hotkey: the cursor is presumably already on the target.
    Hotkey,
}

struct State {
    page: Page,
    cps_input: String,
    min_delay_input: String,
    max_delay_input: String,
    tolerance_input: String,
    hotkey_input: String,
    status: Status,
    clicker: Clicker,
    hotkey_manager: HotkeyManager,
    /// Where settings are saved; `None` if no settings folder is available.
    settings: Option<abseil::Provider>,
    /// The settings as last saved, to detect changes worth saving.
    saved_config: ClickerConfig,
    /// The menu bar icon, once created.
    tray: Option<Tray>,
    /// Whether the menu bar icon's left button is lit; toggles while clicking.
    blink_lit: bool,
}

/// Loads saved settings, falling back to defaults. Also returns a problem
/// worth telling the user about, if any.
fn load_settings() -> (Option<abseil::Provider>, ClickerConfig, Option<String>) {
    let provider = match abseil::Provider::builder(SETTINGS_APP_NAME)
        .use_config_dir()
        .with_filename(SETTINGS_FILENAME)
        .pretty()
        .build()
    {
        Ok(provider) => provider,
        Err(e) => {
            let problem = format!("Settings won't be saved: {}", e);
            return (None, ClickerConfig::default(), Some(problem));
        }
    };

    match provider.load_or_default::<ClickerConfig>() {
        Ok(config) => (Some(provider), config.sanitized(), None),
        Err(e) => {
            let problem = format!("Couldn't read saved settings, using defaults: {}", e);
            (Some(provider), ClickerConfig::default(), Some(problem))
        }
    }
}

fn new() -> (State, Task<Message>) {
    let (settings, config, load_problem) = load_settings();

    let hotkey_manager =
        HotkeyManager::with_config(config.hotkey_combination.clone(), config.hotkeys_enabled);

    let mut state = State {
        page: Page::Home,
        cps_input: config.cps.to_string(),
        min_delay_input: config.min_delay_ms.to_string(),
        max_delay_input: config.max_delay_ms.to_string(),
        tolerance_input: config.mouse_move_tolerance_px.to_string(),
        hotkey_input: config.hotkey_combination.clone(),
        status: Status::new(StatusType::Success, STATUS_READY),
        saved_config: config.clone(),
        clicker: Clicker::new(config),
        hotkey_manager,
        settings,
        tray: None,
        blink_lit: false,
    };
    state.status = match load_problem {
        Some(problem) => Status::new(StatusType::Warning, problem),
        None => ready_status(&state),
    };

    // The menu bar icon has to be created once the event loop is running.
    (state, Task::done(Message::CreateTray))
}

#[derive(Debug, Clone)]
pub enum Message {
    Navigate(Page),
    DelayModeChanged(DelayMode),
    CpsChanged(String),
    MinDelayChanged(String),
    MaxDelayChanged(String),
    StartStop(Trigger),
    Reset,
    Clicker(ClickerEvent),
    HotkeyChanged(String),
    HotkeyEnabledChanged(bool),
    HotkeyEvent(HotkeyEvent),
    ClickButtonChanged(ClickButton),
    ClickTypeChanged(ClickType),
    StopOnMouseMoveChanged(bool),
    ToleranceChanged(String),
    CreateTray,
    BlinkTick,
}

fn ready_status(state: &State) -> Status {
    let text = if state.hotkey_manager.is_enabled() {
        format!(
            "{} · press {} to start",
            STATUS_READY,
            state.hotkey_manager.get_combination()
        )
    } else {
        STATUS_READY.to_string()
    };
    Status::new(StatusType::Success, text)
}

fn running_status(state: &State) -> Status {
    Status::new(
        StatusType::Info,
        format!(
            "{} · {}",
            STATUS_RUNNING,
            state.clicker.config().timing_summary()
        ),
    )
}

/// Shows a settings change's outcome: the problem if the input was rejected,
/// otherwise back to "ready" (unless clicking, where the status says so).
fn report_input(state: &mut State, result: Result<(), String>) {
    match result {
        Err(e) => state.status = Status::new(StatusType::Warning, e),
        Ok(()) if !state.clicker.is_running() => state.status = ready_status(state),
        Ok(()) => {}
    }
}

fn apply_cps_input(state: &mut State) {
    let result = state
        .clicker
        .config_mut()
        .parse_cps_string(&state.cps_input);
    report_input(state, result);
}

fn apply_jitter_inputs(state: &mut State) {
    let result = state
        .clicker
        .config_mut()
        .parse_jitter_strings(&state.min_delay_input, &state.max_delay_input);
    report_input(state, result);
}

fn min_delay_input_valid(state: &State) -> bool {
    state
        .min_delay_input
        .trim()
        .parse::<u64>()
        .is_ok_and(|min| min >= MIN_INTERVAL_MS)
}

fn timing_input_valid(state: &State) -> bool {
    match state.clicker.config().delay_mode {
        DelayMode::Cps => state.cps_input.trim().parse().is_ok_and(is_valid_cps),
        DelayMode::Jitter => match (
            state.min_delay_input.trim().parse(),
            state.max_delay_input.trim().parse(),
        ) {
            (Ok(min), Ok(max)) => is_valid_jitter_range(min, max),
            _ => false,
        },
    }
}

fn tolerance_input_valid(state: &State) -> bool {
    state
        .tolerance_input
        .trim()
        .parse()
        .is_ok_and(is_valid_tolerance)
}

fn safety_input_valid(state: &State) -> bool {
    !platform::can_track_cursor()
        || !state.clicker.config().stop_on_mouse_move
        || tolerance_input_valid(state)
}

fn can_start(state: &State) -> bool {
    timing_input_valid(state) && safety_input_valid(state)
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    let task = handle_message(state, message);
    save_settings_if_changed(state);
    update_tray(state);
    task
}

/// Keeps the menu bar icon in step with the clicker: lit on alternate blink
/// ticks while clicking, plain otherwise.
fn update_tray(state: &mut State) {
    let running = state.clicker.is_running();
    if let Some(tray) = &mut state.tray {
        tray.show(running, running && state.blink_lit);
    }
}

fn blink_ticks() -> iced::futures::channel::mpsc::UnboundedReceiver<()> {
    tray::ticks(TRAY_BLINK_INTERVAL)
}

fn save_settings_if_changed(state: &mut State) {
    let Some(settings) = &state.settings else {
        return;
    };
    if *state.clicker.config() == state.saved_config {
        return;
    }
    match settings.store(state.clicker.config()) {
        Ok(()) => state.saved_config = state.clicker.config().clone(),
        Err(e) => {
            state.status = Status::new(
                StatusType::Warning,
                format!("Couldn't save settings: {}", e),
            )
        }
    }
}

fn handle_message(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::Navigate(page) => state.page = page,
        Message::DelayModeChanged(mode) => {
            state.clicker.config_mut().delay_mode = mode;
            match state.clicker.config().delay_mode {
                DelayMode::Cps => apply_cps_input(state),
                DelayMode::Jitter => apply_jitter_inputs(state),
            }
        }
        Message::CpsChanged(value) => {
            state.cps_input = value;
            apply_cps_input(state);
        }
        Message::MinDelayChanged(value) => {
            state.min_delay_input = value;
            apply_jitter_inputs(state);
        }
        Message::MaxDelayChanged(value) => {
            state.max_delay_input = value;
            apply_jitter_inputs(state);
        }
        Message::StartStop(trigger) => {
            if state.clicker.is_running() {
                state.clicker.stop();
                state.status = Status::new(StatusType::Success, STATUS_STOPPED);
            } else if !can_start(state) {
                state.status = Status::new(
                    StatusType::Warning,
                    "Fix the settings marked invalid before starting",
                );
            } else {
                let delay = match trigger {
                    Trigger::Button => BUTTON_START_DELAY,
                    Trigger::Hotkey => Duration::ZERO,
                };
                let clicker_events = state.clicker.start(delay).map(Message::Clicker);
                state.blink_lit = true;
                state.status = if delay.is_zero() {
                    running_status(state)
                } else {
                    Status::new(
                        StatusType::Info,
                        format!(
                            "Starting in {}s · move the cursor to your target",
                            delay.as_secs()
                        ),
                    )
                };
                return clicker_events;
            }
        }
        Message::Reset => {
            state.clicker.stop();
            state.status = Status::new(StatusType::Success, STATUS_RESET);
        }
        // News from a session that's already been stopped is stale.
        Message::Clicker(event) if !state.clicker.is_current(&event) => {}
        Message::Clicker(ClickerEvent {
            message: ClickerMessage::Started,
            ..
        }) => {
            state.status = running_status(state);
        }
        Message::Clicker(ClickerEvent {
            message: ClickerMessage::ClickError(error),
            ..
        }) => {
            state.clicker.stop();
            #[cfg(target_os = "macos")]
            let error = format!("{} ({})", error, ERROR_PERMISSION_HINT);
            state.status = Status::new(StatusType::Error, format!("Error: {}", error));
        }
        Message::Clicker(ClickerEvent {
            message: ClickerMessage::MouseMoved,
            ..
        }) => {
            state.clicker.stop();
            state.status = Status::new(StatusType::Warning, STATUS_STOPPED_MOUSE_MOVED);
        }
        Message::HotkeyChanged(value) => {
            state.hotkey_input = value;
            match state
                .hotkey_manager
                .update_combination(state.hotkey_input.trim().to_string())
            {
                Ok(msg) => {
                    state.clicker.config_mut().hotkey_combination =
                        state.hotkey_input.trim().to_string();
                    state.status = Status::new(StatusType::Success, msg);
                }
                Err(err) => state.status = Status::new(StatusType::Warning, err),
            }
        }
        Message::HotkeyEnabledChanged(enabled) => match state.hotkey_manager.set_enabled(enabled) {
            Ok(msg) => {
                state.clicker.config_mut().hotkeys_enabled = enabled;
                state.status = Status::new(StatusType::Success, msg);
            }
            Err(err) => state.status = Status::new(StatusType::Error, err),
        },
        Message::HotkeyEvent(HotkeyEvent::Pressed) => {
            return Task::done(Message::StartStop(Trigger::Hotkey));
        }
        Message::HotkeyEvent(HotkeyEvent::Released) => {}
        #[cfg(target_os = "linux")]
        Message::HotkeyEvent(HotkeyEvent::Bound(result)) => {
            state.status = match result {
                Ok(_) => ready_status(state),
                Err(e) => Status::new(StatusType::Warning, e),
            }
        }
        Message::ClickButtonChanged(button) => {
            state.clicker.config_mut().click_button = button;
        }
        Message::ClickTypeChanged(click_type) => {
            state.clicker.config_mut().click_type = click_type;
        }
        Message::StopOnMouseMoveChanged(enabled) => {
            // Like all settings, takes effect the next time clicking starts.
            state.clicker.config_mut().stop_on_mouse_move = enabled;
        }
        Message::CreateTray => match Tray::new() {
            Ok(tray) => state.tray = Some(tray),
            Err(e) => {
                state.status = Status::new(
                    StatusType::Warning,
                    format!("Couldn't create the menu bar icon: {}", e),
                )
            }
        },
        Message::BlinkTick => state.blink_lit = !state.blink_lit,
        Message::ToleranceChanged(value) => {
            state.tolerance_input = value;
            let result = state
                .clicker
                .config_mut()
                .parse_tolerance_string(&state.tolerance_input);
            report_input(state, result);
        }
    }
    Task::none()
}

fn subscription(state: &State) -> Subscription<Message> {
    let blink = if state.clicker.is_running() {
        Subscription::run(blink_ticks).map(|()| Message::BlinkTick)
    } else {
        Subscription::none()
    };
    Subscription::batch([
        state
            .hotkey_manager
            .create_subscription()
            .map(Message::HotkeyEvent),
        blink,
    ])
}

fn view(state: &State) -> Element<'_, Message> {
    let status = status_line(&state.status);
    let back = Message::Navigate(Page::Home);

    let content = match state.page {
        Page::Home => column![
            text(APP_TITLE).size(UI_TITLE_SIZE),
            status,
            column![
                nav_row(
                    Icon::Timer,
                    UI_PAGE_TIMING,
                    state.clicker.config().timing_summary(),
                    timing_input_valid(state),
                    Message::Navigate(Page::Timing),
                ),
                nav_row(
                    Icon::Click,
                    UI_PAGE_CLICKING,
                    state.clicker.config().clicking_summary(),
                    true,
                    Message::Navigate(Page::Clicking),
                ),
                nav_row(
                    Icon::Keyboard,
                    UI_PAGE_HOTKEY,
                    hotkey_summary(state),
                    true,
                    Message::Navigate(Page::Hotkey),
                ),
            ]
            // Stop-on-move can't see the cursor under Wayland, so it's hidden there.
            .push_maybe(platform::can_track_cursor().then(|| {
                nav_row(
                    Icon::Mouse,
                    UI_PAGE_SAFETY,
                    state.clicker.config().safety_summary(),
                    safety_input_valid(state),
                    Message::Navigate(Page::Safety),
                )
            }))
            .spacing(UI_SPACING_SMALL),
            // At the bottom, nearest the screen edge, so whether it's running
            // shows even when the window is mostly covered.
            vertical_space(),
            controls(state),
        ],
        Page::Timing => column![
            page_header(Icon::Timer, UI_PAGE_TIMING, back),
            status,
            timing_page(state),
        ],
        Page::Clicking => column![
            page_header(Icon::Click, UI_PAGE_CLICKING, back),
            status,
            column![
                dropdown_row(
                    UI_CLICK_BUTTON_LABEL,
                    ClickButton::all(),
                    Some(state.clicker.config().click_button.clone()),
                    Message::ClickButtonChanged,
                ),
                dropdown_row(
                    UI_CLICK_TYPE_LABEL,
                    ClickType::all(),
                    Some(state.clicker.config().click_type.clone()),
                    Message::ClickTypeChanged,
                ),
                note(UI_CLICKING_NOTE),
            ]
            .spacing(UI_SPACING_MEDIUM),
        ],
        Page::Hotkey => column![
            page_header(Icon::Keyboard, UI_PAGE_HOTKEY, back),
            status,
            column![
                hotkey_input(state),
                styled_checkbox(
                    UI_HOTKEY_ENABLED_LABEL,
                    state.hotkey_manager.is_enabled(),
                    Message::HotkeyEnabledChanged,
                ),
            ]
            .spacing(UI_SPACING_MEDIUM),
        ],
        Page::Safety => column![
            page_header(Icon::Mouse, UI_PAGE_SAFETY, back),
            status,
            column![
                styled_checkbox(
                    UI_STOP_ON_MOUSE_MOVE_LABEL,
                    state.clicker.config().stop_on_mouse_move,
                    Message::StopOnMouseMoveChanged,
                ),
                input_row(
                    UI_TOLERANCE_LABEL,
                    UI_TOLERANCE_PLACEHOLDER,
                    &state.tolerance_input,
                    Message::ToleranceChanged,
                    tolerance_input_valid(state),
                ),
                note(UI_SAFETY_NOTE),
            ]
            .spacing(UI_SPACING_MEDIUM),
        ],
    }
    .spacing(UI_SPACING_LARGE);

    container(content)
        .width(Length::Fill)
        .padding(UI_CONTAINER_PADDING)
        .into()
}

fn controls(state: &State) -> Element<'_, Message> {
    let running = state.clicker.is_running();
    let start_stop = icon_button(
        if running { Icon::Stop } else { Icon::Play },
        if running {
            UI_BUTTON_STOP
        } else {
            UI_BUTTON_START
        },
        (running || can_start(state)).then_some(Message::StartStop(Trigger::Button)),
    );

    row![
        start_stop,
        icon_button(Icon::Reset, UI_BUTTON_RESET, Some(Message::Reset))
    ]
    .spacing(UI_SPACING_MEDIUM)
    .into()
}

fn hotkey_summary(state: &State) -> String {
    if state.hotkey_manager.is_enabled() {
        state.hotkey_manager.get_combination().to_string()
    } else {
        "Disabled".to_string()
    }
}

fn hotkey_input(state: &State) -> Element<'_, Message> {
    #[cfg(target_os = "linux")]
    if state.hotkey_manager.desktop_assigned() {
        return note(format!(
            "Hotkey: {}. Under Wayland your desktop assigns the hotkey: it asks \
             the first time, then remembers it. Change it in your desktop's \
             keyboard settings.",
            state.hotkey_manager.get_combination()
        ));
    }
    input_row(
        UI_HOTKEY_LABEL,
        UI_HOTKEY_PLACEHOLDER,
        &state.hotkey_input,
        Message::HotkeyChanged,
        HotkeyManager::is_valid_hotkey(state.hotkey_input.trim()),
    )
}

fn timing_page(state: &State) -> Element<'_, Message> {
    let delay_mode = dropdown_row(
        UI_DELAY_MODE_LABEL,
        DelayMode::all(),
        Some(state.clicker.config().delay_mode.clone()),
        Message::DelayModeChanged,
    );

    let inputs = match state.clicker.config().delay_mode {
        DelayMode::Cps => column![input_row(
            UI_CPS_LABEL,
            UI_CPS_PLACEHOLDER,
            &state.cps_input,
            Message::CpsChanged,
            timing_input_valid(state),
        )],
        DelayMode::Jitter => column![
            input_row(
                UI_MIN_DELAY_LABEL,
                UI_MIN_DELAY_PLACEHOLDER,
                &state.min_delay_input,
                Message::MinDelayChanged,
                min_delay_input_valid(state),
            ),
            input_row(
                UI_MAX_DELAY_LABEL,
                UI_MAX_DELAY_PLACEHOLDER,
                &state.max_delay_input,
                Message::MaxDelayChanged,
                timing_input_valid(state),
            ),
        ]
        .spacing(UI_SPACING_SMALL),
    };

    column![
        delay_mode,
        inputs,
        note(format!(
            "At least {}ms between clicks (at most {} CPS).",
            MIN_INTERVAL_MS,
            config::max_cps()
        )),
    ]
    .spacing(UI_SPACING_MEDIUM)
    .into()
}
