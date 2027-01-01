//! The default face that the opening of a file took out of its rows of letters, put back into the texts that nobody edited.
//!
//! DiaCraft states the default face in each row of letters past the first (of `docs/commands/file.md`). The drawing that is opened does not hold it (`diacraft_doc::root_face::taken_out_of_the_rows`), and
//! the drawing that the file reads as, which a save compares with, does. So a text that was left alone is written with the rows that the file holds, and a save with no edit writes the file's own bytes. A text that
//! was edited gets whole rows, which state a face as well (`text_runs.rs`).

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::sync::Arc;

use diacraft_doc::root_face::{DEFAULT_FACE, taken_out_of_the_rows};
use diacraft_doc::{
    CellAddr, Document, Owner, Resolver, RowKey, Section, SectionKey, Shape, ShapeList, ShapeRef, SheetRef, Text, package_names_diacraft,
};

use crate::pages::follow::each_shape;
use crate::pages::place::{shape_at, shape_mut};

const LETTERS: &str = "Character";
const FACE: &str = "Font";

/// A text of the file from whose rows an opening takes the default face.
#[derive(Clone, Copy)]
struct Stated<'h> {
    /// Its rows of letters and its words, as the file holds them.
    rows: &'h Arc<Section>,
    words: Option<&'h Arc<Text>>,
    /// The same as the opening leaves them.
    silent_rows: &'h Arc<Section>,
    silent_words: Option<&'h Arc<Text>>,
}

impl Stated<'_> {
    /// Whether `shape` still has the rows and the words that the opening left, with nothing under them that would show another face than the one that the file states.
    fn is_left_alone(&self, shape: &Shape, sheet: &SheetRef, now: &Resolver<'_>) -> bool {
        let taken = self.rows.rows.iter().zip(self.silent_rows.rows.iter()).filter(|(was, silent)| was.cells.len() != silent.cells.len());
        let shows_the_same = |ix: u32| {
            let under = now.resolve_inherited(sheet, &CellAddr::in_row(LETTERS, None, RowKey::Ix(ix), FACE));
            let face = under.and_then(|under| under.value.cell?.value.as_ref());
            face.is_none_or(|face| ["", "0", DEFAULT_FACE].contains(&face.text()))
        };
        rows_of_letters(shape) == Some(self.silent_rows)
            && shape.text.as_ref() == self.silent_words
            && taken.filter_map(|(was, _)| was.ix).all(shows_the_same)
    }
}

/// The drawing `doc`, which is saved into a file, with the default face in the rows of letters of each text that has the rows and the words that the opening of the file left. `held` is the drawing that
/// the file reads as. `is_stated` says whether the root style of the file names the default face, and is asked when there is such a text. `None` when there is none, and where the root names no such face: a row that names
/// it says there what a person chose, and the opening left it.
pub(crate) fn faces_as_filed(doc: &Document, held: &Document, is_stated: impl FnOnce() -> bool) -> Option<Document> {
    if !held.vsdx.as_deref().is_some_and(|held| package_names_diacraft(&held.props_rest)) {
        return None;
    }
    let mut opened = held.clone();
    taken_out_of_the_rows(&mut opened, true);
    let now = Resolver::new(doc);
    let mut found: Vec<(Owner, usize, Vec<u32>, Stated<'_>)> = Vec::new();
    for (at, master) in doc.masters.iter().enumerate() {
        let lists = held.masters.iter().zip(opened.masters.iter()).find(|(was, _)| was.id == master.id);
        if let Some((was, silent)) = lists.filter(|(was, silent)| !Arc::ptr_eq(was, silent)) {
            let owner = Owner::Master(master.id);
            let texts = left_alone(&now, owner, &master.shapes, &stated(&was.shapes, &silent.shapes));
            found.extend(texts.into_iter().map(|(path, text)| (owner, at, path, text)));
        }
    }
    for (at, page) in doc.pages.iter().enumerate() {
        let lists = held.pages.iter().zip(opened.pages.iter()).find(|(was, _)| was.id == page.id);
        if let Some((was, silent)) = lists.filter(|(was, silent)| !Arc::ptr_eq(was, silent)) {
            let owner = Owner::Page(page.id);
            let texts = left_alone(&now, owner, &page.shapes, &stated(&was.shapes, &silent.shapes));
            found.extend(texts.into_iter().map(|(path, text)| (owner, at, path, text)));
        }
    }
    if found.is_empty() || !is_stated() {
        return None;
    }
    let mut out = doc.clone();
    for (owner, at, path, text) in found {
        let list = match owner {
            Owner::Page(_) => out.pages.get_mut(at).map(|page| &mut Arc::make_mut(page).shapes),
            Owner::Master(_) => out.masters.get_mut(at).map(|master| &mut Arc::make_mut(master).shapes),
        };
        let Some(shape) = list.and_then(|list| shape_mut(list, &path)) else { continue };
        if let Ok(rows) = shape.counted_sheet().section_mut(&SectionKey::new(LETTERS, None)) {
            *rows = Section::clone(text.rows);
            shape.text = text.words.cloned();
        }
    }
    Some(out)
}

/// The texts of `was`, a list of the file, whose rows of letters are others in `silent`, the same list as the opening leaves it: by the `ID` of the shape, the first with it where a hostile file repeats one.
fn stated<'h>(was: &'h ShapeList, silent: &'h ShapeList) -> HashMap<u32, Option<Stated<'h>>> {
    let mut texts = HashMap::new();
    each_shape(was, |path, shape| {
        let Entry::Vacant(slot) = texts.entry(shape.id) else { return };
        let silent = shape_at(silent, path).filter(|silent| !Arc::ptr_eq(&shape.sheet, &silent.sheet));
        slot.insert(silent.and_then(|silent| {
            let (rows, silent_rows) = (rows_of_letters(shape)?, rows_of_letters(silent)?);
            Some(Stated { rows, words: shape.text.as_ref(), silent_rows, silent_words: silent.text.as_ref() })
        }));
    });
    texts
}

/// The shapes of `shapes`, a list of the drawing, whose text is one of `texts` and was left alone, by their paths.
fn left_alone<'h>(now: &Resolver<'_>, owner: Owner, shapes: &ShapeList, texts: &HashMap<u32, Option<Stated<'h>>>) -> Vec<(Vec<u32>, Stated<'h>)> {
    let mut found = Vec::new();
    each_shape(shapes, |path, shape| {
        let Some(Some(text)) = texts.get(&shape.id) else { return };
        let sheet = SheetRef::Shape(ShapeRef { owner, path: path.to_vec() });
        if !shape.del && text.is_left_alone(shape, &sheet, now) {
            found.push((path.to_vec(), *text));
        }
    });
    found
}

/// The section of the rows of letters of `shape`, where it holds one that is not deleted.
fn rows_of_letters(shape: &Shape) -> Option<&Arc<Section>> {
    shape.sheet.sections.iter().find(|section| section.name.as_str() == LETTERS && section.ix.is_none() && !section.del)
}
