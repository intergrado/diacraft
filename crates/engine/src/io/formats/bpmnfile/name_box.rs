//! **The bounds of a name in a BPMN file are the box of its words**: the text block of the name is that box and the block's own margins, round the same middle. A block is at least as
//! wide as the widest word of the name, and a name under its figure whose lines want more height grows downward from the top of its box. The reader places a block by this, and the writer takes the
//! margins off again.

use diacraft_bpmn::model::Frame;
use diacraft_calc::{Budget, EvalOptions, OperandMode, TextToLay, text_to_lay};
use diacraft_doc::{Document, ShapeRef, SheetRef};
use diacraft_text::lay_out;

use crate::draw::{Reader, words_size};

/// What a word may lack of its room and still have it, and a line of more height, in paper inches: the rounding of a cell.
const HAIR: f64 = 1e-6;

/// The words of a name and the margins of its block.
pub(super) struct NameBox {
    /// The margins of the block, left, right, top and bottom, in drawing units.
    margins: [f64; 4],
    /// What the words are laid out from, with their words kept whole.
    laid: TextToLay,
}

impl NameBox {
    /// What the words of the shape at `at` take. `None` for words that cannot be measured.
    pub(super) fn of(doc: &Document, at: &ShapeRef) -> Option<NameBox> {
        let options = EvalOptions { operands: OperandMode::Cached, ..crate::measure::eval_options() };
        let mut laid = text_to_lay(doc, at, &options, &Budget::default())?;
        laid.block.whole_words = true;
        laid.block.height = None;
        let scale = laid.scale;
        if !(scale.is_finite() && scale > 0.0) {
            return None;
        }
        let block = &laid.block;
        let margins = [block.left_margin, block.right_margin, block.top_margin, block.bottom_margin].map(|paper| paper / scale);
        Some(NameBox { margins, laid })
    }

    /// The block on the page that the box `words` of a name asks for. A name `under` its figure grows downward when its lines are taller than the box.
    pub(super) fn block(&self, words: &Frame, under: bool) -> Frame {
        let [left, right, top, bottom] = self.margins;
        let (width, height) = words.size;
        let scale = self.laid.scale;
        let (lack, lines) = self.set(width + left + right);
        let is_taller = under && lines > height + HAIR / scale;
        let tall = if is_taller { lines } else { height } + top + bottom;
        let middle = if is_taller { words.centre.1 + height / 2.0 + top - tall / 2.0 } else { words.centre.1 };
        Frame { centre: (words.centre.0, middle), size: (width + left + right + lack, tall) }
    }

    /// The width of the block of the shape at `at` that holds its words on lines of at most `room` drawing units, or of its widest word when that is wider. `None` when the block that the shape has
    /// holds them on one line already, unless `always`.
    pub(super) fn wrapped_width(&self, reader: &Reader<'_>, at: &ShapeRef, room: f64, always: bool) -> Option<f64> {
        let [left, right, ..] = self.margins;
        let (words, _) = self.unbroken(reader, at)?;
        let held = reader.number(&SheetRef::Shape(at.clone()), "TxtWidth") - left - right;
        if !always && words <= room.min(held) + HAIR / self.laid.scale {
            return None;
        }
        Some(room + left + right + self.set(room + left + right).0)
    }

    /// What the widest word lacks in a block of the width `width`, and how high the lines of the words are there, in drawing units.
    fn set(&self, width: f64) -> (f64, f64) {
        let scale = self.laid.scale;
        let set = lay_out(&self.laid.runs, &self.laid.block, Some(width * scale), &self.laid.fonts);
        let lack = if set.lack > 0.0 { (set.lack + HAIR) / scale } else { 0.0 };
        (lack, set.size.height / scale)
    }

    /// The box of the words of a block with the corners `block`, in the order of its own frame from its lower left corner: the margins taken off, inwards. A block too small for them is its own box.
    pub(super) fn words_in(&self, block: [(f64, f64); 4]) -> [(f64, f64); 4] {
        let [a, b, c, d] = block;
        let [left, right, top, bottom] = self.margins;
        let (wide, across) = way(a, b);
        let (tall, up) = way(a, d);
        if wide <= left + right || tall <= top + bottom {
            return block;
        }
        let moved = |p: (f64, f64), x: f64, y: f64| (p.0 + across.0 * x + up.0 * y, p.1 + across.1 * x + up.1 * y);
        [moved(a, left, bottom), moved(b, -right, bottom), moved(c, -right, -top), moved(d, left, -top)]
    }

    /// The width and the height of the words of the shape at `at`, with no line of them broken and no margin round them.
    pub(super) fn unbroken(&self, reader: &Reader<'_>, at: &ShapeRef) -> Option<(f64, f64)> {
        let [left, right, top, bottom] = self.margins;
        let (width, height) = words_size(reader.doc(), &SheetRef::Shape(at.clone()))?;
        Some(((width - left - right).max(0.0), (height - top - bottom).max(0.0)))
    }
}

/// The length of the way from `from` to `to`, and its direction; no direction for no length.
fn way(from: (f64, f64), to: (f64, f64)) -> (f64, (f64, f64)) {
    let (x, y) = (to.0 - from.0, to.1 - from.1);
    let length = x.hypot(y);
    let direction = if length > 0.0 && length.is_finite() { (x / length, y / length) } else { (0.0, 0.0) };
    (length, direction)
}

/// The box round the corners `corners`: its lower left and its upper right corner.
pub(super) fn round(corners: [(f64, f64); 4]) -> [(f64, f64); 2] {
    let none = [(f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY)];
    corners.iter().fold(none, |[low, high], p| [(low.0.min(p.0), low.1.min(p.1)), (high.0.max(p.0), high.1.max(p.1))])
}

/// The upper left corner of the box of the shape at `at` on its page, which the bounds that a drawing keeps of its name are measured from.
pub(super) fn corner_of(reader: &Reader<'_>, at: &ShapeRef) -> (f64, f64) {
    let [low, high] = round(reader.corners(at));
    (low.0, high.1)
}

/// Whether the box `words` of a name stands under the figure at `at`: its middle is below the figure's lower edge.
pub(super) fn stands_under(reader: &Reader<'_>, at: &ShapeRef, words: &Frame) -> bool {
    let [low, _] = round(reader.corners(at));
    words.centre.1 < low.1
}

/// Whether the box round the corners `block` is within `unit` of `wanted`, in its middle and its size.
pub(super) fn is_near(block: [(f64, f64); 4], wanted: &Frame, unit: f64) -> bool {
    let [(x0, y0), (x1, y1)] = round(block);
    let near = |found: f64, wanted: f64| (found - wanted).abs() <= unit;
    near((x0 + x1) / 2.0, wanted.centre.0) && near((y0 + y1) / 2.0, wanted.centre.1) && near(x1 - x0, wanted.size.0) && near(y1 - y0, wanted.size.1)
}

/// The corners of `frame`, from its lower left one on round the box.
pub(super) fn corners_of(frame: &Frame) -> [(f64, f64); 4] {
    let ((x, y), (width, height)) = (frame.centre, frame.size);
    let (left, right, low, high) = (x - width / 2.0, x + width / 2.0, y - height / 2.0, y + height / 2.0);
    [(left, low), (right, low), (right, high), (left, high)]
}
