//! The picture of its pattern that a changed shape wears: the picture holds the shape's colors, so a change of any of them or of their transparencies changes which
//! picture the style names, and so does an edit of the pattern, which changes no cell of the shape. The picture is solid: the style says the transparency of the whole fill by
//! `draw:opacity` beside it, and DiaCraft's data holds both cells.

use diacraft_doc::{CellAddr, CellName, Sheet, SheetRef, Value};

use super::super::Pair;
use crate::write::elements::own::{self, Said};
use crate::write::splice::styles::tiles;
use crate::write::styling::fx;
use crate::write::styling::stylemap::{CellVal, StyleEdit};

/// The cells a picture depends on.
const OF_THE_PICTURE: [&str; 5] = ["FillPattern", "FillForegnd", "FillForegndTrans", "FillBkgnd", "FillBkgndTrans"];
/// The ones of them that the picture and its style say together, not the cells' own attributes.
const IN_THE_PIXELS: [&str; 2] = ["FillForegndTrans", "FillBkgndTrans"];
/// The transparency that `draw:opacity` says.
const SHARE: &str = "FillForegndTrans";

/// `style` for the shape of `pair`, with the picture it now wears, or the transparency back in its attribute when it wears none any more.
pub(in super::super) fn follow(pair: &Pair<'_>, style: Option<StyleEdit>, delta: &mut Option<own::Tier2Delta>) -> Option<StyleEdit> {
    let (was, now) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    // (A shape takes from its style what it does not hold.)
    let is_edited = tiles::is_edited(pair.page.id, pair.doc.shape.id);
    if !is_edited && was.links.fill == now.links.fill && OF_THE_PICTURE.iter().all(|name| was.cells.get(*name) == now.cells.get(*name)) {
        return style;
    }
    match worn(pair, now) {
        Some(fill) => Some(dressed(style.unwrap_or_default(), (fill, is_edited), (was, now), delta)),
        None if was_a_tile(was) => Some(undressed(pair, style.unwrap_or_default(), delta)),
        None => style,
    }
}

/// The picture the shape wears, where the save was given one.
fn worn(pair: &Pair<'_>, sheet: &Sheet) -> Option<fx::Fill> {
    let at = pair.places.at(pair.page, pair.doc.shape.id)?;
    fx::tile_fill(sheet, &at, pair.doc.shape.id, share_above(pair, sheet).is_some())
}

/// The transparency that the style above the shape gives its fill, where it gives one.
fn share_above(pair: &Pair<'_>, sheet: &Sheet) -> Option<f64> {
    let above = SheetRef::Style(sheet.links.fill.unwrap_or(0));
    let found = pair.resolver.resolve(&above, &CellAddr::direct(SHARE))?;
    found.value.cell?.value.as_ref()?.number().filter(|share| *share > 0.0)
}

fn dressed(mut edit: StyleEdit, (fill, is_edited): (fx::Fill, bool), (was, now): (&Sheet, &Sheet), delta: &mut Option<own::Tier2Delta>) -> StyleEdit {
    (edit.fx, edit.fx_off, edit.fill_kind) = (Some(fill), None, None);
    edit.changes.retain(|(cell, _)| !IN_THE_PIXELS.contains(cell));
    // What the style of the picture says of the transparency, of which a read makes a cell: a shape that holds no such cell says so in DiaCraft's data.
    let said = fill.said_share();
    let rides = |name: &&str| was.cells.get(*name).is_some() || now.cells.get(*name).is_some() || (said.is_some() && *name == SHARE);
    for name in IN_THE_PIXELS.into_iter().filter(rides) {
        own::carry(delta.get_or_insert_default(), &CellName::new(name), now.cells.get(name));
    }
    if is_edited || said.is_some() || was.links.fill != now.links.fill || was.cells.get(SHARE) != now.cells.get(SHARE) {
        delta.get_or_insert_default().restated.push((SHARE, said.map_or(Said::Nothing, Said::Number)));
    }
    edit
}

fn was_a_tile(sheet: &Sheet) -> bool {
    sheet.cells.get("FillPattern").and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(254.0)
}

/// A fill that is a picture no more says its transparency by `draw:opacity` again, as the cell has it, which the picture's style may have said another way. A shape that takes it from the style above says
/// nothing, where the picture's style may have said it.
fn undressed(pair: &Pair<'_>, mut edit: StyleEdit, delta: &mut Option<own::Tier2Delta>) -> StyleEdit {
    if edit.changes.iter().any(|(cell, _)| *cell == SHARE) {
        return edit;
    }
    let now = &pair.doc.shape.sheet;
    let value = match now.cells.get(SHARE).map(CellVal::of) {
        Some(Ok(value)) => Some(value),
        Some(Err(_)) => return edit,
        None => None,
    };
    let shown = value.as_ref().map_or_else(|| share_above(pair, now), |value| value.number);
    delta.get_or_insert_default().restated.push((SHARE, shown.map_or(Said::Nothing, Said::Number)));
    edit.changes.push((SHARE, value));
    edit
}
