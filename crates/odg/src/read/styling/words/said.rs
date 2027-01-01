//! What the attributes of a graphic style say of the words of a shape.

use super::{Fit, Height, Place};
use crate::read::values::names::Ns;

/// What the attributes of a graphic style, or of a chain of them, say of the words of a shape: each `None` where they say nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct WordsSaid {
    /// `fo:wrap-option`: whether the words of a custom shape break.
    pub breaks: Option<bool>,
    /// `draw:auto-grow-width`: whether a text box grows as wide as its words.
    pub grows_wide: Option<bool>,
    /// `draw:auto-grow-height`: whether a custom shape grows with its words.
    pub grows_high: Option<bool>,
    /// `draw:fit-to-contour`: whether the words of a shape that is no text frame wrap at its box.
    pub contour: Option<bool>,
    /// `draw:textarea-horizontal-align`.
    pub place: Option<Place>,
    /// `draw:textarea-vertical-align`.
    pub height: Option<Height>,
    /// `draw:fit-to-size`.
    pub fit: Option<Fit>,
    /// `fo:text-align`: whether it is `center`.
    pub centred: Option<bool>,
    /// Whether the lines of the words of the shape run down the height, which the shape's own style alone says.
    pub vertical: Option<bool>,
    /// `style:writing-mode` of the style's paragraph properties: whether it runs the lines down the height (the values).
    pub paragraph_mode: Option<bool>,
    /// The same of its graphic properties.
    pub graphic_mode: Option<bool>,
}

impl WordsSaid {
    /// Takes what the attribute `ns:local` of a style's graphic properties says. An attribute of something else, and a value the standard does not know, say nothing.
    pub(crate) fn take_graphic(&mut self, ns: Ns, local: &str, value: &str) {
        let flag = || match value {
            "true" => Some(true),
            "false" => Some(false),
            _ => None,
        };
        match (ns, local) {
            (Ns::Fo, "wrap-option") => {
                self.breaks = match value {
                    "wrap" => Some(true),
                    "no-wrap" => Some(false),
                    _ => self.breaks,
                }
            }
            (Ns::Draw, "auto-grow-width") => self.grows_wide = flag().or(self.grows_wide),
            (Ns::Draw, "auto-grow-height") => self.grows_high = flag().or(self.grows_high),
            (Ns::Draw, "fit-to-contour") => self.contour = flag().or(self.contour),
            (Ns::Draw, "textarea-horizontal-align") => self.place = Place::of(value).or(self.place),
            (Ns::Draw, "textarea-vertical-align") => self.height = Height::of(value).or(self.height),
            (Ns::Draw, "fit-to-size") => self.fit = Some(Fit::of(value)),
            (Ns::Style, "writing-mode") => self.graphic_mode = Some(is_vertical(value)),
            _ => {}
        }
    }

    /// Takes what the attribute `ns:local` of a style's paragraph properties says.
    pub(crate) fn take_paragraph(&mut self, ns: Ns, local: &str, value: &str) {
        match (ns, local) {
            (Ns::Fo, "text-align") => self.centred = Some(value == "center"),
            (Ns::Style, "writing-mode") => self.paragraph_mode = Some(is_vertical(value)),
            _ => {}
        }
    }

    /// What a style that says this gives with `above`, its parent's: its own word wherever it has one.
    pub(crate) fn over(self, above: WordsSaid) -> WordsSaid {
        WordsSaid {
            breaks: self.breaks.or(above.breaks),
            grows_wide: self.grows_wide.or(above.grows_wide),
            grows_high: self.grows_high.or(above.grows_high),
            contour: self.contour.or(above.contour),
            place: self.place.or(above.place),
            height: self.height.or(above.height),
            fit: self.fit.or(above.fit),
            centred: self.centred.or(above.centred),
            vertical: self.vertical.or(above.vertical),
            paragraph_mode: self.paragraph_mode.or(above.paragraph_mode),
            graphic_mode: self.graphic_mode.or(above.graphic_mode),
        }
    }

    /// Whether the words of a shape of which this is said, on its own style and on the sheets above it, are told the same once the sheets say `now` in place of `was`. What the shape's own style says
    /// stays, and it is known to say a thing where that is not what the sheets said. Whether words break is left out: a custom shape says that itself, and no other goes by it.
    pub(crate) fn stands_on(self, [was, now]: [WordsSaid; 2]) -> bool {
        fn stays<T: PartialEq>(said: T, was: T, now: T) -> bool {
            was == now || said != was
        }
        stays(self.grows_wide, was.grows_wide, now.grows_wide)
            && stays(self.grows_high, was.grows_high, now.grows_high)
            && stays(self.contour, was.contour, now.contour)
            && stays(self.place, was.place, now.place)
            && stays(self.fit, was.fit, now.fit)
            && stays(self.centred, was.centred, now.centred)
            && stays(self.vertical, was.vertical, now.vertical)
    }
}

/// Whether the lines of a text of the writing mode `mode` run down the height.
pub(crate) fn is_vertical(mode: &str) -> bool {
    matches!(mode, "tb-rl" | "tb" | "tb-lr" | "sideways-rl" | "sideways-lr")
}
