//! The kept markers of another program that are read as other line ends than the drawing shows, let go when a drawing that an earlier DiaCraft saved is written as an `.odg` ([`with_ends_as_shown`]).
//!
//! A drawing that was read from an `.odg` and saved as another file keeps the marker of each line end of another program beside the cells it was read as. The stamp of the marker says
//! that the cells were not changed since. **It does not say that a read gives these cells again**: the rule that names a line end by its outline can be another in this version than in the
//! one that read the file. The marker, written into an `.odg` again, would then show another line end than the drawing does. **The cells of the drawing win**: such a marker goes, with its width and with the flag
//! that centres it, and the line end is written from its cells. A marker that is read as the line end it stands beside stays, and so does every other thing the file said.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{
    CellAddr, DefFamily, Definition, Document, Held, HeldGroup, KeptStyle, Owner, RawAttrs, RawNode, Resolver, Shape, ShapeList, ShapeRef, Sheet,
    SheetRef, Value as CellValue, local_name,
};

use super::held::{End, Value};
use super::shape_way::{each_shape, shape_mut};
use crate::read::styling::marker::{Stand, stand_in};
use crate::read::styling::props::own_marker;
use crate::read::values::units;

/// The two line ends, each with the cell of its number, the attribute that names its marker, the one of its width and the one that centres it.
const ENDS: [(End, &str, [&str; 3]); 2] = [
    (End::Begin, "BeginArrow", ["draw:marker-start", "draw:marker-start-width", "draw:marker-start-center"]),
    (End::End, "EndArrow", ["draw:marker-end", "draw:marker-end-width", "draw:marker-end-center"]),
];

/// The markers of a drawing that another program drew, by name, each with the line end it is read as once one was asked for.
struct Markers<'d> {
    outlines: HashMap<&'d str, Option<&'d str>>,
    read: HashMap<&'d str, Stand>,
}

/// What holds a kept marker, by its place in the list of the drawing.
enum Place {
    Style(usize),
    /// A shape of a page: the place of the page, and the way to the shape.
    OnPage(usize, Vec<u32>),
    /// The same of a master.
    OnMaster(usize, Vec<u32>),
}

/// The places whose markers go, each with whether that of its begin and that of its end does.
type Found = Vec<(Place, [bool; 2])>;

impl<'d> Markers<'d> {
    /// The markers that `definitions` hold. The first of a name is the one that a line names.
    fn of(definitions: &'d [Definition]) -> Markers<'d> {
        let mut outlines = HashMap::new();
        let others = definitions.iter().filter(|d| d.family == DefFamily::Marker && own_marker(&d.name).is_none());
        for marker in others {
            let outline = marker.element.attrs.iter().find(|(name, _)| local_name(name) == "d").map(|(_, d)| d);
            outlines.entry(&*marker.name).or_insert(outline);
        }
        Markers { outlines, read: HashMap::new() }
    }

    /// The line end that the marker `name` is read as, or `None` for one that the drawing does not hold. Each outline is measured once.
    fn read_as(&mut self, name: &str) -> Option<Stand> {
        let (name, outline) = self.outlines.get_key_value(name)?;
        Some(*self.read.entry(name).or_insert_with(|| stand_in(*outline).0))
    }
}

/// The copy of `doc` without each marker of another program that it keeps from an `.odg`, for a shape or for a style sheet, and that is read as another line end than the one shown (see the module documentation).
/// `None` when there is none: the drawing is written as it is. A drawing that holds no marker of another program costs a look at its definitions.
#[must_use]
pub fn with_ends_as_shown(doc: &Document) -> Option<Document> {
    let mut markers = Markers::of(&doc.ext.get()?.odf.definitions);
    if markers.outlines.is_empty() {
        return None;
    }
    let found = read_otherwise(doc, &mut markers);
    if found.is_empty() {
        return None;
    }
    let mut doc = doc.clone();
    let mut flags: HashMap<Arc<str>, [bool; 2]> = HashMap::new();
    for (place, gone) in found {
        match place {
            Place::Style(at) => {
                if let Some(style) = doc.styles.get_mut(at) {
                    let odf = &mut Arc::make_mut(style).ext.make_mut().odf;
                    let_go(&mut odf.held, gone);
                    odf.unmapped = without_flags(&odf.unmapped, gone);
                }
            }
            Place::OnPage(at, path) => {
                let shape = doc.pages.get_mut(at).and_then(|page| shape_mut(&mut Arc::make_mut(page).shapes, &path));
                note_style(shape.map(|shape| of_shape(shape, gone)), gone, &mut flags);
            }
            Place::OnMaster(at, path) => {
                let shape = doc.masters.get_mut(at).and_then(|master| shape_mut(&mut Arc::make_mut(master).shapes, &path));
                note_style(shape.map(|shape| of_shape(shape, gone)), gone, &mut flags);
            }
        }
    }
    if !flags.is_empty() {
        for style in &mut doc.ext.make_mut().odf.styles {
            if let Some(gone) = flags.get(&style.name) {
                without_flags_in(style, *gone);
            }
        }
    }
    Some(doc)
}

/// The places of `doc` whose markers are read as other line ends than the ones shown.
fn read_otherwise(doc: &Document, markers: &mut Markers<'_>) -> Found {
    let resolver = Resolver::new(doc);
    let mut found = Found::new();
    let mut judge = |held: &[Held], sheet: &Sheet, at: &dyn Fn() -> SheetRef, place: &dyn Fn() -> Place| {
        let gone = ENDS.map(|end| {
            // A cell that the sheet does not hold itself says the same as the style above it.
            let shown = |cell: &str| {
                let of = |cell: &diacraft_doc::Cell| cell.value.as_ref().and_then(CellValue::number);
                sheet.cell(cell).and_then(of).or_else(|| of(resolver.resolve(&at(), &CellAddr::direct(cell))?.value.cell?))
            };
            is_read_otherwise(held, sheet, end, shown, markers)
        });
        if gone != [false, false] {
            found.push((place(), gone));
        }
    };
    for (at, style) in doc.styles.iter().enumerate() {
        if let Some(kept) = style.ext.get() {
            judge(&kept.odf.held, &style.sheet, &|| SheetRef::Style(style.id), &|| Place::Style(at));
        }
    }
    let mut shapes_of = |shapes: &ShapeList, owner: Owner, place: &dyn Fn(Vec<u32>) -> Place| {
        each_shape(shapes, |path, shape| {
            if let Some(kept) = shape.ext.get() {
                let at = || SheetRef::Shape(ShapeRef { owner, path: path.to_vec() });
                judge(&kept.odf.held, &shape.sheet, &at, &|| place(path.to_vec()));
            }
        });
    };
    for (at, master) in doc.masters.iter().enumerate() {
        shapes_of(&master.shapes, Owner::Master(master.id), &|path| Place::OnMaster(at, path));
    }
    for (at, page) in doc.pages.iter().enumerate() {
        shapes_of(&page.shapes, Owner::Page(page.id), &|path| Place::OnPage(at, path));
    }
    found
}

/// Whether `held` keeps a marker of another program for the line end `end` of `sheet`, whose cells are as they were read, that is read as another line end than the one that `shown` gives. **What the marker leaves
/// unsaid is not judged**: the style above can say its width, or that it is centred.
fn is_read_otherwise(
    held: &[Held],
    sheet: &Sheet,
    (end, arrow, [marker, width, centre]): (End, &str, [&str; 3]),
    shown: impl Fn(&str) -> Option<f64>,
    markers: &mut Markers<'_>,
) -> bool {
    let is_kept = |entry: &&Held| is_marker(entry, marker) && entry.stamp == Value::ForeignMarker(end).stamp(sheet);
    let Some(kept) = held.iter().find(is_kept) else { return false };
    let Some(stand) = kept.attrs.get(marker).and_then(|name| markers.read_as(name)) else { return false };
    let Some(shown) = shown(arrow) else { return false };
    let is = |number: u8| (shown - f64::from(number)).abs() < 0.5;
    // A marker with no width draws no line end.
    match kept.attrs.get(width).and_then(units::length).map(|width| width.inches > 0.0) {
        Some(false) => return !is(0),
        None if is(0) => return false,
        _ => {}
    }
    match kept.attrs.get(centre) {
        Some(said) => !is(stand.number(said == "true")),
        None => !is(stand.centred) && !is(stand.plain),
    }
}

/// Whether `held` is a marker of another program, named by the attribute `marker`.
fn is_marker(held: &Held, marker: &str) -> bool {
    held.group == HeldGroup::LineEnds && held.attrs.get(marker).is_some()
}

/// Takes the markers of the ends `gone` out of `held`.
fn let_go(held: &mut Vec<Held>, gone: [bool; 2]) {
    held.retain(|entry| !ENDS.iter().zip(gone).any(|((_, _, [marker, ..]), gone)| gone && is_marker(entry, marker)));
}

/// Takes the markers of the ends `gone` from `shape`. The answer is the name of its automatic style, which can say again that the marker is centred.
fn of_shape(shape: &mut Shape, gone: [bool; 2]) -> Option<Arc<str>> {
    let odf = &mut shape.ext.make_mut().odf;
    let_go(&mut odf.held, gone);
    odf.style_name.clone()
}

/// Notes in `flags` that the flags of the ends `gone` go from the automatic style `name`.
fn note_style(name: Option<Option<Arc<str>>>, gone: [bool; 2], flags: &mut HashMap<Arc<str>, [bool; 2]>) {
    if let Some(name) = name.flatten() {
        let noted = flags.entry(name).or_default();
        *noted = [noted[0] || gone[0], noted[1] || gone[1]];
    }
}

/// `attrs` without the flags that centre the markers of the ends `gone`. (The name of an attribute can stand after that of its element.)
fn without_flags(attrs: &RawAttrs, gone: [bool; 2]) -> RawAttrs {
    let is_flag = |name: &str| ENDS.iter().zip(gone).any(|((_, _, [.., centre]), gone)| gone && local_name(name) == local_name(centre));
    if attrs.iter().any(|(name, _)| is_flag(name)) { RawAttrs::from_pairs(attrs.iter().filter(|(name, _)| !is_flag(name))) } else { attrs.clone() }
}

/// Takes the flags that centre the markers of the ends `gone` out of the kept automatic graphic style `style`. **Another shape of the style whose marker stays keeps its flag**: its kept marker says it too.
fn without_flags_in(style: &mut KeptStyle, gone: [bool; 2]) {
    if style.family.split_once(':').is_none_or(|(container, kind)| kind != "graphic" || container == "common") {
        return;
    }
    for child in &mut Arc::make_mut(&mut style.element).children {
        if let RawNode::Element(properties) = child {
            let left = without_flags(&properties.attrs, gone);
            if left.len() != properties.attrs.len() {
                properties.attrs = left;
            }
        }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/kept/ends_judged/tests.rs"]
mod tests;
