//! The themes and UI shared by the examples in this recipe.

use std::io;

use detect_terminal::ColorSupport;
use ratatui::{
    crossterm::event,
    layout::Rect,
    style::{Color, Modifier, Style},
    text::{Line, Text},
    widgets::Paragraph,
    Frame,
};
use supports_color::ColorLevel;
use termprofile::{ProfileColor, TermProfile};

// ANCHOR: theme
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    pub title: Style,
    pub selected: Style,
    pub muted: Style,
}

impl Theme {
    pub const TRUE_COLOR: Self = Self {
        title: Style::new()
            .fg(Color::Rgb(235, 111, 60))
            .add_modifier(Modifier::BOLD),
        selected: Style::new()
            .fg(Color::Rgb(255, 255, 255))
            .bg(Color::Rgb(88, 70, 160)),
        muted: Style::new().fg(Color::Rgb(130, 130, 155)),
    };

    pub const ANSI_256: Self = Self {
        title: Style::new()
            .fg(Color::Indexed(209))
            .add_modifier(Modifier::BOLD),
        selected: Style::new().fg(Color::Indexed(231)).bg(Color::Indexed(61)),
        muted: Style::new().fg(Color::Indexed(103)),
    };

    pub const ANSI_16: Self = Self {
        title: Style::new().fg(Color::Red).add_modifier(Modifier::BOLD),
        selected: Style::new().fg(Color::Black).bg(Color::Magenta),
        muted: Style::new().add_modifier(Modifier::DIM),
    };

    pub const NO_COLOR: Self = Self {
        title: Style::new().add_modifier(Modifier::BOLD),
        selected: Style::new().add_modifier(Modifier::REVERSED),
        muted: Style::new().add_modifier(Modifier::DIM),
    };
}
// ANCHOR_END: theme

// ANCHOR: supports-color
impl From<Option<ColorLevel>> for Theme {
    fn from(level: Option<ColorLevel>) -> Self {
        match level {
            Some(level) if level.has_16m => Self::TRUE_COLOR,
            Some(level) if level.has_256 => Self::ANSI_256,
            Some(_) => Self::ANSI_16,
            // Color is off, for example because `NO_COLOR` is set.
            None => Self::NO_COLOR,
        }
    }
}
// ANCHOR_END: supports-color

// ANCHOR: detect-terminal
impl From<ColorSupport> for Theme {
    fn from(support: ColorSupport) -> Self {
        match support {
            ColorSupport::TrueColor => Self::TRUE_COLOR,
            ColorSupport::Ansi16 => Self::ANSI_16,
            // `Ansi256`, or `Unknown` when there wasn't enough evidence.
            _ => Self::ANSI_256,
        }
    }
}
// ANCHOR_END: detect-terminal

// ANCHOR: termprofile
impl From<TermProfile> for Theme {
    fn from(profile: TermProfile) -> Self {
        if profile <= TermProfile::NoColor {
            return Self::NO_COLOR;
        }
        let theme = Self::TRUE_COLOR;
        Self {
            title: profile.adapt_style(theme.title),
            selected: profile.adapt_style(theme.selected),
            muted: profile.adapt_style(theme.muted),
        }
    }
}
// ANCHOR_END: termprofile

// ANCHOR: override
pub fn selected_style(profile: TermProfile) -> Style {
    let background = ProfileColor::new(Color::Rgb(88, 70, 160), profile)
        .ansi_16(Color::Magenta)
        .adapt()
        .unwrap_or_default();
    profile
        .adapt_style(Theme::TRUE_COLOR.selected)
        .bg(background)
}
// ANCHOR_END: override

/// Shows the theme until a key is pressed.
pub fn run(theme: &Theme) -> io::Result<()> {
    ratatui::run(|terminal| loop {
        terminal.draw(|frame| render(frame, frame.area(), theme, "Menu"))?;
        if event::read()?.is_key_press() {
            return Ok(());
        }
    })
}

/// Renders a small menu that uses every style in the theme.
pub fn render(frame: &mut Frame, area: Rect, theme: &Theme, heading: &str) {
    let text = Text::from(vec![
        Line::styled(heading, theme.title),
        Line::raw("  Open      "),
        Line::styled("> Save      ", theme.selected),
        Line::raw("  Quit      "),
        Line::styled("Press any key", theme.muted),
    ]);
    frame.render_widget(Paragraph::new(text), area);
}
