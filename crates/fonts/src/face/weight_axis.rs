//! The weight axis of a variable font, and the weight a text is drawn at with it: 400, and 700 for bold, as far as the axis goes.
//! Every other axis stays where the font has it with nothing set.

use skrifa::{Font, Tag};

use super::{Face, contained};

/// The lightest weight class that is bold.
pub(crate) const BOLD_CLASS: u16 = 600;

/// The axis of weight, whose scale is that of the weight classes of the `OS/2` table.
const WEIGHT: Tag = Tag::new(b"wght");
/// Where the axis is set to for a text that is not bold, and for one that is.
const REGULAR: f32 = 400.0;
const BOLD: f32 = 700.0;
/// The lightest of the weight classes. An axis that ends below it counts on another scale: the older variable fonts of a Mac have the
/// regular weight at 1 and the others close to it.
const LIGHTEST: f32 = 100.0;

/// The ends of a font's weight axis.
#[derive(Clone, Copy, Debug)]
pub(crate) struct WeightAxis {
    least: f32,
    most: f32,
}

impl WeightAxis {
    /// The weight axis of `font`, if it has one on the scale of the weight classes.
    pub(crate) fn of_font(font: &Font) -> Option<WeightAxis> {
        let axis = font.axes().get_by_tag(WEIGHT)?;
        (axis.max_value() >= LIGHTEST).then(|| WeightAxis { least: axis.min_value(), most: axis.max_value() })
    }

    /// Where the axis is set to for a text that is `bold` or is not, held to its ends.
    pub(crate) fn setting(self, bold: bool) -> f32 {
        let asked = if bold { BOLD } else { REGULAR };
        asked.min(self.most).max(self.least)
    }

    /// Is a bold text drawn heavier than one that is not?
    pub(crate) fn has_bold(self) -> bool {
        self.setting(true) > self.setting(false)
    }

    /// The weight class of the face for a text that is `bold` or is not.
    pub(crate) fn class(self, bold: bool) -> u16 {
        class_of(self.setting(bold))
    }
}

impl Face {
    /// The face with its weight axis at `setting`: of the same bytes and with a number of its own ([`Face::id`]), so that what a renderer
    /// keeps of one weight is never taken for another.
    pub(crate) fn at_weight(&self, setting: f32) -> Option<Face> {
        contained(|| Face::from_font(self.0.bytes.clone(), self.0.index, self.font()?.clone(), Some(setting))).flatten()
    }

    /// The axis that is set for this face and the number it is set to, for a program that reads the font file itself ([`Face::data`]).
    /// `None` where the file with nothing set is the face: a font with no weight axis, or one that is at this weight by itself.
    pub fn axis_setting(&self) -> Option<([u8; 4], f32)> {
        let moved = self.font().is_some_and(|font| !font.normalized_coords().is_empty());
        self.0.setting.filter(|_| moved).map(|setting| (WEIGHT.to_be_bytes(), setting))
    }
}

/// `font` with its weight axis at `setting`.
pub(super) fn set_to(font: &Font, setting: f32) -> Font {
    font.instance_builder().variations([(WEIGHT, setting)]).build()
}

/// The weight class of a font whose axis is at `setting`.
pub(super) fn class_of(setting: f32) -> u16 {
    setting.clamp(1.0, 1000.0) as u16
}
