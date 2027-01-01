//! The block that a save gives the label of a connector: as wide and as high as its words, and turned back by a formula of the connector's angle.

use diacraft_calc::{Budget, text_to_lay};
use diacraft_doc::{Cell, CellAddr, CellPlace, Document, FormulaSlot, RowKey, SectionKey, Shape, ShapeRef, SheetRef, Value};
use diacraft_formula::parse;
use diacraft_text::lay_out;

use super::form::{at_most, constant, formula_of, takes_the_line, turn, turns_with_the_line};
use super::rows::{BLOCK, Was, nothing};
use crate::across::long_words::{number_at, number_of, options};
use crate::draw::words_width::Measured;
use crate::draw::{OF_THE_LINES, OF_THE_WORDS, Pose, Reader, block_number, words_shown, wrapped};
use crate::stencil::{builtin_of_master, number_text};

/// The number of `HorzAlign` and of `VerticalAlign` for the middle, which is also what a sheet that says neither has.
const MIDDLE: f64 = 1.0;

/// The most rows of `Paragraph` that are looked at. A label with more is taken for one that stands at a side.
const MAX_ROWS: usize = 1_000;

/// What laying the words of a label out twice costs of the steps of the evaluator, for each byte of them.
const STEPS_A_LETTER: u64 = 32;

/// What gives the blocks of one save.
pub(super) struct Fit<'r, 'd> {
    reader: &'r Reader<'d>,
    measured: Measured<'d, Words>,
    /// The steps of the evaluator that are left.
    steps: u64,
}

/// What a size of a block says today.
struct Said {
    /// The connector's own cell; `None` where it takes the size from its master, or no sheet holds it.
    own: Option<Cell>,
    /// Whether the size is right only in a frame that turns with the line.
    needs_the_turn: bool,
}

/// How wide and how high the words of a label are with no line of them broken.
type Words = (f64, f64);

impl<'r, 'd> Fit<'r, 'd> {
    pub(super) fn new(reader: &'r Reader<'d>, steps: u64) -> Fit<'r, 'd> {
        Fit { reader, measured: Measured::default(), steps }
    }

    fn doc(&self) -> &'d Document {
        self.reader.doc()
    }

    /// The connector at `at` with the block of the file, and the rows that say what it held. `None` for a shape that is no connector of DiaCraft's and for one with nothing to change.
    pub(super) fn dressed(&mut self, at: &ShapeRef) -> Option<Shape> {
        let shape: &'d Shape = self.doc().shape(at)?;
        let sheet = SheetRef::Shape(at.clone());
        if !self.reader.is_routed(&sheet) || !self.reader.is_one_d(&sheet) {
            return None;
        }
        // Every connector that DiaCraft makes says its block, itself or by its master. One that says nothing of it is written as it is.
        if !BLOCK.iter().any(|name| self.reader.is_set(&sheet, &CellAddr::direct(name))) {
            return None;
        }
        let pose = self.reader.pose(&sheet);
        let turns = self.says(&sheet, "Angle").is_some_and(|text| turns_with_the_line(&text));
        let mut cells = Vec::new();
        if self.number(&sheet, "TextDirection") != Some(1.0) {
            self.size(at, shape, turns, &mut cells);
        }
        if turns {
            self.turn(at, shape, &pose, &mut cells);
        }
        if cells.is_empty() {
            return None;
        }
        let mut own = shape.clone();
        let mut counted = own.counted_sheet();
        counted.sheet.cells.forget_read_order_if_as_new(CellPlace::Sheet);
        for (addr, cell) in cells {
            // Refused only for a sheet with as many cells as one may hold: the connector then keeps the block it has.
            counted.set_cell(&addr, cell).ok()?;
        }
        Some(own)
    }

    /// The width and the height of the block, and the pins in it, which are halves of them.
    fn size(&mut self, at: &ShapeRef, shape: &'d Shape, turns: bool, cells: &mut Vec<(CellAddr, Cell)>) {
        let sheet = SheetRef::Shape(at.clone());
        let wide = self.said(shape, &sheet, Was::Width).filter(|_| self.is_half(&sheet, "TxtLocPinX", "TxtWidth*0.5"));
        let high = self.said(shape, &sheet, Was::Height).filter(|_| self.is_half(&sheet, "TxtLocPinY", "TxtHeight*0.5"));
        if wide.is_none() && high.is_none() {
            return;
        }
        let Some(words) = self.words(at, shape) else { return };
        let mut width = block_number(self.reader, &sheet, "TxtWidth");
        if let Some(said) = wide {
            let today = if said.needs_the_turn && !turns { self.length(&sheet) } else { width };
            let Some((formula, value)) = self.width(at, &sheet, words, today) else { return };
            width = value;
            self.put(shape, Was::Width, said, (formula, value), cells);
        }
        let Some(said) = high else { return };
        let today = block_number(self.reader, &sheet, "TxtHeight").max(0.0);
        // Words at the top or the bottom hang from the edge of the block, so its height stays what it is.
        if self.number(&sheet, "VerticalAlign").unwrap_or(MIDDLE) != MIDDLE {
            return self.put(shape, Was::Height, said, (None, today), cells);
        }
        let lines = if words.0 <= width { Some(words.1) } else { self.evaluated(at, &format!("TEXTHEIGHT(TheText,{width} in)")) };
        if let Some(lines) = lines {
            self.put(shape, Was::Height, said, (Some(OF_THE_LINES.to_owned()), lines), cells);
        }
    }

    /// The width of the block that is `today` wide: that of the words, and no more than the width they wrap at, which is never less than the longest word needs. Words that stand at a side hang from
    /// the edge of the block, which keeps its width as a number. A connector with no words has no width to wrap at: what is typed on it in another program stands on one line.
    fn width(&mut self, at: &ShapeRef, sheet: &SheetRef, words: Words, today: f64) -> Option<(Option<String>, f64)> {
        if !(today.is_finite() && today >= 0.0) {
            return None;
        }
        if !self.is_centred(sheet) {
            return Some((None, today));
        }
        if !words_shown(self.reader, at) {
            return Some((Some(OF_THE_WORDS.to_owned()), words.0));
        }
        let longest = if words.0 > today { self.for_the_longest_word(at, words, today) } else { None };
        // To a ten thousandth of an inch more, as the block of a long word is.
        let most = longest.map_or_else(|| (today * 1e9).ceil() / 1e9, |longest| (longest * 1e4).ceil() / 1e4);
        Some((Some(at_most(most)), words.0.min(most)))
    }

    /// Writes the size `was` of the block, the pin that is half of it, and the row that says what it was.
    fn put(&self, shape: &Shape, was: Was, said: Said, (formula, value): (Option<String>, f64), cells: &mut Vec<(CellAddr, Cell)>) {
        let number = |n: f64| Value::from_number(n).unwrap_or_else(|| Value::from_text("0"));
        let held = said.own.clone().unwrap_or_else(|| Cell::constant(number(value)).with_unit("IN"));
        let formula = formula.map_or(FormulaSlot::Absent, |text| FormulaSlot::Local(parse(&text).into()));
        cells.push((CellAddr::direct(was.cell()), Cell { formula, value: Some(number(value)), ..held.clone() }));
        cells.push((was.addr(), said.own.unwrap_or_else(|| Cell::constant(number(value)).with_unit("IN"))));
        let name = if was == Was::Width { "TxtLocPinX" } else { "TxtLocPinY" };
        let half = Some(number(value / 2.0));
        // A connector that takes the pin from its master goes on taking it, with the value of its own block.
        let pin = match shape.sheet.cell(name) {
            Some(own) => Cell { value: half, ..own.clone() },
            None if shape.master.is_some() || shape.master_shape.is_some() => Cell::inherited(half).with_unit("IN"),
            None => Cell::with_formula(if was == Was::Width { "TxtWidth*0.5" } else { "TxtHeight*0.5" }, half).with_unit("IN"),
        };
        cells.push((CellAddr::direct(name), pin));
    }

    /// The turn as a formula, for a connector whose own turn is a number, or who has none. Words that lie along the line with no turn of their own keep the way they lie, and a connector with no
    /// words holds the turn that keeps upright what is typed on it.
    fn turn(&self, at: &ShapeRef, shape: &Shape, pose: &Pose, cells: &mut Vec<(CellAddr, Cell)>) {
        let sheet = SheetRef::Shape(at.clone());
        let addr = CellAddr::direct(Was::Turn.cell());
        let flipped = pose.flip_x != pose.flip_y;
        let (held, was, angle) = match shape.sheet.cell(Was::Turn.cell()) {
            Some(own) => {
                let Some(angle) = constant(own) else { return };
                (own.clone(), own.clone(), angle)
            }
            None if self.reader.is_set(&sheet, &addr) && self.says(&sheet, Was::Turn.cell()).is_some() => return,
            None => {
                let angle = if words_shown(self.reader, at) {
                    self.reader.number(&sheet, Was::Turn.cell())
                } else {
                    wrapped(if flipped { pose.angle } else { -pose.angle })
                };
                (Cell::constant(Value::from_text(&number_text(angle))), nothing(), angle)
            }
        };
        let heading = wrapped(if flipped { pose.angle - angle } else { pose.angle + angle });
        if !heading.is_finite() {
            return;
        }
        cells.push((addr, Cell { formula: FormulaSlot::Local(parse(&turn(heading)).into()), ..held }));
        cells.push((Was::Turn.addr(), was));
    }

    /// What the size `was` of the block says, for one that takes the size of the connector. `None` for a size that a person, a file or the words give.
    fn said(&self, shape: &Shape, sheet: &SheetRef, was: Was) -> Option<Said> {
        if let Some(own) = shape.sheet.cell(was.cell()).filter(|cell| cell.ends_search()) {
            let needs_the_turn = takes_the_line(&formula_of(own)?.source)?;
            return Some(Said { own: Some(own.clone()), needs_the_turn });
        }
        let Some(text) = self.says(sheet, was.cell()) else {
            // A number of a master of DiaCraft's: a height of 0, or a small box that is the same on every connector. And where no sheet holds the cell, the block is as large as the connector.
            let found = self.reader.is_set(sheet, &CellAddr::direct(was.cell()));
            let is_ours = || shape.master.and_then(|master| self.doc().master(master)).is_some_and(|master| builtin_of_master(master).is_some());
            return (!found || is_ours()).then_some(Said { own: None, needs_the_turn: !found });
        };
        takes_the_line(&text).map(|needs_the_turn| Said { own: None, needs_the_turn })
    }

    /// Whether the pin `name` in the block is the half of a side, `text`, or no sheet says it.
    fn is_half(&self, sheet: &SheetRef, name: &str, text: &str) -> bool {
        !self.reader.is_set(sheet, &CellAddr::direct(name)) || self.says(sheet, name).is_some_and(|said| said.trim() == text)
    }

    /// The formula that the cell `name` has, its own or its master's.
    fn says(&self, sheet: &SheetRef, name: &str) -> Option<String> {
        self.reader.resolver().resolve(sheet, &CellAddr::direct(name))?.formula.cell?.formula.text().map(str::to_owned)
    }

    fn number(&self, sheet: &SheetRef, name: &str) -> Option<f64> {
        number_at(self.reader, sheet, &CellAddr::direct(name))
    }

    /// How far the connector's ends are apart.
    fn length(&self, sheet: &SheetRef) -> f64 {
        let [x0, y0, x1, y1] = ["BeginX", "BeginY", "EndX", "EndY"].map(|name| self.reader.number(sheet, name));
        (x1 - x0).hypot(y1 - y0)
    }

    /// Whether each paragraph of the label stands in the middle.
    fn is_centred(&self, sheet: &SheetRef) -> bool {
        let rows = self.reader.resolver().effective_rows_within(sheet, &SectionKey::new("Paragraph", None), MAX_ROWS);
        let Some(rows) = rows else { return true };
        rows.is_ok_and(|rows| {
            rows.iter().all(|row| {
                let RowKey::Ix(ix) = row.key else { return true };
                number_at(self.reader, sheet, &CellAddr::in_row("Paragraph", None, RowKey::Ix(ix), "HorzAlign")).unwrap_or(MIDDLE) == MIDDLE
            })
        })
    }

    /// How wide a block must be for the longest of the `words`, with the room for the end of the text that `TEXTWIDTH` counts, or `None` where one `today` wide has it.
    fn for_the_longest_word(&mut self, at: &ShapeRef, words: Words, today: f64) -> Option<f64> {
        let mut laid = text_to_lay(self.doc(), at, &options(), &Budget { steps: self.steps, bytes: Budget::DEFAULT_BYTES })?;
        let letters: usize = laid.runs.iter().map(|run| run.text.len()).sum();
        self.steps = self.steps.saturating_sub(u64::try_from(letters).unwrap_or(u64::MAX).saturating_mul(STEPS_A_LETTER));
        laid.block.whole_words = true;
        laid.block.height = None;
        let (block, scale) = (&laid.block, laid.scale);
        if !(scale.is_finite() && scale > 0.0) {
            return None;
        }
        let lack = lay_out(&laid.runs, block, Some(today * scale), &laid.fonts).lack;
        if lack <= 0.0 {
            return None;
        }
        let reach = lay_out(&laid.runs, block, None, &laid.fonts).reach;
        let end = (words.0 * scale - block.left_margin - block.right_margin - reach).max(0.0);
        Some(today + (lack + end) / scale)
    }

    fn words(&mut self, at: &ShapeRef, shape: &'d Shape) -> Option<Words> {
        let (doc, steps) = (self.reader.doc(), &mut self.steps);
        self.measured.of(shape, || {
            let mut side = |text: &str| number_of(doc, at, text, steps).filter(|side| *side >= 0.0);
            Some((side(OF_THE_WORDS)?, side("TEXTHEIGHT(TheText,TEXTWIDTH(TheText))")?))
        })
    }

    fn evaluated(&mut self, at: &ShapeRef, text: &str) -> Option<f64> {
        number_of(self.doc(), at, text, &mut self.steps).filter(|side| *side >= 0.0)
    }
}
