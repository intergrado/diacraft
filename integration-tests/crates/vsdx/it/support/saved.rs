//! A file that a test saves into again and again, as a session does: each save over the bytes of the one before, with its document as the baseline.

use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape, ShapeList};
use diacraft_opc::Package;
use diacraft_vsdx::{OriginalBytes, WriteOptions, let_go, write_with};

use crate::read_ok;
use crate::support::spliced::save_into;
use crate::write::model::model_writer::{PAGE1, package};

/// A file and the document it reads as, which the next save compares with.
pub(crate) struct Saved {
    pub(crate) bytes: Vec<u8>,
    pub(crate) document: Document,
}

impl Saved {
    pub(crate) fn opened(bytes: Vec<u8>) -> Saved {
        let (document, _) = read_ok(&bytes);
        Saved { bytes, document }
    }

    /// The save of `doc`, as it is, into this file.
    pub(crate) fn save_whole(&self, doc: &Document) -> Saved {
        let original = OriginalBytes { bytes: &self.bytes, baseline: Some(&self.document) };
        let written = save_into(doc, &original, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save refused: {e}"));
        Saved { bytes: written.bytes, document: written.document }
    }

    /// The save of `doc` into this file as the program makes it: the writer is given the drawing without what was let go.
    pub(crate) fn save(&self, doc: &Document) -> Saved {
        self.save_whole(&let_go(doc).unwrap_or_else(|| doc.clone()))
    }

    /// The names of the parts of the file.
    pub(crate) fn names(&self) -> Vec<String> {
        package(&self.bytes).parts().map(str::to_owned).collect()
    }

    /// The entries of the file, inflated, that hold `text`.
    pub(crate) fn holding(&self, text: &str) -> Vec<String> {
        holding(&package(&self.bytes), text)
    }

    /// The rows of the first page's part.
    pub(crate) fn rows(&self) -> Vec<(String, String, String)> {
        rows_of(&self.bytes, PAGE1)
    }
}

/// The file that the model writer makes of `doc`, with no file to save into: a drawing kept as another type of file.
pub(crate) fn from_the_model(doc: &Document) -> Saved {
    let given = let_go(doc).unwrap_or_else(|| doc.clone());
    let written = write_with(&given, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("the save refused: {e}"));
    Saved { bytes: written.bytes, document: written.document }
}

/// The entries of a package, inflated, that hold `text`.
pub(crate) fn holding(package: &Package, text: &str) -> Vec<String> {
    let holds = |bytes: &[u8]| bytes.windows(text.len()).any(|window| window == text.as_bytes());
    let types = holds(package.content_types_bytes()).then(|| "[Content_Types].xml".to_owned());
    package.parts().filter(|name| package.part(name).is_some_and(holds)).map(str::to_owned).chain(types).collect()
}

/// The rows of the part `source` of a file: the `Id`, the last word of the type and the target.
pub(crate) fn rows_of(bytes: &[u8], source: &str) -> Vec<(String, String, String)> {
    let rels = package(bytes).rels(source).unwrap();
    let last = |text: &str| text.rsplit('/').next().unwrap_or_default().to_owned();
    rels.items.iter().map(|row| (row.id.clone(), last(&row.ty), row.target_raw.clone())).collect()
}

/// `doc` with the shapes of its page at the place `at` changed.
pub(crate) fn with_shapes(doc: &Document, at: usize, change: impl FnOnce(&mut ShapeList)) -> Document {
    let mut out = doc.clone();
    change(&mut Arc::make_mut(out.pages.get_mut(at).unwrap()).shapes);
    out
}

/// `doc` without the shape `id` of its page at the place `at`, as a delete leaves it: what the shape showed is in the drawing still.
pub(crate) fn without(doc: &Document, at: usize, id: u32) -> Document {
    with_shapes(doc, at, |shapes| {
        let place = shapes.iter().position(|shape| shape.id == id).unwrap_or_else(|| panic!("the page has no shape {id}"));
        shapes.remove(place).unwrap();
    })
}

/// `doc` with a copy of its first page after the others, as the program makes one.
pub(crate) fn with_a_copy(doc: &Document) -> Document {
    let mut out = doc.clone();
    let mut copy = Page::clone(doc.pages.get(0).unwrap());
    copy.id = 7;
    copy.name = Arc::from("Copy");
    copy.name_u = Some(Arc::clone(&copy.name));
    copy.leave_package();
    out.pages.push(Arc::new(copy));
    out
}

/// The shape `id` of the first page of a file, at any depth, as the file reads.
pub(crate) fn shape_in(bytes: &[u8], id: u32) -> Shape {
    let (doc, _) = read_ok(bytes);
    let found = doc.pages.get(0).unwrap().shapes.walk().find(|(shape, _)| shape.id == id).map(|(shape, _)| Shape::clone(shape));
    found.unwrap_or_else(|| panic!("the file has no shape {id}"))
}
