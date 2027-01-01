//! The words of a group, as its cells and its characters have them, and the places along them.

use diacraft_doc::{CellAddr, ShapeRef};
use kurbo::{Affine, Point};

use super::{Lines, Place, page_of};
use crate::cells::read::{Cx, sheet_of};
use crate::frames::frame::Flips;
use crate::frames::view::page_scale;
use crate::lettering::face::row_cell;
use crate::lettering::text::{Markers, block_to_paper, body_of, text_of};

/// The most characters that are counted for the size of the words.
pub(super) const MAX_COUNTED: usize = 4_096;

/// The words of a group as its cells and its characters have them.
pub(super) struct Words {
    /// The rows of `Character` and `Paragraph` that the first letter is in.
    run: u32,
    paragraph: u32,
    /// The characters, with a line feed after each paragraph.
    text: String,
}

impl Words {
    pub(super) fn of(cx: &Cx<'_, '_>, at: &ShapeRef) -> Words {
        let mut markers = Markers { cp: 0, pp: 0, tp: 0 };
        let mut words = Words { run: 0, paragraph: 0, text: String::new() };
        let shown = text_of(cx, at);
        let mut left = MAX_COUNTED;
        for part in shown.iter().flat_map(|text| text.parts.iter()).take(MAX_COUNTED) {
            let Some(body) = body_of(part, &mut markers).filter(|body| !body.is_empty()) else { continue };
            if words.text.is_empty() {
                (words.run, words.paragraph) = (markers.cp, markers.pp);
            }
            let from = words.text.len();
            words.text.extend(body.chars().take(left));
            left = left.saturating_sub(words.text.get(from..).map_or(0, |taken| taken.chars().count()));
        }
        words
    }

    /// Places along the letters, where there are letters and the text block has a place.
    pub(super) fn drawn_places(&self, cx: &Cx<'_, '_>, at: &ShapeRef) -> Vec<Place> {
        if self.text.chars().all(char::is_whitespace) {
            return Vec::new();
        }
        let sheet = sheet_of(at);
        let has_position = ["TxtWidth", "TxtHeight", "TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle"].into_iter().all(|name| {
            let addr = CellAddr::direct(name);
            cx.finite_num_at(&sheet, &addr).is_some()
                || (name == "TxtAngle"
                    && cx.res.resolve_or_root(&sheet, &addr).is_some_and(|found| found.formula.cell.is_none() && found.value.cell.is_none()))
        });
        if has_position { self.places(cx, at) } else { Vec::new() }
    }

    /// The places along the words of the group at `at`, in its own frame: where the letters stand by the cells of the text block. None where a cell gives no number.
    pub(super) fn places(&self, cx: &Cx<'_, '_>, at: &ShapeRef) -> Vec<Place> {
        let sheet = sheet_of(at);
        let scale = page_scale(cx, &page_of(at.owner));
        let size = cx.num_at(&sheet, &row_cell("Character", self.run, "Size"), diacraft_text::CharFormat::default().size);
        let [width, height] = ["TxtWidth", "TxtHeight"].map(|cell| cx.num(&sheet, cell) * scale);
        let [left, right, top, bottom] = ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"].map(|cell| cx.num(&sheet, cell));
        // Words that run down the block are words across it turned a quarter clockwise, with the margins turned too (`diacraft_text`, "vertical").
        let down = cx.num(&sheet, "TextDirection") == 1.0;
        let ((line, stack), (start, end, first, last)) =
            if down { ((height, width), (top, bottom, right, left)) } else { ((width, height), (left, right, top, bottom)) };
        let room = (line - start - end).max(0.0);
        let widths = Lines::widths(&self.text, size, room);
        let high = Lines::height(widths.len(), size);
        let before = match cx.num_at(&sheet, &row_cell("Paragraph", self.paragraph, "HorzAlign"), 1.0) {
            0.0 | 3.0 => 0.0,
            2.0 => 1.0,
            _ => 0.5,
        };
        let head = match cx.num_or(&sheet, "VerticalAlign", 1.0) {
            0.0 => stack - first,
            2.0 => last + high,
            _ => last + (stack - first - last + high) / 2.0,
        };
        // The block's transform cancels the flips of the groups above, as the text's does.
        let flips = above(at).fold(Flips::default(), |flips, group| flips.then(Flips::of(cx, &sheet_of(&group))));
        let to_group = Affine::scale(1.0 / scale) * block_to_paper(cx, &sheet, Affine::IDENTITY, flips, scale);
        let lines = Lines { widths, room: (start, start + room), before, head, size };
        let places: Vec<Place> =
            lines.places().into_iter().map(|(u, v)| Place::new(to_group * if down { Point::new(v, line - u) } else { Point::new(u, v) })).collect();
        if places.iter().all(|place| place.at.is_finite()) { places } else { Vec::new() }
    }
}

/// The groups above the shape at `at`, the outermost first.
fn above(at: &ShapeRef) -> impl Iterator<Item = ShapeRef> + '_ {
    (1..at.path.len()).filter_map(|depth| Some(ShapeRef { owner: at.owner, path: at.path.get(..depth)?.to_vec() }))
}
