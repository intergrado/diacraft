//! What a VSDX file made of an `.odg` shows of its embedded objects, its tables and its pictures: other programs find the picture that stands for an object, and an empty frame for a picture in a format
//! that such a file does not hold. The save says how many of each kind there are; DiaCraft's data in the file has the rest.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::package::{entry_names_of, is_object_frame};
use diacraft_doc::standin::Original;
use diacraft_doc::{Document, MAX_SHAPE_DEPTH, RawNode, Shape, ShapeType, local_name};
use diacraft_opc::name::lenient_decode;

use crate::theme::from_odg;

/// How many of each kind stand in a file as their picture alone, and how many as an empty frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Shown {
    objects: [u64; 2],
    tables: [u64; 2],
    pictures: u64,
}

impl Shown {
    /// Counts the frames on the pages of `doc`, which a VSDX file is written from. `natively` are the entries of the objects that the file holds as embeddings.
    fn of(doc: &Document, natively: &[Arc<str>]) -> Shown {
        let natively: HashSet<&str> = natively.iter().map(|name| &**name).collect();
        let mut shown = Shown::default();
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.walk().to_depth(MAX_SHAPE_DEPTH)).map(|(shape, _)| shape);
        for shape in shapes.filter(|shape| shape.kind == ShapeType::Foreign && from_odg(shape)) {
            let picture = shape.foreign.as_ref().and_then(|foreign| foreign.picture.as_ref());
            // A StarView metafile that reads is shown by an EMF.
            let empty =
                picture.is_none_or(|media| Original::for_vsdx(media) == Some(Original::Undrawn) && !diacraft_metafile::reads_svm(&media.bytes));
            if is_table(shape) {
                add(&mut shown.tables, empty);
            } else if is_object_frame(shape) {
                if !is_embedding(shape, &natively) {
                    add(&mut shown.objects, empty);
                }
            } else if empty && picture.is_some() {
                shown.pictures = shown.pictures.saturating_add(1);
            }
        }
        shown
    }
}

fn add(count: &mut [u64; 2], empty: bool) {
    let [pictures, frames] = count;
    let of_the_kind = if empty { frames } else { pictures };
    *of_the_kind = of_the_kind.saturating_add(1);
}

/// Whether the frame holds a table.
fn is_table(shape: &Shape) -> bool {
    let kept = shape.ext.get().into_iter().flat_map(|data| data.odf.kept.kept.iter());
    kept.filter_map(|placed| if let RawNode::Element(element) = &placed.node { Some(element) } else { None })
        .any(|element| local_name(&element.name) == "table")
}

/// Whether the file holds the object of the frame as an embedding: a shape that names a row of the file does, and one whose entry was written so.
fn is_embedding(shape: &Shape, natively: &HashSet<&str>) -> bool {
    let names_a_row = shape.foreign.as_ref().is_some_and(|foreign| foreign.rel_id.is_some());
    let said = entry_names_of(shape).unwrap_or_default();
    let is_native = |said: &str| {
        let name = said.strip_prefix("./").unwrap_or(said);
        natively.contains(name) || natively.contains(lenient_decode(name).as_str())
    };
    names_a_row || said.into_iter().any(is_native)
}

/// What a save of `doc` as a file of the type `extension` says of these, a sentence for each kind there is.
pub(crate) fn words(doc: &Document, natively: &[Arc<str>], extension: &str) -> Vec<String> {
    let Shown { objects: [objects, empty_objects], tables: [tables, empty_tables], pictures } = Shown::of(doc, natively);
    let said = |n: u64, one: String, many: String| match n {
        0 => None,
        1 => Some(format!("1 {one}")),
        n => Some(format!("{n} {many}")),
    };
    let shown = |n: u64, what: &str| said(n, format!("{what} is a picture in this file"), format!("{what}s are pictures in this file"));
    let empty = |n: u64, what: &str| {
        let with = format!("with no picture that a .{extension} holds");
        said(n, format!("{what} {with} is an empty frame"), format!("{what}s {with} are empty frames"))
    };
    let not_held = format!("in a format that a .{extension} does not hold");
    let pictures = said(pictures, format!("picture {not_held} is an empty frame"), format!("pictures {not_held} are empty frames"));
    let each =
        [shown(objects, "embedded object"), shown(tables, "table"), empty(empty_objects, "embedded object"), empty(empty_tables, "table"), pictures];
    each.into_iter().flatten().collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/across/shown_alone/tests.rs"]
mod tests;
