//! What differs for a master that has a drawing scale of its own. On a page that has one too it keeps its real size, so its
//! lengths in drawing units are those of a drop on a page at its own scale, and its lengths on paper go by the ratio of the two pages. A picture is
//! drawn at paper scale, so its pair is the page without a scale, on which the master is antiscaled to the same size on paper.

use diacraft_doc::{CellAddr, Document, Owner, Resolver, RowKey, Sheet, SheetRef, Value};
use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use super::{drop_on, first_page, master_scale, page_at};
use crate::draw::shapes::edit::{doc, id_of};
use crate::run;

/// The stencils whose masters, in the US units the sweeps run in, have their size on paper by a formula over the page's scale
/// (`stencil::drop_sizes::page_formula`): their lengths are the same on paper on a page within the range too.
const PAPER_SIZED: [&str; 2] = ["me-gdt", "me-welding-symbols"];

/// The lines of the two that keep their size in drawing units, as every other master does.
const SHRINKING: [&str; 5] =
    ["me-gdt.all-around-callout", "me-gdt.box-callout", "me-gdt.callout", "me-gdt.datum-targets", "me-welding-symbols.additional-arrow"];

/// The master whose outline, at its US size of 1.5 by 1 in, turns on the edge between two pixels: its lengths are the same at every scale (`within`, and the sweep in cells), and two pixels of its picture
/// fall the other way.
pub(super) const TURNS_ON_A_PIXEL: &str = "language-level.cloud";

/// How far apart two scales may be for a drop to keep the drawing size (the range of eight).
const RANGE: f64 = 8.0;

/// The symbols that are as large on paper on a US page too (`stencil::drop_sizes::paper_symbols`): in its column `keeps`, `paper` for both sides and `height` for the height alone.
const SYMBOLS: &str = include_str!("../../drop_sizes/page_formula/paper_symbols.tsv");

/// The masters of Plumbing that have one identity and read the metric word on a US page too.
const ONE_IDENTITY: [&str; 5] = ["plumbing.basin", "plumbing.basin-side", "plumbing.toilet-1", "plumbing.toilet-2", "plumbing.towel-rail"];

/// What a length of the master `id` may be on a page at 1 to `k`, as times what it is at 1:1: `k` for a master that is as large on paper on a page of any scale, `k` or 1 for one whose
/// height alone is, 1 for any other.
pub(super) fn times_at(id: &str, k: f64) -> [f64; 2] {
    let keeps = SYMBOLS.lines().find_map(|line| {
        let mut fields = line.split('\t');
        (fields.next() == Some(id)).then(|| fields.nth(2)).flatten()
    });
    let stencil = id.split_once('.').is_some_and(|(stencil, _)| PAPER_SIZED.contains(&stencil)) && !SHRINKING.contains(&id);
    match keeps {
        Some("height") => [1.0, k],
        Some("paper") => [k, k],
        _ if stencil || ONE_IDENTITY.contains(&id) => [k, k],
        _ => [1.0, 1.0],
    }
}

/// Whether a master's or a page's sheet has a drawing scale: a `DrawingScaleType` other than 0, or none and two scale cells that differ.
fn has_scale(sheet: &Sheet) -> bool {
    let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()).and_then(Value::number);
    match number("DrawingScaleType") {
        Some(kind) => kind != 0.0,
        None => matches!((number("PageScale"), number("DrawingScale")), (Some(paper), Some(drawing)) if (paper / drawing - 1.0).abs() > 1.0e-9),
    }
}

/// Whether the master of the instance that a drop made has a drawing scale.
pub(super) fn master_has_a_scale(d: &Document, dropped: &Json) -> bool {
    let instance = d.find_shape(Owner::Page(first_page(d)), id_of(dropped));
    let master = instance.and_then(|at| d.shape(&at)).and_then(|shape| shape.master).and_then(|m| d.master(m));
    master.is_some_and(|master| has_scale(&master.sheet))
}

/// Whether the master and the page it was dropped on both have a drawing scale: the drop keeps the real size.
pub(super) fn keeps_its_real_size(d: &Document, dropped: &Json) -> bool {
    master_has_a_scale(d, dropped) && d.page(first_page(d)).is_some_and(|page| has_scale(&page.sheet))
}

/// The count of units of the instance, for a master that has one (the rack's masters, whose count on drop is not the same on both sides of the range).
fn unit_count(d: &Document, dropped: &Json) -> Option<f64> {
    let at = d.find_shape(Owner::Page(first_page(d)), id_of(dropped))?;
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), &CellAddr::in_row("Property", None, RowKey::name("UCount"), "Value"))?;
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(Value::number)
}

/// The drop of `master` on a page without a scale that the drop `dropped` of `one`, on a page at the master's own scale, is set against in pictures:
/// there the master is antiscaled to the same size on paper, with the same count of units. None where its scale is within the range of eight of a
/// page without one, where the drop keeps the drawing size and the two pictures are not of one size.
pub(super) fn on_the_page_without_a_scale(master: &str, one: &Session, dropped: &Json) -> Option<(Session, Json)> {
    let own = master_scale(doc(one), dropped);
    if own <= RANGE && own * RANGE >= 1.0 {
        return None;
    }
    let mut s = page_at(1.0);
    let r = drop_on(&mut s, master);
    if let Some(count) = unit_count(doc(one), dropped) {
        run(&mut s, "sheet.set_cell", json!({"id": id_of(&r), "page": 1, "cell": "Prop.UCount", "formula": format!("{count}")}));
    }
    Some((s, r))
}
