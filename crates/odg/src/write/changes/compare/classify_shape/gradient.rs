//! The gradient that a shape of the file shows and its own cells do not say, when an edit changes it: its pattern, a colour of it, the shape's size, its master, its style or its theme.

use diacraft_doc::{Cell, CellName, Held, HeldGroup, SectionKey, Sheet, Value};

use super::Pair;
use crate::ext::native::constant_near;
use crate::write::WriteWork;
use crate::write::elements::own::{self, Said};
use crate::write::styling::fx::{Fill, Stands, fill_of};
use crate::write::styling::gradient::{SWITCH, followed as shown_fill};
use crate::write::styling::see_through;
use crate::write::styling::stylemap::StyleEdit;

/// The share of one color of a fill.
const SHARE: &str = "FillForegndTrans";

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

/// Whether the shape has the switch of a gradient on: by its own cell, and by what is above it where it holds none. **A cell of its own that holds no number hides what is above the shape** (the word for the theme's value,
/// after a default fill): the switch is then on where the shape shows a gradient, whatever the style above it says.
pub(super) fn is_on(pair: &Pair<'_>, work: &mut WriteWork) -> bool {
    let d = pair.doc.shape;
    let is_set = |number: f64| number != 0.0;
    match d.sheet.cells.get(SWITCH) {
        Some(own) => match own.value.as_ref().and_then(Value::number) {
            Some(number) => is_set(number),
            None => work.shown.gradients.contains_key(&(pair.page.id, d.id)),
        },
        None => pair.fill_number(SWITCH, &mut work.cells_compared).is_some_and(is_set),
    }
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
    // (Laid out for a shape as it stands upright: [`super::turned_gradient`] turns what is written.)
    let shown = |sheet: &Sheet, shown| shown_fill(sheet, shown, Stands::UPRIGHT);
    let (before, now) = (shown(&b.sheet, work.shown_before.gradients.get(&key)), shown(&d.sheet, work.shown.gradients.get(&key)));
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
            Some(say(&d.sheet, fill, style, delta))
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

/// The style edit `style` with the gradient `fill` that the shape of `sheet` shows, and what the reader makes of its markup over the shape's own cells, which DiaCraft's data says.
pub(super) fn say(sheet: &Sheet, fill: Fill, style: Option<StyleEdit>, delta: &mut Option<own::Tier2Delta>) -> StyleEdit {
    let mut edit = style.unwrap_or_default();
    (edit.fx, edit.fx_off, edit.fill_kind) = (Some(fill), None, None);
    edit.changes.retain(|(c, _)| !matches!(*c, "FillPattern" | SWITCH));
    let delta = delta.get_or_insert_default();
    for name in ["FillPattern", SWITCH] {
        own::carry(delta, &CellName::new(name), sheet.cells.get(name));
    }
    own::fx_over_stand_in(sheet, fill, delta);
    // The stops the reader makes of the markup are no rows of a shape that holds none.
    let rows = SectionKey::new("FillGradient", None);
    if sheet.section(&rows).is_none() {
        delta.removed_sections.push(rows);
    }
    edit
}

/// Whether the shape's own style holds another program's gradient of transparency.
fn has_gradient_of_transparency(held: &[Held]) -> bool {
    held.iter().any(|h| h.group == HeldGroup::Fill && h.attrs.get("draw:opacity-name").is_some())
}

/// **A gradient whose stops are all alike says their see-through as `draw:opacity`**, where the stops have changed or the edit writes the share of one color: that
/// share then rides in DiaCraft's data. A gradient that is turned off says the share of one color again. Stops of different shares keep the attribute that the file
/// holds, and another program's gradient of transparency stays as it is.
pub(super) fn opacity_follows(
    pair: &Pair<'_>,
    style: Option<StyleEdit>,
    delta: &mut Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<StyleEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let held = d.ext.get().map(|slot| slot.odf.held.as_slice()).unwrap_or_default();
    if pair.is_group() || has_gradient_of_transparency(held) {
        return style;
    }
    let key = (pair.page.id, d.id);
    let (was, now) = (work.shown_before.gradients.get(&key), work.shown.gradients.get(&key));
    let is_gradient = |sheet: &Sheet, shown| shown_fill(sheet, shown, Stands::UPRIGHT).is_some() || own_gradient(sheet).is_some();
    let (gradient_was, gradient_is) = (is_gradient(&b.sheet, was), is_gradient(&d.sheet, now));
    if !gradient_was && !gradient_is {
        return style;
    }
    let before = if gradient_was { see_through::of(&b.sheet, was) } else { None };
    let own_share = d.sheet.cell(SHARE).and_then(|c| c.value.as_ref()).and_then(Value::number);
    let one_color = own_share.or_else(|| pair.fill_number(SHARE, &mut work.cells_compared)).unwrap_or(0.0);
    let share = if gradient_is { see_through::of(&d.sheet, now) } else { Some(one_color) };
    let Some(share) = share else { return style };
    let stops_changed = gradient_was && !before.is_some_and(|before| see_through::same(before, share));
    let written = style.as_ref().is_some_and(|edit| edit.fx.is_some() || edit.changes.iter().any(|(c, _)| *c == SHARE));
    if !(stops_changed || written && !see_through::same(share, one_color)) {
        return style;
    }
    let mut edit = style.unwrap_or_default();
    edit.changes.retain(|(c, _)| *c != SHARE);
    edit.changes.push((SHARE, Some(see_through::cell_value(share))));
    let delta = delta.get_or_insert_default();
    // The attribute gives a read a share of one color: a shape that holds none, or another one, says so in DiaCraft's data.
    if !d.sheet.cells.contains_key(SHARE) || !see_through::same(share, one_color) {
        own::carry(delta, &CellName::new(SHARE), d.sheet.cells.get(SHARE));
    }
    delta.restated.push((SHARE, Said::Number(share)));
    Some(edit)
}
