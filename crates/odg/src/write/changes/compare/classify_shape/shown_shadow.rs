//! The edit of a style that writes the shadow a shape of the file shows now, after its master, its style sheet and its page's default.

use super::Pair;
use crate::write::WriteWork;
use crate::write::elements::groups;
use crate::write::elements::own::Tier2Delta;
use crate::write::styling::stylemap::{CellVal, StyleEdit};
use crate::write::styling::{fx, shadow};

/// Whether the save writes the shadow of the shape, and the edit of its style with it: where a shadow cell of its own changed, and **where the shape shows another shadow with its own cells as they
/// were**, because its page, its master or its style sheet changed, and where a reader would leave a cell of it out (`delta`). No cell of the shape says that one, so DiaCraft's data then says that the shape holds none of what the style says.
pub(in crate::write::changes::compare) fn shown_shadow(
    pair: &Pair<'_>,
    style: Option<StyleEdit>,
    delta: Option<&Tier2Delta>,
    work: &mut WriteWork,
) -> (bool, Option<StyleEdit>) {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    let own = shadow::differs(&b.sheet, &d.sheet) || delta.is_some_and(|delta| !delta.shadow_left_out.is_empty());
    let asked = pair.shadows.asks(b, d);
    // A group's shadow is not the element's: its figure has it, and its entry carries its cells.
    if pair.is_group() {
        return (false, if own { of_a_group(pair, style, work) } else { style });
    }
    if !(own || asked) {
        return (false, style);
    }
    let Some(at) = pair.places.at(pair.page, d.id) else { return (own, style) };
    let followed = if asked { pair.shadows.followed(pair, &at, work) } else { None };
    if !own && followed.is_none() {
        return (false, style);
    }
    let written = pair.shadows.written(pair, &at, work);
    let mut edit = style.unwrap_or_default();
    match followed {
        Some(now) => shadow::edit_followed(&b.sheet, &now, written, &mut edit),
        None => shadow::edit(Some(&b.sheet), &written, &mut edit),
    }
    (true, (!edit.is_empty()).then_some(edit))
}

/// The edit `style` of the style that a group names, one or more of whose shadow cells changed: `draw:shadow` says hidden while the shadow the group shows is an inner one, whatever gives its type, as
/// the style of a shape does. A group that names no style, and one that holds no shadow, has nothing more to say.
fn of_a_group(pair: &Pair<'_>, style: Option<StyleEdit>, work: &WriteWork) -> Option<StyleEdit> {
    let (b, d) = (pair.base.shape, pair.doc.shape);
    if !groups::names_a_style(b) || !fx::shadow_on(&d.sheet) {
        return style;
    }
    let Some(at) = pair.places.at(pair.page, d.id) else { return style };
    let hidden = fx::inner_shadow(&pair.shadows.written(pair, &at, work));
    let held = || d.sheet.cells.get("ShdwPattern").and_then(|cell| CellVal::of(cell).ok().or_else(|| CellVal::cached(cell)));
    let value = if hidden { Some(fx::hidden_shadow()) } else { held() };
    let Some(value) = value else { return style };
    let mut edit = style.unwrap_or_default();
    edit.changes.retain(|(name, _)| *name != "ShdwPattern");
    edit.shadow_visible = Some(value.number == Some(1.0));
    edit.changes.push(("ShdwPattern", Some(value)));
    Some(edit)
}
