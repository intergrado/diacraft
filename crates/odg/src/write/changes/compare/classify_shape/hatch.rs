//! A hatch of another program that a shape of the file shows: the file keeps it while the fill is as it was, and a change of the fill takes its place.

pub(super) mod tile;

use diacraft_doc::{CellAddr, CellName, Held, HeldGroup, Sheet, SheetRef, Value};

use super::Pair;
use super::restated::writes_a_plain_fill;
use crate::read::fill_kind;
use crate::write::changes::compare::Fills;
use crate::write::elements::own;
use crate::write::styling::fx::{Fill, HatchKey, hatch_form};
use crate::write::styling::stylemap::{CellVal, StyleEdit, is_colour};

/// The cells of the fill whose change takes the place of the hatch: its pattern, the colour of its lines, and the switch of a gradient.
const FILL: [&str; 3] = ["FillPattern", "FillForegnd", "FillGradientEnabled"];

/// Whether the fill that the values `own` and those of the styles above `sheet` say is another program's hatch; `None` where none says a fill. The kind and the name are each that of the nearest that says it.
fn foreign_hatch<'h>(fills: &Fills<'h>, own: &'h [Held], sheet: &Sheet, steps: &mut u64) -> Option<bool> {
    let (mut kind, mut name, mut found) = (None, None, false);
    let mut take = |held: &'h [Held]| {
        if let Some(fill) = held.iter().find(|h| h.group == HeldGroup::Fill && h.attrs.get("draw:opacity-name").is_none()) {
            found = true;
            kind = fill_kind(kind, || fill.attrs.get("draw:fill"));
            name = name.or_else(|| fill.attrs.get("draw:fill-hatch-name"));
        }
        kind.is_some_and(|kind| kind != "hatch" || name.is_some())
    };
    if !take(own) {
        fills.walk_above(sheet, &mut take, steps);
    }
    found.then(|| kind == Some("hatch") && name.is_none_or(|n| HatchKey::of_name(n).is_none()))
}

/// Whether a style above the shape's own says another program's hatch.
pub(super) fn is_above(pair: &Pair<'_>, steps: &mut u64) -> bool {
    foreign_hatch(pair.fills, &[], &pair.doc.shape.sheet, steps).unwrap_or(false)
}

/// Whether the fill pattern `n` is one a hatch is read as.
fn is_of_a_hatch(n: f64) -> bool {
    (1..=24u8).any(|pattern| hatch_form(pattern).is_some() && (f64::from(pattern) - n).abs() < 1e-9)
}

/// The style edit of a shape whose fill, as the file holds it, is another program's hatch that DiaCraft shows as one of its patterns: **a change of the pattern or of the colour of its lines takes the
/// place of the hatch**, the file then filled in the colour of the lines, or with nothing for no pattern, as for a hatch set on a shape of a file. The cells the hatch gave that the new
/// markup does not ride in DiaCraft's data (`delta`). Any other edit is given back as it is.
pub(super) fn replaced(pair: &Pair<'_>, style: Option<StyleEdit>, delta: &mut Option<own::Tier2Delta>, steps: &mut u64) -> Option<StyleEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if pair.is_group() || FILL.iter().all(|name| b.sheet.cells.get(*name) == d.sheet.cells.get(*name)) {
        return style;
    }
    let number = |sheet: &diacraft_doc::Sheet, steps: &mut u64| {
        let own = sheet.cell("FillPattern").and_then(|c| c.value.as_ref()).and_then(Value::number);
        own.or_else(|| pair.fills.number(sheet, "FillPattern", steps))
    };
    // A pattern of a hatch: the file's fill is one that the reader found (a hatch it did not find is read as a plain fill).
    if !number(&b.sheet, steps).is_some_and(is_of_a_hatch) {
        return style;
    }
    let own_held = b.ext.get().map(|slot| slot.odf.held.as_slice()).unwrap_or_default();
    if !foreign_hatch(pair.fills, own_held, &b.sheet, steps).unwrap_or(false) {
        return style;
    }
    let pattern = number(&d.sheet, steps);
    let mut edit = style.unwrap_or_default();
    // A gradient of DiaCraft's own says the fill by its own attributes, which take the place of the hatch by themselves. A plain fill in its place would leave `FillGradientEnabled` with no attribute to
    // say it, and the save would be refused.
    let gradient = edit.fx.as_ref().is_some_and(Fill::is_gradient);
    if !gradient {
        (edit.fx, edit.fill_kind, edit.fx_off) = (None, None, Some(if pattern == Some(0.0) { "none" } else { "solid" }));
    }
    let delta = delta.get_or_insert_default();
    // The colour of the lines is the colour of the fill now, in the place of the ground's (a style of no fill holds its colour too).
    if !gradient
        && !edit.changes.iter().any(|(c, _)| *c == "FillForegnd")
        && let Some(cell) = d.sheet.cells.get("FillForegnd")
    {
        // The attribute holds the colour the cell shows, where it holds one: a theme's formula that was never worked out holds the word for the theme's value.
        let shown = CellVal::of(cell).ok().or_else(|| CellVal::cached(cell)).filter(|value| is_colour(&value.text));
        // A colour of a formula, and one that no attribute holds, is said by the data.
        if shown.is_none() || CellVal::of(cell).is_err() {
            own::carry(delta, &CellName::new("FillForegnd"), Some(cell));
        }
        if let Some(value) = shown {
            edit.changes.push(("FillForegnd", Some(value)));
        }
    }
    // A pattern that the plain fill does not say, and the ground of the hatch, which the new markup says nothing of.
    edit.changes.retain(|(c, _)| *c != "FillPattern" || matches!(pattern, Some(0.0 | 1.0)));
    for name in ["FillPattern", "FillBkgnd", "FillBkgndTrans"] {
        if name != "FillPattern" || !matches!(pattern, Some(0.0 | 1.0)) {
            own::carry(delta, &CellName::new(name), d.sheet.cells.get(name));
        }
    }
    Some(edit)
}

/// **A plain fill written over a style with another program's hatch says its colour.** That style names the hatch and the colour of its ground, so a shape whose own style only says `draw:fill="solid"`
/// would be filled in the colour of the ground, and not in the one that its cells give.
pub(super) fn plain_fill_colour(pair: &Pair<'_>, style: Option<StyleEdit>, steps: &mut u64) -> Option<StyleEdit> {
    let mut edit = style?;
    let said = edit.changes.iter().any(|(cell, value)| *cell == "FillForegnd" && value.is_some());
    if pair.is_group() || !writes_a_plain_fill(&edit) || said || !is_above(pair, steps) {
        return Some(edit);
    }
    let colour = pair.places.at(pair.page, pair.doc.shape.id).and_then(|at| {
        let cell = pair.resolver.resolve_or_root(&SheetRef::Shape(at), &CellAddr::direct("FillForegnd"))?.value.cell?;
        CellVal::of(cell).ok().or_else(|| CellVal::cached(cell)).filter(|value| is_colour(&value.text))
    });
    if let Some(colour) = colour {
        edit.changes.retain(|(cell, _)| *cell != "FillForegnd");
        edit.changes.push(("FillForegnd", Some(colour)));
    }
    Some(edit)
}
