//! The body, piece and editor places of the text parts a block's runs are built from.

use diacraft_doc::TextPart;

use super::take_run_prefix;

/// The character, paragraph and tab markers in force while a text's parts are read.
pub(super) struct Markers {
    pub(super) cp: u32,
    pub(super) pp: u32,
    pub(super) tp: u32,
}

/// One piece of a part's text: what shows, how much was taken and whether it was cut.
pub(super) struct Piece {
    pub(super) text: String,
    pub(super) taken: usize,
    pub(super) cut_here: bool,
}

pub(super) fn body_of<'a>(part: &'a TextPart, markers: &mut Markers) -> Option<&'a str> {
    match part {
        TextPart::Cp(ix) => {
            markers.cp = *ix;
            None
        }
        TextPart::Pp(ix) => {
            markers.pp = *ix;
            None
        }
        TextPart::Tp(ix) => {
            markers.tp = *ix;
            None
        }
        // Words another program hid draw nothing and take no room.
        TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) | TextPart::Hidden(_) => None,
        TextPart::Chars(s) => Some(s),
        TextPart::Fld { text, .. } => Some(text),
    }
}

pub(super) fn take_piece(body: &str, bytes_left: &mut usize, max_chars: usize, total: usize) -> Piece {
    let (prefix, clipped) = take_run_prefix(body, bytes_left);
    let text: String = prefix.chars().take(max_chars - total).collect();
    let cut_here = clipped || text.len() < prefix.len();
    let taken = text.chars().count();
    Piece { text, taken, cut_here }
}

pub(super) fn record_places(places: Option<&mut Vec<usize>>, part: &TextPart, piece: &Piece, total: usize, max_chars: usize) -> bool {
    let Some(places) = places.filter(|_| matches!(part, TextPart::Chars(_))) else {
        return false;
    };
    if piece.taken > max_chars.saturating_sub(places.len()) {
        return true;
    }
    places.extend(total..total + piece.taken);
    false
}
