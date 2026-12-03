use iced::widget::{button, checkbox, pick_list, row, text, text_input};
use iced::{Alignment, Color, Element, Length};

use crate::constants::*;
use crate::icons::{icon_text, Icon, ICON_SIZE_BUTTON, ICON_SIZE_SMALL};
use crate::Message;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatusType {
    Success,
    Error,
    Warning,
    Info,
}

#[derive(Debug, Clone)]
pub struct Status {
    pub kind: StatusType,
    pub text: String,
}

impl Status {
    pub fn new(kind: StatusType, text: impl Into<String>) -> Self {
        Self {
            kind,
            text: text.into(),
        }
    }
}

pub fn validation_indicator<'a>(is_valid: bool) -> Element<'a, Message> {
    row![
        icon_text(
            if is_valid { Icon::Valid } else { Icon::Invalid },
            ICON_SIZE_SMALL
        ),
        text(if is_valid {
            VALIDATION_VALID
        } else {
            VALIDATION_INVALID
        })
        .size(UI_VALIDATION_SIZE)
    ]
    .spacing(UI_SPACING_TINY)
    .width(Length::Fixed(UI_VALIDATION_WIDTH))
    .align_y(Alignment::Center)
    .into()
}

pub fn icon_button(
    icon: Icon,
    label: &str,
    message: Option<Message>,
) -> button::Button<'_, Message> {
    let content = row![icon_text(icon, ICON_SIZE_BUTTON), text(label)]
        .spacing(UI_SPACING_SMALL)
        .align_y(Alignment::Center);

    button(content).on_press_maybe(message)
}

pub fn input_row<'a>(
    label: &'a str,
    placeholder: &'a str,
    value: &'a str,
    on_change: fn(String) -> Message,
    is_valid: bool,
) -> Element<'a, Message> {
    row![
        text(label).width(Length::Fixed(UI_LABEL_WIDTH)),
        text_input(placeholder, value)
            .on_input(on_change)
            .width(Length::Fixed(UI_INPUT_WIDTH)),
        validation_indicator(is_valid)
    ]
    .spacing(UI_SPACING_SMALL)
    .align_y(Alignment::Center)
    .into()
}

pub fn dropdown_row<T>(
    label: &str,
    options: Vec<T>,
    selected: Option<T>,
    on_change: fn(T) -> Message,
) -> Element<'_, Message>
where
    T: std::fmt::Display + Clone + PartialEq + 'static,
{
    row![
        text(label).width(Length::Fixed(UI_LABEL_WIDTH)),
        pick_list(options, selected, on_change)
            .width(Length::Fixed(UI_INPUT_WIDTH + UI_VALIDATION_WIDTH))
    ]
    .spacing(UI_SPACING_SMALL)
    .align_y(Alignment::Center)
    .into()
}

/// A full-width row on the home page that opens a settings page and shows a
/// summary of what's set there.
pub fn nav_row<'a>(
    icon: Icon,
    label: &'a str,
    summary: String,
    summary_is_valid: bool,
    message: Message,
) -> Element<'a, Message> {
    let summary = text(summary).width(Length::Fill);
    let summary = if summary_is_valid {
        summary
    } else {
        summary.color(StatusType::Warning.color())
    };

    button(
        row![
            icon_text(icon, ICON_SIZE_BUTTON),
            text(label).width(Length::Fixed(UI_NAV_LABEL_WIDTH)),
            summary,
            text("›"),
        ]
        .spacing(UI_SPACING_SMALL)
        .align_y(Alignment::Center),
    )
    .width(Length::Fill)
    .style(|theme: &iced::Theme, status| {
        let palette = theme.extended_palette();
        button::Style {
            background: Some(
                match status {
                    button::Status::Hovered | button::Status::Pressed => {
                        palette.background.strong.color
                    }
                    _ => palette.background.weak.color,
                }
                .into(),
            ),
            text_color: palette.background.base.text,
            border: iced::Border::default().rounded(6),
            shadow: iced::Shadow::default(),
        }
    })
    .on_press(message)
    .into()
}

/// The title bar of a settings page, with a way back home.
pub fn page_header<'a>(icon: Icon, title: &'a str, back: Message) -> Element<'a, Message> {
    row![
        button(text(UI_BUTTON_BACK))
            .style(button::text)
            .on_press(back),
        icon_text(icon, ICON_SIZE_BUTTON),
        text(title).size(UI_TITLE_SIZE),
    ]
    .spacing(UI_SPACING_SMALL)
    .align_y(Alignment::Center)
    .into()
}

pub fn note(content: impl text::IntoFragment<'static>) -> Element<'static, Message> {
    text(content).size(UI_NOTE_SIZE).into()
}

impl StatusType {
    pub fn icon(self) -> Icon {
        match self {
            StatusType::Success => Icon::Success,
            StatusType::Error => Icon::Error,
            StatusType::Warning => Icon::Warning,
            StatusType::Info => Icon::Info,
        }
    }

    pub fn color(self) -> Color {
        let [r, g, b] = match self {
            StatusType::Success => COLOR_SUCCESS,
            StatusType::Error => COLOR_ERROR,
            StatusType::Warning => COLOR_WARNING,
            StatusType::Info => COLOR_INFO,
        };
        Color::from_rgb(r, g, b)
    }
}

pub fn status_line(status: &Status) -> Element<'_, Message> {
    let color = status.kind.color();
    row![
        icon_text(status.kind.icon(), ICON_SIZE_SMALL).color(color),
        text(&status.text).size(UI_VALIDATION_SIZE).color(color)
    ]
    .spacing(UI_SPACING_TINY)
    .align_y(Alignment::Center)
    .into()
}

pub fn styled_checkbox(
    label: &str,
    is_checked: bool,
    on_toggle: fn(bool) -> Message,
) -> checkbox::Checkbox<'_, Message> {
    checkbox(label, is_checked).on_toggle(on_toggle)
}
