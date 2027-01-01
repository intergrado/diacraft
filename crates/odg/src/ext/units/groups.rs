//! The `units` of a group: its lengths to which the markup gives another unit, on its entry of the document
//! file in a package and on the automatic style of its own in a flat drawing. The reader measures a group by its members, in the units of the first, and one with a face and no kept frame by the
//! face, which a save writes in the unit of the page.

use diacraft_doc::{Document, Owner, Page, Shape, Sheet};

use super::members::{Members, Sides};
use super::written::{named, spelled};
use super::{Of, Unit, Units, entries, lengths};
use crate::read::values::units::LenUnit;
use crate::write::elements::groups::{KeptFrame, holds_text};
use crate::write::elements::own::stands_nowhere;
use crate::write::markup::lengths::unit_of_suffix;

/// The data of the own style of the group `shape` of the page `owner`: its kept frame and, in a flat drawing, which has no document file, its
/// `units`. `styled` says that the group's style cells are written natively.
pub(crate) fn flat_style_data(
    kept: Option<KeptFrame>,
    (shape, owner): (&Shape, Owner),
    (flat, doc): (bool, &Document),
    styled: bool,
) -> Vec<(String, String)> {
    let by_its_face = kept.is_none() && holds_text(shape);
    let mut data = kept.map(|frame| frame.attrs()).unwrap_or_default();
    let page = match owner {
        Owner::Page(id) if flat => doc.page(id),
        _ => None,
    };
    if let Some(page) = page {
        let none = Sheet::default();
        let native = if styled { &*shape.sheet } else { &none };
        entries::put_attr(&of_group(shape, native, page, &Members::default(), by_its_face), &mut data);
    }
    data
}

/// The list for the group `shape` of `page`. A frame or glue cell is named where its unit is not the one the markup gives the first member, and
/// where it is not the member's own, which the member's `units` give back. `native` holds the cells the group's own style says, and `members` the
/// units the file has for the first members whose own data do not say them. One that the reader measures by its face (`by_its_face`) is named for the face too: another program that takes the words
/// away leaves the members.
pub(crate) fn of_group(shape: &Shape, native: &Sheet, page: &Page, members: &Members, by_its_face: bool) -> Units {
    let first = first_member(shape);
    let write = written_unit(&page.sheet);
    let mut markup = members.markup(page.id, first, &write).to_vec();
    if by_its_face {
        markup.push((write.clone(), write));
    }
    against(shape, native, page, &markup, &own_units(first))
}

/// The part of [`of_group`]'s list that the reader has need of: the lengths of the group whose unit is not the one it measures the group in, of the first member's own cells or of the face. The list of
/// a member whose element is in a third unit names every length, whatever its cells say, so **two models whose lists are the same may still need another entry**: one unit typed on the member, or
/// words that come to the group or leave it, give the group's lengths another where no entry says them.
pub(crate) fn beside_the_markup(shape: &Shape, native: &Sheet, page: &Page, by_its_face: bool) -> Units {
    let measured = if by_its_face {
        let write = written_unit(&page.sheet);
        (Some(write.clone()), Some(write))
    } else {
        own_units(first_member(shape))
    };
    against(shape, native, page, &[], &measured)
}

/// The list for the group `shape`, whose first member or face the markup may give the units `markup`, beside `measured`, those the reader measures it in.
fn against(shape: &Shape, native: &Sheet, page: &Page, markup: &[Sides], measured: &(Option<Unit>, Option<Unit>)) -> Units {
    let write = written_unit(&page.sheet);
    let frame = |model: &Unit, vertical: bool| {
        let measured = if vertical { &measured.1 } else { &measured.0 };
        let mut markup = markup.iter().map(|sides| if vertical { &sides.1 } else { &sides.0 });
        markup.find(|unit| !lengths::same(model, unit)).cloned().unwrap_or_else(|| measured.clone().unwrap_or_default())
    };
    let own = |name: &str| {
        if lengths::stands_alone(Of::Shape, name) {
            let model = shape.sheet.cells.get(name)?.unit.clone();
            return Some(frame(&model, matches!(name, "PinY" | "Height" | "LocPinY")));
        }
        // A style cell is written in its own unit where a length can spell it, and else in the page's.
        Some(spelled(&native.cells.get(name)?.unit).unwrap_or_else(|| write.clone()))
    };
    lengths::list(&shape.sheet, Of::Shape, own, |section, at, name| {
        let held = section.name.as_str() == "Connection" && native.sections.iter().any(|s| s.name == section.name);
        let model = section.rows.get(at).filter(|_| held)?.cells.get(name)?.unit.clone();
        Some(frame(&model, name == "Y"))
    })
}

/// The shape by which the reader measures the group `shape`: its first member that stands somewhere, and that of a group among them. The group itself
/// where it has none.
pub(super) fn first_member(shape: &Shape) -> &Shape {
    let mut first = shape;
    while let Some(member) = first.children.iter().find(|member| !member.del && !stands_nowhere(member)) {
        first = member;
    }
    first
}

/// The unit a save writes a new length of a page in: the one its width shows, else centimetres.
pub(super) fn written_unit(page: &Sheet) -> Unit {
    page.cells.get("PageWidth").and_then(|width| spelled(&width.unit)).unwrap_or_else(|| named(LenUnit::Cm))
}

/// The units the markup gives the `Width` and `Height` of `shape`: those its element was read with, else, of a shape read from an `.odg`, its cells',
/// else the one a new length is written in.
pub(super) fn markup_units(shape: &Shape, write: &Unit) -> Sides {
    let odf = shape.ext.get().map(|data| &data.odf);
    let held = |names: [&str; 2]| names.iter().find_map(|name| odf?.units.get(name)).and_then(unit_of_suffix).map(named);
    let read = odf.is_some_and(|odf| !odf.held.is_empty());
    let (width, height) = if read { own_units(shape) } else { (None, None) };
    let width = held(["svg:width", "svg:x1"]).or(width).unwrap_or_else(|| write.clone());
    (width, held(["svg:height", "svg:y1"]).or(height).unwrap_or_else(|| write.clone()))
}

/// The units of the `Width` and `Height` of `shape`, or of its `BeginX` for one with neither, where a length can spell them: those the reader
/// measures a group round it in. A side with neither is `None`.
fn own_units(shape: &Shape) -> (Option<Unit>, Option<Unit>) {
    let unit = |name: &str| spelled(&shape.sheet.cells.get(name)?.unit);
    (unit("Width").or_else(|| unit("BeginX")), unit("Height").or_else(|| unit("BeginX")))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/units/groups/tests.rs"]
mod tests;
