//! The mark of a bulleted paragraph as a copy writes it.

use diacraft_text::bullet_stand_in;

use super::super::{BulletSize, Rgb};

/// The most characters of a mark of the person's own that are written: a length byte of Rich Text Format counts 255 UTF-16 units.
pub(super) const MAX_SIGN_CHARS: usize = 127;

/// The mark of a bulleted paragraph: what stands before the words, in which face, at what size and in what colour.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct Mark {
    /// `Bullet`, 1 to 7 a mark of the table.
    number: u8,
    /// `BulletStr`, which stands for the table's mark when it holds anything.
    own: String,
    /// The face's name, as `BulletFont` or the paragraph's first run gives it.
    pub(super) font: String,
    /// Points.
    pub(super) size: f64,
    pub(super) color: Rgb,
    /// `BulletFontSize`, for DiaCraft's own mark of the list.
    row_size: BulletSize,
}

impl Mark {
    /// The mark of a paragraph whose `Bullet` is `number` and whose `BulletStr` is `own`; `None` for no bullet, and for a number past the table with no sign.
    /// `font`, `size` and `color` are those the mark is drawn in, and `row_size` is the row's `BulletFontSize`.
    pub(super) fn new(number: u8, own: &str, font: String, size: f64, color: Rgb, row_size: BulletSize) -> Option<Mark> {
        let own: String = own.chars().filter(|c| !c.is_control()).take(MAX_SIGN_CHARS).collect();
        if number == 0 || (own.is_empty() && bullet_stand_in(number).is_none()) {
            return None;
        }
        Some(Mark { number, own, font, size, color, row_size })
    }

    /// The `Bullet` of the paragraph, and the person's own sign, empty for the table's mark.
    pub(super) fn bullet(&self) -> (u8, &str) {
        (self.number, &self.own)
    }

    /// The row's `BulletFontSize` where it is not the size of the words: a share in whole percent, or a size in whole points where the flag is true.
    pub(super) fn own_size(&self) -> Option<(i64, bool)> {
        #[expect(clippy::cast_possible_truncation, reason = "a size is at most 7,200 and at least 0")]
        let whole = |amount: f64| amount.clamp(0.0, 7_200.0).round() as i64;
        match self.row_size {
            BulletSize::Percent(percent) if (percent - 100.0).abs() < 0.5 => None,
            BulletSize::Percent(percent) => Some((whole(percent), false)),
            BulletSize::Points(points) => Some((whole(points), true)),
        }
    }

    /// The characters of the mark.
    pub(super) fn sign(&self) -> String {
        if self.own.is_empty() { bullet_stand_in(self.number).map(String::from).unwrap_or_default() } else { self.own.clone() }
    }

    /// The `list-style-type` of CSS: the name of a mark HTML has of its own, else the characters themselves, each as a hex escape so that no character can
    /// leave the quotation marks or the attribute, and a no-break space after them.
    pub(super) fn css_type(&self) -> String {
        if self.own.is_empty() {
            match self.number {
                1 => return "disc".to_owned(),
                2 => return "circle".to_owned(),
                3 => return "square".to_owned(),
                _ => {}
            }
        }
        let escapes: String = self.sign().chars().map(|c| format!("\\{:x} ", u32::from(c))).collect();
        format!("'{escapes}\\a0 '")
    }
}

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/formatting/copy/mark/kani_proofs.rs"]
mod kani_proofs;
