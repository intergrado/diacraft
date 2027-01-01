//! A page or master part that is made from the model.

mod kept_between;

use diacraft_doc::{Connects, Ext, Kept, Master, Page, ShapeList};
use diacraft_opc::xml::{El, Node};

use self::kept_between::KeptBetween;
use super::build::{self, ForeignR, PartRoom, one_tree, rest_of};
use super::part_out::PartOut;
use crate::write::R;
use crate::write::from_model::model::root_attrs;
use crate::write::part_size::ContentSize;

/// A page or master part that is made from the model: the shapes and the connects, and what the part keeps beside them.
///
/// **No tree of the part is made.** One shape becomes an element, is written, and is let go of before the next is made ([`PartOut`]). One walk of the part writes it for a save
/// ([`ContentPart::bytes`]) and measures it for the question before a save ([`ContentPart::size`]), held to the same room, so that the two agree to the item.
pub(in crate::write) struct ContentPart<'m> {
    /// `PageContents` or `MasterContents`.
    root: &'static str,
    /// The part is given the white space rule of a new part.
    preserve: bool,
    shapes: &'m ShapeList,
    /// The connects that are written: a derived record is not, since the formulas it comes from are, and a read works it out again.
    connects: Connects,
    root_kept: Option<&'m Kept>,
    shapes_kept: Option<&'m Kept>,
    connects_kept: Option<&'m Kept>,
}

/// A list that stands in the root of the part: its name, what it keeps beside its rows, and whether it has none.
struct List<'m> {
    name: &'static str,
    kept: Option<&'m Kept>,
    is_empty: bool,
}

impl<'m> ContentPart<'m> {
    /// The part of the root `root` that holds `shapes` and `connects`, and what `ext`, the slot of its page or master, keeps of the root and of the two lists.
    pub(in crate::write) fn of<T: Default + Clone + PartialEq>(
        root: &'static str,
        shapes: &'m ShapeList,
        connects: &Connects,
        ext: &'m Ext<T>,
        preserve: bool,
    ) -> ContentPart<'m> {
        let connects = connects.written();
        let (root_kept, shapes_kept, connects_kept) = (rest_of(ext, root), rest_of(ext, "Shapes"), rest_of(ext, "Connects"));
        ContentPart { root, preserve, shapes, connects, root_kept, shapes_kept, connects_kept }
    }

    /// The part of `page`, in a drawing that is written as a new one when `fresh`.
    pub(in crate::write) fn of_page(page: &'m Page, fresh: bool) -> ContentPart<'m> {
        ContentPart::of("PageContents", &page.shapes, &page.connects, &page.ext, fresh || page.part_name.is_none())
    }

    /// The part of `master`, in a drawing that is written as a new one when `fresh`.
    pub(in crate::write) fn of_master(master: &'m Master, fresh: bool) -> ContentPart<'m> {
        ContentPart::of("MasterContents", &master.shapes, &master.connects, &master.ext, fresh || master.part_name.is_none())
    }

    pub(in crate::write) fn shapes(&self) -> &'m ShapeList {
        self.shapes
    }

    /// The part with `shapes` in the place of its own: the same ones, with the relationships of the part that show their pictures.
    pub(in crate::write) fn with_shapes(self, shapes: &'m ShapeList) -> ContentPart<'m> {
        ContentPart { shapes, ..self }
    }

    /// The text of the part, which is named `part`.
    pub(in crate::write) fn bytes(&self, part: &str) -> R<Vec<u8>> {
        if let Some(made) = seams::from_a_tree(self, part) {
            return made;
        }
        Ok(self.make(Some(part))?.0.finish())
    }

    /// The items and the bytes of the part and of its largest row, of which no text is held. A shape whose text cannot be written counts its items alone: the save says why.
    pub(in crate::write) fn size(&self) -> R<ContentSize> {
        self.make(None).map(|(_, size)| size)
    }

    fn has_shapes(&self) -> bool {
        !self.shapes.is_empty() || self.shapes_kept.is_some()
    }

    fn has_connects(&self) -> bool {
        !self.connects.is_empty() || self.connects_kept.is_some()
    }

    /// Makes the part, node after node in the order of the file: written as the part of that name, or measured when there is none. → the text, every element of it ended, and its size.
    fn make(&self, part: Option<&str>) -> R<(PartOut, ContentSize)> {
        let room = PartRoom::enter_by_shape(0, 0);
        let _r = ForeignR::enter(self.root_kept);
        let filled = self.has_shapes() || self.has_connects();
        let root = build::head_with_kept(self.root, root_attrs(self.preserve, self.root_kept), self.root_kept, filled)?;
        let mut out = match part {
            Some(part) => PartOut::begin(part, &root, &[])?,
            None => PartOut::measure(&root)?,
        };
        let mut size = ContentSize::default();
        let mut beside = KeptBetween::of(self.root_kept);
        if self.has_shapes() {
            beside.before_next(&mut out)?;
            let list = List { name: "Shapes", kept: self.shapes_kept, is_empty: self.shapes.is_empty() };
            write_list(&list, self.shapes.iter().map(|shape| one_tree(0, || build::shape_el(shape, 0))), &mut out, &room, &mut size)?;
        }
        if self.has_connects() {
            beside.before_next(&mut out)?;
            let list = List { name: "Connects", kept: self.connects_kept, is_empty: self.connects.is_empty() };
            write_list(&list, self.connects.iter().map(|connect| one_tree(0, || build::connect_row(connect))), &mut out, &room, &mut size)?;
        }
        beside.after_last(&mut out)?;
        out.end();
        room.wrote(out.written())?;
        (size.items, size.bytes) = (room.items() as u64, out.written());
        Ok((out, size))
    }
}

/// Writes `list` in the root. Each of its `rows` is made when its turn comes, is written, and is let go of; `size` is told the largest.
fn write_list(list: &List<'_>, rows: impl Iterator<Item = R<El>>, out: &mut PartOut, room: &PartRoom, size: &mut ContentSize) -> R<()> {
    out.open(&build::head_with_kept(list.name, Vec::new(), list.kept, !list.is_empty)?)?;
    let mut beside = KeptBetween::of(list.kept);
    let mut items = room.items();
    for row in rows {
        let row = Node::El(row?);
        size.row_items = size.row_items.max(room.items().saturating_sub(items) as u64);
        beside.before_next(out)?;
        let start = out.written();
        out.put(&row)?;
        size.row_bytes = size.row_bytes.max(out.written().saturating_sub(start));
        room.wrote(out.written())?;
        items = room.items();
    }
    beside.after_last(out)?;
    out.close();
    Ok(())
}

#[cfg(not(any(test, feature = "test-support")))]
mod seams {
    use super::ContentPart;
    use crate::write::R;

    pub(super) fn from_a_tree(_: &ContentPart<'_>, _: &str) -> Option<R<Vec<u8>>> {
        None
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/content_part/seams.rs"]
mod seams;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/vsdx/src/write/trees/content_part/tests.rs"]
mod tests;
