//! **What a drawing holds in memory, each allocation once** ([`held_bytes`]): what a save takes the drawing that it is given for.
//!
//! The figures ([`super::of`]) count a row, a section and a sheet for each shape that has it, as a file says them again. In memory the members of the copies of one shape share them, so the figures of a
//! page of thousands of such copies are a multiple of what the page holds. The walk here knows an allocation by its address, and takes each for its size and what an allocator adds to it ([`Weight`]).
//! Every field of what it walks is named, so that one that is added is weighed too. The pictures, and what the document has beside its pages, its masters and its styles, are counted by the figures.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Document, ForeignData, Master, Page, Shape, ShapeList, ShapeType, Style, Text};

use super::Figures;
use super::weight::Weight;

/// What a node of the figures holds, of what the document has beside its pages and of its pictures: a property, an entry of the package, a theme or a font face has a name, a type and a list of its own
/// beside what is counted.
const REST_BYTES: u64 = 384;

/// The walk of a drawing.
#[derive(Default)]
struct Walk {
    weight: Weight,
    /// The figures of the pictures, and of what the document has beside its pages, its masters and its styles.
    rest: Figures,
    pictures: HashSet<usize>,
}

impl Walk {
    /// The shapes of `shapes`, their members, theirs and so on, by a stack of their own.
    fn shapes(&mut self, shapes: &ShapeList) {
        let mut stack = vec![shapes.clone()];
        while let Some(shapes) = stack.pop() {
            let (rest, pictures) = (&mut self.rest, &mut self.pictures);
            // (The copy that the stack holds is one place more, so that every chunk of a list is known by its address.)
            self.weight.list(&shapes, |weight, shape| {
                weight.held_once(shape, |weight, shape| {
                    shape_itself(weight, shape);
                    if let Some(foreign) = &shape.foreign {
                        weight.held_once::<ForeignData>(foreign, |_, foreign| rest.foreign(foreign, pictures));
                    }
                    if !shape.children.is_empty() {
                        stack.push(shape.children.clone());
                    }
                });
            });
        }
    }

    /// A page without its shapes.
    fn page_itself(&mut self, page: &Arc<Page>) {
        self.weight.held_once(page, |_, _| {});
        let Page { id: _, name, name_u, background: _, back_page: _, rel_id, sheet, shapes: _, connects, raw, passthrough, ext, part_name } = &**page;
        self.weight.text(name);
        self.weight.texts([name_u, rel_id, part_name]);
        self.weight.sheet(sheet);
        self.weight.connects(connects);
        self.weight.raw(raw);
        self.weight.passthrough(passthrough);
        self.weight.slot(ext, |weight, odf| weight.odf_page(odf));
    }

    fn master(&mut self, master: &Arc<Master>) {
        self.weight.held_once(master, |_, _| {});
        let Master {
            id: _,
            name,
            name_u,
            unique_id,
            pattern_flags: _,
            rel_id,
            icon,
            sheet,
            shapes,
            connects,
            raw,
            passthrough,
            ext,
            part_name,
            mark: _,
        } = &**master;
        self.weight.texts([name, name_u, unique_id, rel_id, icon, part_name]);
        self.weight.sheet(sheet);
        self.weight.connects(connects);
        self.weight.raw(raw);
        self.weight.passthrough(passthrough);
        self.weight.kept_slot(ext);
        self.shapes(shapes);
    }

    /// The drawing but for the shapes of its pages.
    fn document(&mut self, doc: &Document) {
        self.weight.sheet(&doc.sheet);
        self.weight.list(&doc.styles, |weight, style| weight.held_once(style, style_itself));
        self.weight.list(&doc.masters, |_, _| {});
        doc.masters.iter().for_each(|master| self.master(master));
        self.weight.list(&doc.pages, |_, _| {});
        doc.pages.iter().for_each(|page| self.page_itself(page));
        self.rest.document_rest(doc, &mut self.pictures);
    }

    fn bytes(&self) -> u64 {
        let text = self.rest.text_bytes.saturating_add(self.rest.text_bytes / 8);
        let rest = self.rest.nodes.saturating_add(1).saturating_mul(REST_BYTES).saturating_add(text).saturating_add(self.rest.media_bytes);
        self.weight.bytes().saturating_add(rest)
    }
}

/// What a shape holds beside its members and its picture.
fn shape_itself(weight: &mut Weight, shape: &Shape) {
    let Shape {
        id: _,
        name,
        name_u,
        kind,
        master: _,
        master_shape: _,
        del: _,
        sheet,
        text,
        data1,
        data2,
        data3,
        foreign: _,
        children: _,
        raw,
        passthrough,
        ext,
    } = shape;
    weight.texts([name, name_u, data1, data2, data3]);
    if let ShapeType::Other(kind) = kind {
        weight.text(kind);
    }
    weight.sheet(sheet);
    if let Some(text) = text {
        weight.held_once(text, |weight, Text { parts, ext }| {
            weight.parts(parts);
            weight.slot(ext, |weight, odf| weight.odf_text(odf));
        });
    }
    weight.raw(raw);
    weight.passthrough(passthrough);
    weight.slot(ext, |weight, odf| weight.odf_shape(odf));
}

fn style_itself(weight: &mut Weight, style: &Style) {
    let Style { id: _, name, name_u, sheet, raw, passthrough, ext } = style;
    weight.texts([name, name_u]);
    weight.sheet(sheet);
    weight.raw(raw);
    weight.passthrough(passthrough);
    weight.slot(ext, |weight, odf| weight.odf_style(odf));
}

/// The bytes of memory that `doc` holds, each allocation once.
pub(crate) fn held_bytes(doc: &Document) -> u64 {
    let mut walk = Walk::default();
    walk.document(doc);
    doc.pages.iter().for_each(|page| walk.shapes(&page.shapes));
    walk.bytes()
}

/// The part of [`held_bytes`] that is not the shapes of the pages.
pub(crate) fn held_beside_the_shapes(doc: &Document) -> u64 {
    let mut walk = Walk::default();
    walk.document(doc);
    walk.bytes()
}
