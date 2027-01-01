//! The cells of the wider block, and how they are told from a person's.
//!
//! *W* is the width of the label's own block: `Width` where its `TxtWidth` cell is not there, else what that cell says.
//!
//! | `TxtWidth` | |
//! |---|---|
//! | the label is one word | `IF(ISERR(FIND(" ",SHAPETEXT(TheText))),MAX(W,TEXTWIDTH(TheText)),W)`, which follows the words when another program changes them |
//! | any other | `MAX(W,<the width measured> in)` |
//!
//! *W* is written there letter for letter, and read from the text of the formula again, so that an open gives a label's own cell back as it was. Where the cell says `Width` itself, as that of a label
//! beside its shape does, the first *W* of the `MAX` is `(Width)`: the bare name there stands for no cell.
//!
//! The block stands where the words do. A line in the middle needs no pin. For words at the left or at the right of the shape's own box, the pins are those:
//! `Width*0` with `TxtWidth*0`, and `Width*1` with `TxtWidth*1`. Any other block, a turned one or one with a pin of its own, keeps its pin on the shape, and the pin in the block says the side:
//! `(W)*0.5` or `TxtWidth-(W)*0.5`.

use std::borrow::Cow;

use diacraft_doc::{Cell, CellAddr, FormulaSlot, Shape, Value};
use diacraft_formula::{Expr, Formula, parse, print};

/// How wide the words are, for the program that opens the file.
pub(super) const OF_THE_TEXT: &str = "TEXTWIDTH(TheText)";

/// Whether the words hold no blank, as the formula asks it.
pub(super) const NO_BLANK: &str = "ISERR(FIND(\" \",SHAPETEXT(TheText)))";

/// The pin in a block that stands about its middle.
const MIDDLE: &str = "TxtWidth*0.5";

/// The three cells a wider block is said in.
pub(super) const CELLS: [&str; 3] = ["TxtWidth", "TxtPinX", "TxtLocPinX"];

/// The side of its block that a label's words stand at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Middle,
    Right,
}

/// How wide a label's own block is: what its `TxtWidth` cell says.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Own {
    /// No cell: as wide as the shape.
    Shape,
    /// A formula, or a number with its unit.
    Said(String),
}

impl Own {
    /// What a cell with the formula `text` says.
    pub(super) fn said(text: &str) -> Own {
        Own::Said(text.to_owned())
    }

    /// The formula of the width.
    pub(super) fn text(&self) -> &str {
        match self {
            Own::Shape => "Width",
            Own::Said(text) => text,
        }
    }

    /// The width as the first of the two that a `MAX` compares, which says whether there is a cell.
    fn compared(&self) -> Cow<'_, str> {
        match self {
            Own::Said(text) if parse(text).ast.is_ok_and(|tree| is_the_shapes_width(&tree)) => Cow::Owned(format!("({text})")),
            _ => Cow::Borrowed(self.text()),
        }
    }

    /// The block of a label that is one word.
    pub(super) fn or_the_text(&self) -> String {
        let last = if *self == Own::Shape { "Width*1" } else { self.text() };
        format!("IF({NO_BLANK},MAX({},{OF_THE_TEXT}),{last})", self.compared())
    }

    /// The block of any other label, whose words need `inches`.
    pub(super) fn or_inches(&self, inches: f64) -> String {
        format!("MAX({},{inches} in)", self.compared())
    }

    /// The pin in the block that keeps its words at `side` while the pin on the shape stays in the middle of the label's own block.
    pub(super) fn pin(&self, side: Side) -> String {
        match side {
            Side::Left => format!("({})*0.5", self.text()),
            Side::Middle => MIDDLE.to_owned(),
            Side::Right => format!("TxtWidth-({})*0.5", self.text()),
        }
    }
}

/// The side of the shape at which the words of `side` start where the block is mirrored left to right: the whole block is mirrored with the shape, and the words are read from the left in it.
pub(super) fn turned_over(side: Side, mirrored: bool) -> Side {
    match side {
        Side::Left if mirrored => Side::Right,
        Side::Right if mirrored => Side::Left,
        side => side,
    }
}

/// The pin on the shape and the pin in the block of R44, for the shape's own box.
pub(super) fn pins_of_the_box(side: Side) -> Option<(&'static str, &'static str)> {
    match side {
        Side::Left => Some(("Width*0", "TxtWidth*0")),
        Side::Middle => None,
        Side::Right => Some(("Width*1", "TxtWidth*1")),
    }
}

/// Whether two formulas say the same, however they are spelled.
pub(super) fn same(formula: &Formula, text: &str) -> bool {
    matches!((&formula.ast, &parse(text).ast), (Ok(a), Ok(b)) if a == b)
}

/// Whether the tree is the name `Width` alone, which a formula may set in brackets.
fn is_the_shapes_width(tree: &Expr) -> bool {
    print(tree) == "Width"
}

/// The text of the first argument of the `MAX` in `source`, which is the whole formula, or the second argument of an `IF` that asks whether the words hold a blank.
fn first_argument(source: &str, one_word: bool) -> Option<&str> {
    // The bracket before it is the first one, or the one behind those of `IF`, `ISERR`, `FIND` and `SHAPETEXT`.
    let (open, _) = source.match_indices('(').nth(if one_word { 4 } else { 0 })?;
    let rest = source.get(open + 1..)?;
    // The comma behind it is the last one, or the last one before the measure of the text.
    let until = if one_word { rest.find("TEXTWIDTH")? } else { rest.len() };
    rest.get(..until)?.rsplit_once(',').map(|(text, _)| text)
}

/// The label's own block that the first argument of the `MAX` in `source` says, `tree` as it was read: its text as it stands there. Another program may have written the formula so that the text is
/// not found, and then it is what the tree prints.
fn own_in(source: &str, tree: &Expr, one_word: bool) -> Own {
    let written = first_argument(source, one_word).filter(|text| parse(text).ast.is_ok_and(|read| read == *tree));
    let text = written.map_or_else(|| print(tree), str::to_owned);
    if !is_the_shapes_width(tree) {
        return Own::Said(text);
    }
    let in_brackets = text.trim().strip_prefix('(').and_then(|rest| rest.strip_suffix(')'));
    in_brackets.map_or(Own::Shape, Own::said)
}

/// The label's own block, when `formula` is one of the two that make it wider. `None` for any other.
pub(super) fn own_width(formula: &Formula) -> Option<Own> {
    let Ok(Expr::Call(call)) = &formula.ast else { return None };
    let (widest, one_word) = match call.args.as_slice() {
        [_, Some(Expr::Call(widest)), _] if call.is("IF") => (widest, true),
        _ => (call, false),
    };
    let [Some(own), Some(most)] = widest.args.as_slice() else { return None };
    if !widest.is("MAX") {
        return None;
    }
    let own = own_in(&formula.source, own, one_word);
    let ours = if one_word { same(formula, &own.or_the_text()) } else { matches!(most, Expr::Number(_)) };
    ours.then_some(own)
}

/// Whether a `TxtLocPinX` cell with the formula `text` has the pin in the middle of the block, which a cell that is not there says too.
pub(super) fn is_in_the_middle(text: &str) -> bool {
    same(&parse(text), MIDDLE)
}

/// Whether the formula `text` of a pin in the middle of the block is the one an open writes when it takes off a block that stands at a side.
pub(super) fn is_written_again(text: &str) -> bool {
    text == MIDDLE
}

/// A length cell with the formula `text`, in the unit the shape's own cell of that name is shown in.
pub(super) fn length(shape: &Shape, name: &str, text: &str, value: f64) -> Cell {
    let unit = shape.sheet.cell(name).and_then(|cell| cell.unit.as_deref()).unwrap_or("IN");
    Cell::with_formula(text, Some(Value::number9(value))).with_unit(unit)
}

/// The formula a shape's own cell holds.
fn formula_of<'a>(shape: &'a Shape, name: &str) -> Option<&'a Formula> {
    match &shape.sheet.cell(name)?.formula {
        FormulaSlot::Local(formula) => Some(formula),
        _ => None,
    }
}

/// `shape` with its own block again, or `None` when it has no wider one. `number` works a formula out on the shape.
pub(super) fn taken_off(shape: &Shape, number: &mut dyn FnMut(&str) -> Option<f64>) -> Option<Shape> {
    let own = own_width(formula_of(shape, "TxtWidth")?)?;
    let was = number(own.text())?;
    let is = |name: &str, text: &str| formula_of(shape, name).is_some_and(|formula| same(formula, text));
    let of_the_box = |side: Side| pins_of_the_box(side).is_some_and(|(on_shape, in_block)| is("TxtPinX", on_shape) && is("TxtLocPinX", in_block));
    let mut copy = shape.clone();
    let mut sheet = copy.counted_sheet();
    match &own {
        Own::Shape => {
            sheet.remove_cell(&CellAddr::direct("TxtWidth"));
        }
        Own::Said(text) => {
            let cell = match parse(text).ast {
                Ok(Expr::Number(_)) => Cell { formula: FormulaSlot::Absent, ..length(shape, "TxtWidth", text, was) },
                _ => length(shape, "TxtWidth", text, was),
            };
            sheet.set_cell(&CellAddr::direct("TxtWidth"), cell).ok()?;
        }
    }
    if own == Own::Shape && (of_the_box(Side::Left) || of_the_box(Side::Right)) {
        sheet.remove_cell(&CellAddr::direct("TxtPinX"));
        sheet.remove_cell(&CellAddr::direct("TxtLocPinX"));
    } else if let Some(text) = formula_of(shape, "TxtLocPinX").map(|formula| &*formula.source).filter(|text| is_in_the_middle(text)) {
        sheet.set_cell(&CellAddr::direct("TxtLocPinX"), length(shape, "TxtLocPinX", text, was * 0.5)).ok()?;
    } else if [Side::Left, Side::Right].into_iter().any(|side| is("TxtLocPinX", &own.pin(side))) {
        sheet.set_cell(&CellAddr::direct("TxtLocPinX"), length(shape, "TxtLocPinX", MIDDLE, was * 0.5)).ok()?;
    }
    Some(copy)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/across/long_words/formats/tests.rs"]
mod tests;
