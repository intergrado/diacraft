//! The gradient of a shape of the file that is turned, flipped or stood in another way: another program turns none with its shape, so the definition is laid out for the
//! way the shape stands, and a turn or a flip writes another one.

use diacraft_doc::Sheet;

use super::Pair;
use super::gradient::say;
use crate::write::WriteWork;
use crate::write::elements::own;
use crate::write::styling::fx::{Fill, Stands, fill_of, fill_of_standing};
use crate::write::styling::gradient::followed;
use crate::write::styling::shown_looks::ShownGradient;
use crate::write::styling::stylemap::StyleEdit;

/// The gradient that the shape of `sheet` shows, laid out as it `stands`: its own cells', else the one it is `shown`.
fn gradient_of(sheet: &Sheet, shown: Option<&ShownGradient>, stands: Stands) -> Option<Fill> {
    fill_of_standing(sheet, stands).filter(Fill::is_gradient).or_else(|| followed(sheet, shown, stands).filter(Fill::is_gradient))
}

/// The style edit `style` with the gradient as the shape stands now: a definition that the edit writes is turned as the shape is, and a turn, a flip or a switch that
/// changes the definition writes it. The cells the markup says otherwise ride in DiaCraft's data (`delta`).
pub(super) fn turned_gradient(
    pair: &Pair<'_>,
    style: Option<StyleEdit>,
    delta: &mut Option<own::Tier2Delta>,
    work: &mut WriteWork,
) -> Option<StyleEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if pair.is_group() || d.sheet.cell("ShapeRouteStyle").is_some() || style.as_ref().is_some_and(|edit| edit.fx_off.is_some()) {
        return style;
    }
    let key = (pair.page.id, d.id);
    // (Only a shape that says a gradient or is shown one has one to turn: the styles above are asked for no other.)
    if d.sheet.cell("FillGradientEnabled").is_none() && !work.shown.gradients.contains_key(&key) {
        return style;
    }
    let steps = &mut work.cells_compared;
    let was = Stands::of(pair.base.own_turn, &b.sheet, |name| pair.fill_number(name, steps))
        .with_outline(work.shown_before.gradients.get(&key).and_then(|shown| shown.outline));
    let now = Stands::of(pair.doc.own_turn, &d.sheet, |name| pair.fill_number(name, steps))
        .with_outline(work.shown.gradients.get(&key).and_then(|shown| shown.outline));
    let Some(is) = gradient_of(&d.sheet, work.shown.gradients.get(&key), now) else { return style };
    if style.as_ref().is_some_and(|edit| matches!(edit.fx, Some(Fill::Gradient(_)))) {
        return Some(say(&d.sheet, is, style, delta));
    }
    if gradient_of(&b.sheet, work.shown_before.gradients.get(&key), was) == Some(is) {
        return style;
    }
    // A gradient that does not turn with its shape, and that the file's own definition says, is laid out by another program as it is.
    let is_ours = was.turns || now.turns || (fill_of(&d.sheet).is_some_and(|fill| fill.is_gradient()) && !own::is_files_own(d));
    if !is_ours {
        return style;
    }
    Some(say(&d.sheet, is, style, delta))
}
