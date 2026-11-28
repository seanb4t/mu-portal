//! The styles of the chrome: a style of the theme as a ratatui style, for a terminal with or
//! without 24-bit colors.

use mu_config::theme::{Color, Style};
use ratatui::style::{self, Modifier};

/// The ratatui color of `color`. With no 24-bit colors, a 24-bit color becomes the closest color
/// of the 256-color table.
#[must_use]
pub fn color(color: Color, truecolor: bool) -> style::Color {
    match color {
        Color::Default => style::Color::Reset,
        Color::Named(index) => NAMED
            .get(usize::from(index))
            .copied()
            .unwrap_or(style::Color::Reset),
        Color::Indexed(index) => style::Color::Indexed(index),
        Color::Rgb(red, green, blue) if truecolor => style::Color::Rgb(red, green, blue),
        Color::Rgb(red, green, blue) => style::Color::Indexed(
            anstyle_lossy::rgb_to_xterm(anstyle::RgbColor(red, green, blue)).index(),
        ),
    }
}

/// The ratatui color of each of the 16 colors, in the order of
/// [`mu_config::theme::COLOR_NAMES`].
const NAMED: [style::Color; 16] = [
    style::Color::Black,
    style::Color::Red,
    style::Color::Green,
    style::Color::Yellow,
    style::Color::Blue,
    style::Color::Magenta,
    style::Color::Cyan,
    style::Color::Gray,
    style::Color::DarkGray,
    style::Color::LightRed,
    style::Color::LightGreen,
    style::Color::LightYellow,
    style::Color::LightBlue,
    style::Color::LightMagenta,
    style::Color::LightCyan,
    style::Color::White,
];

/// The ratatui style of `theme`. A color that the style does not set is the color of the
/// terminal, and an attribute that it does not set is off.
#[must_use]
pub fn style(theme: &Style, truecolor: bool) -> style::Style {
    let mut out = style::Style::default()
        .fg(theme
            .fg
            .map_or(style::Color::Reset, |each| color(each, truecolor)))
        .bg(theme
            .bg
            .map_or(style::Color::Reset, |each| color(each, truecolor)));
    for (on, modifier) in [
        (theme.bold, Modifier::BOLD),
        (theme.dim, Modifier::DIM),
        (theme.italic, Modifier::ITALIC),
        (theme.underline, Modifier::UNDERLINED),
        (theme.reverse, Modifier::REVERSED),
    ] {
        if on == Some(true) {
            out = out.add_modifier(modifier);
        }
    }
    out
}
