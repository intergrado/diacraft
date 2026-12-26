//! How a report looks on paper: the sizes, the colours, the faces and the room for text.

use diacraft_fonts::{FontDb, FontStyle};
use diacraft_report::Style as Marks;
use diacraft_text::{CharFormat, Rgba, style};
use kurbo::{Rect, Size};

use super::breaks::Rooms;
use super::prose_options::ProseOptions;

/// The colour of text: near black.
const TEXT: Rgba = Rgba::rgb(0x1b, 0x1b, 0x1b);
/// The colour of text that stands back: the subtitle, a quotation, a caption, the line at the foot.
const MUTED: Rgba = Rgba::rgb(0x4a, 0x4a, 0x4a);
/// The colour of a link, which is underlined too, so that its colour is not the only sign.
const LINK: Rgba = Rgba::rgb(0x0b, 0x57, 0xd0);
/// The colour of the lines of a table and of a line across the sheet.
pub(super) const LINE: Rgba = Rgba::rgb(0xc8, 0xc8, 0xc8);
/// What lies behind a head of a table and behind code.
pub(super) const SHADE: Rgba = Rgba::rgb(0xf1, 0xf1, 0xf1);

/// The room kept under the text for the line at the foot, whatever the margin, in inches.
const FOOT_ROOM: f64 = 0.5;

/// The name that asks the font database for its face whose letters share one width.
const FIXED_WIDTH: &str = "monospace";

/// Code letters against the text round them: a face of one width looks larger than its size.
const CODE_SIZE: f64 = 0.9;

/// The bits of a character's style that make letters of complex scripts bold and italic, beside those of the other letters.
const COMPLEX_BOLD: u8 = 16;
const COMPLEX_ITALIC: u8 = 32;

/// The thousandths of a point in an inch.
const UNITS_PER_INCH: f64 = 72_000.0;

/// How a report looks on its paper.
pub(super) struct Style<'a> {
    /// The faces the text is laid out in.
    pub(super) db: &'a FontDb,
    /// The size of an upright sheet, in inches.
    paper: Size,
    margin: f64,
    /// The family of the text.
    text: String,
    /// The family of code.
    code: String,
    /// The language of the text.
    lang: String,
}

/// What a text is set as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Title,
    Subtitle,
    /// A heading of this level.
    Heading(u8),
    Body,
    /// The name of a column, of a row or of a line under the title.
    Head,
    Quote,
    Code,
    Caption,
    Foot,
}

/// A sheet of paper and the room for text on it, in inches from its top left corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Area {
    pub(super) paper: Size,
    pub(super) text: Rect,
}

/// The size and the height of a line in thousandths of a point, whether the letters are bold, and their colour.
struct Look {
    size: u32,
    line: u32,
    bold: bool,
    color: Rgba,
}

impl<'a> Style<'a> {
    /// The look of a report on the paper of `options`, in the faces of `db`: its default family for text, and the one it answers for a face of one width for code.
    pub(super) fn of(db: &'a FontDb, options: &ProseOptions) -> Style<'a> {
        let family = |name: &str| db.resolve(name, FontStyle::default()).face.family().to_owned();
        let (width, height) = options.size();
        Style {
            db,
            paper: Size::new(width, height),
            margin: options.kept_margin(),
            text: family(""),
            code: family(FIXED_WIDTH),
            lang: CharFormat::default().lang,
        }
    }

    /// The same look for text in the language `lang`.
    pub(super) fn in_language(self, lang: Option<&str>) -> Style<'a> {
        match lang {
            Some(lang) => Style { lang: lang.to_owned(), ..self },
            None => self,
        }
    }

    /// The paper and the room for text of an upright sheet, or of one turned on its side.
    pub(super) fn area(&self, turned: bool) -> Area {
        let paper = if turned { Size::new(self.paper.height, self.paper.width) } else { self.paper };
        let text = Rect::new(self.margin, self.margin, paper.width - self.margin, paper.height - self.margin.max(FOOT_ROOM));
        Area { paper, text }
    }

    /// The heights for text on the two kinds of sheet.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a paper of A4 or Letter with its margin leaves at most 842,000 thousandths of a point"
    )]
    pub(super) fn rooms(&self) -> Rooms {
        let height = |turned: bool| (self.area(turned).text.height() * UNITS_PER_INCH).floor() as u32;
        Rooms { upright: height(false), turned: height(true) }
    }

    /// How far down its sheet a place is that is `y` under the head of the room for text, in inches from the top of the paper.
    pub(super) fn down(&self, turned: bool, y: u32) -> f64 {
        self.area(turned).text.y0 + inches(y)
    }

    /// The letters of a run with the marks `marks` in a text set as `role`.
    pub(super) fn letters(&self, role: Role, marks: Marks, link: bool) -> CharFormat {
        let look = look(role);
        let code = marks.code || role == Role::Code;
        let mut bits = if link { style::UNDERLINE } else { 0 };
        if look.bold || marks.bold {
            bits |= style::BOLD | COMPLEX_BOLD;
        }
        if marks.italic {
            bits |= style::ITALIC | COMPLEX_ITALIC;
        }
        CharFormat {
            font: if code { self.code.clone() } else { self.text.clone() },
            size: inches(look.size) * if code { CODE_SIZE } else { 1.0 },
            style: bits,
            color: if link { LINK } else { look.color },
            strikethrough: marks.strike,
            lang: self.lang.clone(),
            ..CharFormat::default()
        }
    }
}

/// The height of a line of a text set as `role`, in thousandths of a point. It does not depend on the letters, so that every line of a text is as tall as the next.
pub(super) fn line(role: Role) -> u32 {
    look(role).line
}

/// Thousandths of a point in inches.
pub(super) fn inches(units: u32) -> f64 {
    f64::from(units) / UNITS_PER_INCH
}

/// Inches in thousandths of a point, rounded up; 0 for less than 0 and for no number.
#[expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "inches rounded up become 0 to u32::MAX, with less than 0 and no number at 0"
)]
pub(super) fn units(inches: f64) -> u32 {
    (inches * UNITS_PER_INCH).ceil() as u32
}

/// The look of a text set as `role`.
fn look(role: Role) -> Look {
    let (size, line, bold, color) = match role {
        Role::Title => (24_000, 30_000, true, TEXT),
        Role::Subtitle => (13_000, 17_000, false, MUTED),
        Role::Heading(1) => (18_000, 23_000, true, TEXT),
        Role::Heading(2) => (14_000, 18_500, true, TEXT),
        Role::Heading(3) => (12_000, 16_000, true, TEXT),
        Role::Heading(_) | Role::Head => (10_500, 14_000, true, TEXT),
        Role::Body | Role::Code => (10_500, 14_000, false, TEXT),
        Role::Quote => (10_500, 14_000, false, MUTED),
        Role::Caption => (9_500, 12_500, false, MUTED),
        Role::Foot => (8_500, 11_000, false, MUTED),
    };
    Look { size, line, bold, color }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/pdf/src/prose/style/tests.rs"]
mod tests;
