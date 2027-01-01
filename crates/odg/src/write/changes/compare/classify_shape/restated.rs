//! What the markup says of a cell once a save writes the attribute of another anew.

use diacraft_doc::{FormulaSlot, Sheet};

use crate::write::elements::own::{Said, Tier2Delta};
use crate::write::styling::fx::Fill;
use crate::write::styling::gradient::SWITCH;
use crate::write::styling::stylemap::{MARGINS, StyleEdit};

/// The pattern of a fill.
const PATTERN: &str = "FillPattern";

/// The number and the size of each line end.
pub(super) const ENDS: [(&str, &str); 2] = [("BeginArrow", "BeginArrowSize"), ("EndArrow", "EndArrowSize")];

/// The size of a line end that nothing says.
const MEDIUM: f64 = 2.0;

/// What a shape holds of a cell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Held {
    Nothing,
    /// A plain value.
    Value,
    /// A formula, its own or one it takes from above.
    Formula,
}

/// What an edit writes of a fill.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Kind {
    /// A gradient, which takes the place of any other kind that the edit says (`StyleEdit::fx_ops`).
    Gradient,
    /// No fill.
    Empty,
    /// A fill of one color.
    Plain,
    /// The kind that this number of the pattern gives, or none of the style's own any more.
    Pattern(Option<f64>),
    Unwritten,
}

/// **A cell that DiaCraft's data carries, for it holds a formula, is judged by the markup, and `edit` may write that markup for another cell**: the arrow of a line end has the size in it, the four margins are written together, and the kind of a fill says
/// the pattern and whether there is a gradient. A theme that takes an arrow away, or a color set over the gradient of a theme, does so, and the cell itself is as it was. `delta` notes what the markup says of each such
/// cell of `sheet` now.
///
/// **A cell is in the data without a formula too**: a pattern that no attribute says (a hatch of 2 to 24, one of the gradients of 25 to 40), a switch that the markup gives and the shape does not hold, which the data says is gone,
/// and the size of another program's marker beside a new weight. `in_data` says that the shape has data that may hold cells so: they are noted whatever `sheet` holds of them, and the note is for the cells that the data has.
///
/// The note is of what the attribute says, whatever the style above the shape gives as well ([`MarkupCell`](crate::ext::tier3::MarkupCell)).
pub(super) fn cells(edit: &StyleEdit, sheet: &Sheet, in_data: bool, delta: &mut Option<Tier2Delta>) {
    let held = |cell: &str| match sheet.cells.get(cell).map(|held| &held.formula) {
        None => Held::Nothing,
        Some(FormulaSlot::Absent) => Held::Value,
        Some(_) => Held::Formula,
    };
    let mut note = |cell: &'static str, said: Option<Said>, in_data: bool| {
        if let Some(said) = said.filter(|_| in_data || held(cell) == Held::Formula) {
            delta.get_or_insert_default().restated.push((cell, said));
        }
    };
    let changed = |cell: &str| edit.changes.iter().find(|(name, _)| *name == cell).map(|(_, value)| value.as_ref().and_then(|value| value.number));
    for (arrow, size) in ENDS {
        let shown = |cell: &str| changed(cell).unwrap_or_else(|| edit.line.iter().find(|(name, _)| *name == cell).map(|(_, number)| *number));
        let is_written = changed(arrow).is_some() || changed(size).is_some();
        note(size, of_a_size(is_written, shown(arrow), shown(size)), in_data);
    }
    let is_written = MARGINS.iter().any(|(name, _)| changed(name).is_some());
    for (name, _) in MARGINS {
        let written = edit.margins.iter().find(|(held, _)| *held == name).and_then(|(_, value)| value.as_ref());
        note(name, of_a_margin(is_written, written.and_then(|value| value.number)), in_data);
    }
    let kind = kind_of(edit);
    let [pattern, switch] = of_a_fill(kind, [held(PATTERN), held(SWITCH)]);
    // What a style with no fill of its own shows is noted for a formula alone.
    let in_data = in_data && kind != Kind::Pattern(None);
    note(PATTERN, pattern, in_data);
    note(SWITCH, switch, in_data);
}

/// What `edit` writes of a fill.
fn kind_of(edit: &StyleEdit) -> Kind {
    let pattern = edit.changes.iter().find(|(name, _)| *name == PATTERN).map(|(_, value)| value.as_ref().and_then(|value| value.number));
    match (edit.fx.as_ref().is_some_and(Fill::is_gradient), edit.fx_off.or(edit.fill_kind), pattern) {
        (true, ..) => Kind::Gradient,
        (false, Some("none"), _) => Kind::Empty,
        (false, Some(_), _) => Kind::Plain,
        (false, None, Some(pattern)) => Kind::Pattern(pattern),
        (false, None, None) => Kind::Unwritten,
    }
}

/// Whether `edit` writes anything of a fill.
pub(super) fn writes_a_fill(edit: &StyleEdit) -> bool {
    kind_of(edit) != Kind::Unwritten
}

/// Whether `edit` writes a fill of one color, by its kind or by the number of its pattern.
pub(super) fn writes_a_plain_fill(edit: &StyleEdit) -> bool {
    match kind_of(edit) {
        Kind::Plain => true,
        Kind::Pattern(number) => number == Some(1.0),
        Kind::Gradient | Kind::Empty | Kind::Unwritten => false,
    }
}

/// **A fill written anew over a hatch from above may be read with a color of the shape's own**, that of the plain fill, for the sheet above holds the color of the hatch's lines. The fingerprint of the color that
/// the file's markup gave then says nothing of what the next read finds, so that `delta` has the data keep none: kept, it would take a color of the theme for stale.
pub(super) fn color_over_a_hatch(edit: &StyleEdit, delta: &mut Option<Tier2Delta>) {
    if writes_a_fill(edit) {
        delta.get_or_insert_default().restated.push(("FillForegnd", Said::Unjudged));
    }
}

/// The note of the size of a line end, whose marker the edit writes or not: the line is drawn with the end `arrow` in the size `size`.
fn of_a_size(is_written: bool, arrow: Option<f64>, size: Option<f64>) -> Option<Said> {
    let drawn = arrow.is_some_and(|number| number != 0.0);
    is_written.then(|| if drawn { Said::Number(size.unwrap_or(MEDIUM)) } else { Said::Nothing })
}

/// The note of a margin that is written as `written`, if the edit writes the margins.
fn of_a_margin(is_written: bool, written: Option<f64>) -> Option<Said> {
    is_written.then(|| written.map_or(Said::Nothing, Said::Number))
}

/// The notes of the pattern and of the switch of a fill that the edit writes as `kind`, for a shape that holds `pattern` and `switch` of them.
fn of_a_fill(kind: Kind, [pattern, switch]: [Held; 2]) -> [Option<Said>; 2] {
    let (of_pattern, of_switch) = match kind {
        // A gradient is judged with its stops, and so is the pattern beside it. Its switch is on in the markup, whatever the shape's own says; one that is gone has no fingerprint beside a gradient
        // (`tier3::stale_gradient`).
        Kind::Gradient => (Some(Said::Unjudged), Some(if switch == Held::Nothing { Said::Unjudged } else { Said::Number(1.0) })),
        Kind::Empty => (Some(Said::Number(0.0)), Some(Said::Number(0.0))),
        Kind::Plain => (Some(Said::Number(1.0)), Some(Said::Number(0.0))),
        // A style with no fill of its own shows what is above it, which is not known here.
        Kind::Pattern(None) => (Some(Said::Unjudged), Some(Said::Unjudged)),
        Kind::Pattern(Some(number)) if number == 0.0 || number == 1.0 => (None, Some(Said::Number(0.0))),
        Kind::Pattern(Some(_)) | Kind::Unwritten => (None, None),
    };
    // A pattern that is a plain value and in the data is one that no attribute says (`Display::unjudged`).
    [of_pattern.map(|said| if pattern == Held::Value { Said::Unjudged } else { said }), of_switch]
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/changes/compare/classify_shape/restated/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../../kani-tests/crates/odg/src/write/changes/compare/classify_shape/restated/kani_proofs.rs"]
mod kani_proofs;
