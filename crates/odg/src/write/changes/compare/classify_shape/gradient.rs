//! The gradient that a shape of the file shows and its own cells do not say, when an edit changes it: its pattern, a colour of it, the shape's size, its master, its style or its theme.

use diacraft_doc::{Cell, CellName, SectionKey, Sheet, Value};

use super::Pair;
use crate::ext::native::constant_near;
use crate::write::WriteWork;
use crate::write::elements::own;
use crate::write::styling::fx::{Fill, fill_of};
use crate::write::styling::gradient::{SWITCH, followed as shown_fill};
use crate::write::styling::stylemap::StyleEdit;

/// The style edit `style` of a shape whose fill stays the gradient of the file: a color of the fill that changed beside it makes the fill no plain one ([`own::decide_fill`]).
fn of_the_file(style: Option<StyleEdit>) -> Option<StyleEdit> {
    let mut style = style?;
    style.fill_kind = None;
    (!style.is_empty()).then_some(style)
}

/// The gradient that the cells and the stops of `sheet` itself say.
fn own_gradient(sheet: &Sheet) -> Option<Fill> {
    fill_of(sheet).filter(Fill::is_gradient)
}

/// **The pattern taken out of a shape takes nothing of a gradient that its own cells still say**: the gradient stays the fill of the markup, which is read with a pattern of 1, and the data says that the shape `now` holds none.
fn without_a_pattern(now: &Sheet, style: Option<StyleEdit>, delta: &mut Option<own::Tier2Delta>) -> Option<StyleEdit> {
    let mut edit = style?;
    let taken = edit.changes.iter().position(|(cell, value)| *cell == "FillPattern" && value.is_none());
    if let (Some(at), Some(fill)) = (taken, own_gradient(now)) {
        edit.changes.remove(at);
        (edit.fx, edit.fx_off, edit.fill_kind) = (Some(fill), None, None);
        own::carry(delta.get_or_insert_default(), &CellName::new("FillPattern"), None);
    }
    Some(edit)
}

/// The style edit with the gradient the shape shows now, where its own cells do not say that gradient or did not when the file was read. The cells the markup says otherwise ride in DiaCraft's data
/// (`delta`). An edit that changes nothing of the gradient is given back as it is.
pub(super) fn followed(pair: &Pair<'_>, style: Option<StyleEdit>, delta: &mut Option<own::Tier2Delta>, work: &mut WriteWork) -> Option<StyleEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let key = (pair.page.id, d.id);
    let (before, now) = (shown_fill(&b.sheet, work.shown_before.gradients.get(&key)), shown_fill(&d.sheet, work.shown.gradients.get(&key)));
    if (before.is_none() && now.is_none()) || pair.is_group() || d.sheet.cell("ShapeRouteStyle").is_some() {
        if b.sheet.cells.contains_key(SWITCH) && !d.sheet.cells.contains_key(SWITCH) && !pair.is_group() {
            delta.get_or_insert_default().plain_fill = true;
        }
        return if pair.is_group() { style } else { without_a_pattern(&d.sheet, style, delta) };
    }
    match now {
        Some(fill) => {
            let said = |edit: &StyleEdit| edit.fx_off.is_some() || edit.changes.iter().any(|(c, _)| matches!(*c, "FillPattern" | SWITCH));
            // (A switch that is off is none to a plain fill, and no change of it is an edit; the markup of a gradient gives one that is on, so that the data has to say it.)
            let switched = d.sheet.cells.contains_key(SWITCH) && !b.sheet.cells.contains_key(SWITCH);
            if before.or_else(|| own_gradient(&b.sheet)) == Some(fill) && !switched && !style.as_ref().is_some_and(said) {
                return of_the_file(style);
            }
            let mut edit = style.unwrap_or_default();
            (edit.fx, edit.fx_off, edit.fill_kind) = (Some(fill), None, None);
            edit.changes.retain(|(c, _)| !matches!(*c, "FillPattern" | SWITCH));
            let delta = delta.get_or_insert_default();
            for name in ["FillPattern", SWITCH] {
                own::carry(delta, &CellName::new(name), d.sheet.cells.get(name));
            }
            own::fx_over_stand_in(&d.sheet, fill, delta);
            // The stops the reader makes of the markup are no rows of a shape that holds none.
            let rows = SectionKey::new("FillGradient", None);
            if d.sheet.section(&rows).is_none() {
                delta.removed_sections.push(rows);
            }
            Some(edit)
        }
        // The gradient is the shape's own now, which the edit of its cells says.
        None if own_gradient(&d.sheet).is_some() => without_a_pattern(&d.sheet, style, delta),
        None => {
            let own_pattern = d.sheet.cell("FillPattern").and_then(|c| c.value.as_ref()).and_then(Value::number);
            let pattern = own_pattern.or_else(|| pair.fill_number("FillPattern", &mut work.cells_compared));
            let mut edit = style.unwrap_or_default();
            edit.fx_off = Some(if pattern == Some(0.0) { "none" } else { "solid" });
            // The data said that the shape holds no switch beside the one the gradient gave: a switch at 0 is what the plain fill gives. A shape that holds none, as one whose quick style is undone, is said to
            // hold none beside it.
            let off = Cell::constant(Value::from_text("0"));
            let switch = d.sheet.cells.get(SWITCH).map(|cell| if constant_near(Some(cell), 0.0) { &off } else { cell });
            let delta = delta.get_or_insert_default();
            own::carry(delta, &CellName::new(SWITCH), switch);
            delta.plain_fill = switch.is_none();
            Some(edit)
        }
    }
}
