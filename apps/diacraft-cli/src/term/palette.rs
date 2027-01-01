//! The paint of a failure's first word; the paint of the help page is `diacraft_usage::Palette`.

use anstyle::{AnsiColor, Color, Style};

/// The paint of a failure's first word.
pub struct Palette;

impl Palette {
    pub const ERROR: Style = Style::new().bold().fg_color(Some(Color::Ansi(AnsiColor::Red)));
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft-cli/src/term/palette/tests.rs"]
mod tests;
