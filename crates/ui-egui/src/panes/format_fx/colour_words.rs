//! The colour boxes of the Format Shape pane: the parameter each one sends and the words a screen reader says for it.

use diacraft_engine::formatting::GradientTarget;
use diacraft_i18n::tl;

/// A colour box of the pane. A new box is a new case here, and does not compile without its parameter and its words.
#[derive(Clone, Copy, Debug)]
pub(in crate::panes) enum ColourBox {
    Fill,
    Line,
    PatternForeground,
    PatternBackground,
    /// The colour of a stop of the fill's or the line's gradient, the stops counted from 0.
    GradientStop(GradientTarget, usize),
    Shadow,
    Glow,
    Depth,
    Contour,
}

impl ColourBox {
    /// The parameter of its command that the box's palette sends.
    pub(super) const fn key(self) -> &'static str {
        match self {
            ColourBox::Fill | ColourBox::PatternForeground => "fill",
            ColourBox::Line => "line",
            ColourBox::PatternBackground => "fill_background",
            ColourBox::GradientStop(GradientTarget::Fill, _) => "stop_color",
            ColourBox::GradientStop(GradientTarget::Line, _) => "line_stop_color",
            ColourBox::Shadow => "shadow_color",
            ColourBox::Glow => "glow_colour",
            ColourBox::Depth => "depth_colour",
            ColourBox::Contour => "contour_colour",
        }
    }

    /// What a screen reader calls the box: what it is the colour of, said once.
    pub(super) fn words(self) -> String {
        match self {
            ColourBox::Fill => tl!("Fill color").to_owned(),
            ColourBox::Line => tl!("Line color").to_owned(),
            // i18n: The colour of the marks of a pattern.
            ColourBox::PatternForeground => tl!("Pattern foreground").to_owned(),
            // i18n: The colour between the marks of a pattern.
            ColourBox::PatternBackground => tl!("Pattern background").to_owned(),
            ColourBox::GradientStop(target, stop) => {
                let words = match target {
                    // i18n: The colour of one stop of the fill's gradient. {n} is the stop's number.
                    GradientTarget::Fill => tl!("Color of gradient stop {n}"),
                    // i18n: The colour of one stop of the line's gradient. {n} is the stop's number.
                    GradientTarget::Line => tl!("Color of line gradient stop {n}"),
                };
                words.replace("{n}", &stop.saturating_add(1).to_string())
            }
            ColourBox::Shadow => tl!("Shadow color").to_owned(),
            ColourBox::Glow => tl!("Glow color").to_owned(),
            // i18n: The colour of the sides of a shape drawn in three dimensions.
            ColourBox::Depth => tl!("Depth color").to_owned(),
            // i18n: The colour of the outline drawn around the edge of a shape in three dimensions.
            ColourBox::Contour => tl!("Contour color").to_owned(),
        }
    }
}
