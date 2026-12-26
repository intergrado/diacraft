//! The paint of a help page: a heading, a name a person types and a place they fill in.

use anstyle::{AnsiColor, Color, Style};

/// The paint of a help page.
pub struct Palette;

impl Palette {
    pub const HEADING: Style = Style::new().bold().fg_color(Some(Color::Ansi(AnsiColor::Green)));
    pub const LITERAL: Style = Style::new().bold().fg_color(Some(Color::Ansi(AnsiColor::Cyan)));
    pub const PLACEHOLDER: Style = Style::new().fg_color(Some(Color::Ansi(AnsiColor::Cyan)));
}
