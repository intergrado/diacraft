//! The font table and the color table of rich text, as they are read, and what the character of a symbol face stands for.

use std::collections::HashMap;

use diacraft_text::bullet_stand_in;

use crate::formatting::Rgb;

/// The most fonts and the most colors that are noted, and the most characters of a face's name.
const MAX_FONTS: usize = 4_096;
const MAX_COLORS: usize = 4_096;
const MAX_NAME_CHARS: usize = 128;

/// The character set of a symbol face (`\fcharset2`).
const SYMBOL_CHARSET: i64 = 2;

/// The codes of the marks of a bulleted paragraph in their symbol faces, and the `Bullet` of each.
const MARK_CODES: [(u8, u8); 6] = [(0xB7, 1), (0xA7, 3), (0x71, 4), (0x76, 5), (0xD8, 6), (0xFC, 7)];

/// One face of the font table.
#[derive(Default)]
struct Face {
    name: String,
    /// Its name is complete: a `;` ended it.
    ended: bool,
    symbol: bool,
}

/// The font table and the color table.
#[derive(Default)]
pub(super) struct Tables {
    fonts: HashMap<i64, Face>,
    /// `None` for an entry with no color, the automatic one.
    colors: Vec<Option<Rgb>>,
    /// The parts of the color entry being read.
    part: [Option<u8>; 3],
}

impl Tables {
    /// The entry of `font`, made when there is room for it.
    fn face_mut(&mut self, font: i64) -> Option<&mut Face> {
        if !self.fonts.contains_key(&font) && self.fonts.len() >= MAX_FONTS {
            return None;
        }
        Some(self.fonts.entry(font).or_default())
    }

    /// `\fcharsetN` of the entry of `font`.
    pub(super) fn charset(&mut self, font: i64, charset: i64) {
        if charset == SYMBOL_CHARSET
            && let Some(face) = self.face_mut(font)
        {
            face.symbol = true;
        }
    }

    /// A character of the name of `font`, which a `;` ends.
    pub(super) fn name_char(&mut self, font: i64, c: char) {
        let Some(face) = self.face_mut(font) else { return };
        if c == ';' {
            face.ended = true;
        } else if !face.ended && !c.is_control() && !matches!(c, '\u{FFFE}' | '\u{FFFF}') && face.name.chars().count() < MAX_NAME_CHARS {
            face.name.push(c);
        }
    }

    /// Whether `font` is a symbol face, by its character set or its name.
    pub(super) fn is_symbol(&self, font: i64) -> bool {
        self.fonts.get(&font).is_some_and(|face| {
            let name = face.name.trim();
            face.symbol || name.eq_ignore_ascii_case("Symbol") || name.to_ascii_lowercase().starts_with("wingdings")
        })
    }

    /// The face of `font` by its name; `None` for one with no name.
    pub(super) fn face(&self, font: i64) -> Option<String> {
        let name = self.fonts.get(&font).map(|face| face.name.trim())?;
        (!name.is_empty()).then(|| name.to_owned())
    }

    /// `\red`, `\green` or `\blue` of the entry being read.
    pub(super) fn color_part(&mut self, name: &str, value: i64) {
        let at = match name {
            "red" => 0,
            "green" => 1,
            "blue" => 2,
            _ => return,
        };
        if let Some(part) = self.part.get_mut(at) {
            *part = u8::try_from(value.clamp(0, 255)).ok();
        }
    }

    /// The `;` that ends a color entry.
    pub(super) fn color_end(&mut self) {
        let part = std::mem::take(&mut self.part);
        if self.colors.len() < MAX_COLORS {
            self.colors.push(part.iter().any(Option::is_some).then(|| {
                let [red, green, blue] = part.map(|value| value.unwrap_or(0));
                Rgb(red, green, blue)
            }));
        }
    }

    /// The color of entry `at`, `None` for the automatic one and for none.
    pub(super) fn color(&self, at: usize) -> Option<Rgb> {
        self.colors.get(at).copied().flatten()
    }
}

/// The character of the mark that the code `code` of a symbol face draws, when it is the mark of a bulleted paragraph.
fn mark_character(code: u8) -> Option<char> {
    MARK_CODES.iter().find(|(mark, _)| *mark == code).and_then(|(_, bullet)| bullet_stand_in(*bullet))
}

/// The character in the text of a symbol face's code: the face's own private-use range, which only that face draws.
pub(super) fn symbol_character(code: u8) -> char {
    char::from_u32(0xF000 + u32::from(code)).unwrap_or('\u{FFFD}')
}

/// The character that the sign of a list item stands for where it is drawn by a symbol face: the mark of its code, else a round dot.
pub(super) fn sign_character(code: u8) -> char {
    mark_character(code).or_else(|| bullet_stand_in(1)).unwrap_or('\u{2022}')
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/io/external/rtf/tables/kani_proofs.rs"]
mod kani_proofs;
