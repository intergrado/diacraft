//! The page fields of a drawing whose words are a placeholder, given the words that a read of the `.odg` gives ([`with_page_fields_worked_out`]).
//!
//! Another program writes a placeholder (`<number>`, `<count>`) into the field of a page's number or of the count of the pages, and works the field out when it draws the page. The reader does the same
//! ([`page_words`]). An earlier DiaCraft did not, and a VSDX file or a `.diacraft` file that it saved of such a drawing holds the placeholder as the words that the field shows. Written into an `.odg` as they
//! are, they would be read back as others.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{
    CachedUnit, CellAddr, CellEdit, CellWrite, Document, OdfText, Owner, Resolver, RowKey, Shape, ShapeRef, SheetRef, Source, Text, TextPart, Value,
    WriteOrigin, stamp_characters,
};

use super::runs_model::{Inline, ModelPara, characters_stamp, model_paragraphs};
use super::text_model::{field_element, same_paragraphs::same_paragraphs};
use crate::read::elements::text::page_words::{is_placeholder, page_words};
use crate::read::kept::shape_way::{each_shape, shape_mut};
use crate::write::WriteWork;

/// A field whose words changed or not: the characters of its paragraph it stood on, and those it stands on now.
struct MovedField {
    was: (usize, usize),
    is: (usize, usize),
}

/// What a shape is given: its text, unless it shows that of its master, and the value of each `Field` row that said the placeholder, by the number of the row.
struct WorkedOut {
    text: Option<Text>,
    values: Vec<(u32, Arc<str>)>,
}

/// The fields of one shape, on the page `page`: its number, and the count of the pages.
struct Fields<'r, 'd> {
    resolver: &'r Resolver<'d>,
    at: ShapeRef,
    page: (usize, usize),
}

impl Fields<'_, '_> {
    /// What `shape`, which stands here, is given, or `None` for a shape with no such field.
    fn worked_out(&self, shape: &Shape) -> Option<WorkedOut> {
        let own = shape.text.as_deref();
        let text = match own {
            Some(text) => text,
            None => self.resolver.shape(&self.resolver.master_step(&self.at).ok()??.shape)?.text.as_deref()?,
        };
        let mut words: HashMap<u32, Option<Arc<str>>> = HashMap::new();
        let mut values = Vec::new();
        let mut is = text.clone();
        for part in &mut is.parts {
            let TextPart::Fld { ix, text: shown } = part else { continue };
            if !is_placeholder(shown) {
                continue;
            }
            let given = words.entry(*ix).or_insert_with(|| {
                let (given, says_it) = self.words_of(*ix, shown, own.is_some())?;
                if says_it {
                    values.push((*ix, Arc::clone(&given)));
                }
                Some(given)
            });
            if let Some(given) = given {
                *shown = Arc::clone(given);
            }
        }
        if own.is_none() {
            return (!values.is_empty()).then_some(WorkedOut { text: None, values });
        }
        if !words.values().any(Option::is_some) {
            return None;
        }
        if let Some(odf) = text.ext.get().and_then(|kept| followed(&kept.odf, text, &is)) {
            is.ext.make_mut().odf = odf;
        }
        Some(WorkedOut { text: Some(is), values })
    }

    /// The number that the field of the row `ix` stands for, whose words are `stored`, and whether the value of the row is given it: one that says the placeholder, of the shape itself where the text is.
    fn words_of(&self, ix: u32, stored: &str, is_own: bool) -> Option<(Arc<str>, bool)> {
        let row = self.resolver.resolve(&SheetRef::Shape(self.at.clone()), &value_at(ix))?;
        let kind = field_element(row.formula.cell?.formula.text()?)?;
        let says_it = row.value.cell.and_then(|cell| cell.value.as_ref()).is_some_and(|value| value.text() == stored);
        Some((Arc::from(page_words(kind, stored, Some(self.page))?), says_it && (!is_own || row.value.source == Source::Local)))
    }
}

/// The copy of `doc` in which each field of a page's number and of the count of the pages shows the number, whose words were a placeholder in angle brackets. `None` when there is none: the drawing is
/// written as it is.
///
/// Only the words of the field change and the value of its row that says the same, with the places of the held runs that stand after them. A shape that shows the text of its master is given a value of its own
/// for the row, as an update of its fields gives it. **A field of a background page stays**: it is one of the file's master page, and each page shows its own number there. A field with other words stays too, and
/// so do words that no field shows. A drawing with no such field costs a look at the parts of its texts.
#[must_use]
pub fn with_page_fields_worked_out(doc: &Document) -> Option<Document> {
    let mut of_masters = false;
    for master in doc.masters.iter() {
        each_shape(&master.shapes, |_, shape| of_masters |= shape.text.as_deref().is_some_and(shows_a_placeholder));
    }
    let count = doc.pages.iter().filter(|page| !page.background).count();
    let pages = doc.pages.iter().enumerate().filter(|(_, page)| !page.background).zip(1usize..);
    let resolver = Resolver::new(doc);
    let mut found: Vec<(usize, ShapeRef, WorkedOut)> = Vec::new();
    for ((place, page), number) in pages {
        each_shape(&page.shapes, |path, shape| {
            let is_asked = match shape.text.as_deref() {
                Some(text) => shows_a_placeholder(text),
                None => of_masters && (shape.master.is_some() || shape.master_shape.is_some()),
            };
            if is_asked {
                let at = ShapeRef { owner: Owner::Page(page.id), path: path.to_vec() };
                let shown = Fields { resolver: &resolver, at: at.clone(), page: (number, count) }.worked_out(shape);
                found.extend(shown.map(|shown| (place, at, shown)));
            }
        });
    }
    if found.is_empty() {
        return None;
    }
    let mut doc = doc.clone();
    let writes = found.iter().flat_map(|(_, at, shown)| shown.values.iter().map(|(ix, words)| (SheetRef::Shape(at.clone()), value_of(*ix, words))));
    doc.write_batch(writes.collect()).ok()?;
    for (place, at, shown) in found {
        let shape = doc.pages.get_mut(place).and_then(|page| shape_mut(&mut Arc::make_mut(page).shapes, &at.path));
        if let (Some(shape), Some(text)) = (shape, shown.text) {
            shape.text = Some(Arc::new(text));
        }
    }
    Some(doc)
}

/// Whether a field of `text` shows a placeholder.
fn shows_a_placeholder(text: &Text) -> bool {
    text.parts.iter().any(|part| matches!(part, TextPart::Fld { text: shown, .. } if is_placeholder(shown)))
}

/// The place of the value of the `Field` row `ix`.
fn value_at(ix: u32) -> CellAddr {
    CellAddr::in_row("Field", None, RowKey::Ix(ix), "Value")
}

/// Keeps `words` as what the formula of the `Field` row `ix` gave, whose formula stays.
fn value_of(ix: u32, words: &Arc<str>) -> CellWrite {
    let edit = CellEdit::Cached { value: Value::from_shared(Arc::clone(words)), error: None, unit: CachedUnit::Clear };
    CellWrite { addr: value_at(ix), edit, origin: WriteOrigin::Evaluation }
}

/// The markup `odf` that a file gave the text `was`, for the text `is`, whose fields alone show other words: the runs and the links stand round the same characters. `None` where it says nothing of
/// those characters.
fn followed(odf: &OdfText, was: &Text, is: &Text) -> Option<OdfText> {
    let (before, after) = (model_paragraphs(was, &mut 0).ok()?, model_paragraphs(is, &mut 0).ok()?);
    if before.paras.len() != after.paras.len() {
        return None;
    }
    let fields: Vec<Vec<MovedField>> = before.paras.iter().zip(&after.paras).map(|(was, is)| moved_fields(was, is)).collect::<Option<_>>()?;
    let same = same_paragraphs(&before.paras, &odf.paragraphs, &mut WriteWork::default(), &mut 0).ok()?;
    let mut odf = odf.clone();
    for ((para, fields), at) in after.paras.iter().zip(&fields).zip(same) {
        if let Some(held) = at.and_then(|at| odf.paragraphs.get_mut(at)) {
            for run in &mut held.runs {
                (run.from, run.to) = (moved(run.from, fields), moved(run.to, fields));
            }
            held.characters = Some(characters_stamp(para, held.runs.iter().map(|run| (run.from, run.to))));
        }
    }
    if let Some(links) = odf.links.as_mut().filter(|links| links.characters == stamp_characters(was)) {
        let links = Arc::make_mut(links);
        for place in &mut links.places {
            if let Some(fields) = usize::try_from(place.at).ok().and_then(|at| fields.get(at)) {
                (place.from, place.to) = (moved(place.from, fields), moved(place.to, fields));
            }
        }
        links.characters = stamp_characters(is);
    }
    Some(odf)
}

/// The fields of the paragraph `was`, each with its place in `is`, which is the same paragraph with other words in its fields. `None` where the two hold other things.
fn moved_fields(was: &ModelPara<'_>, is: &ModelPara<'_>) -> Option<Vec<MovedField>> {
    let mut fields = Vec::new();
    for pair in was.inlines.iter().zip(&is.inlines) {
        match pair {
            (Inline::Field { at: from, len: old, .. }, Inline::Field { at, len, .. }) => {
                fields.push(MovedField { was: (*from, from.saturating_add(*old)), is: (*at, at.saturating_add(*len)) });
            }
            (Inline::Mark { .. }, Inline::Mark { .. }) => {}
            _ => return None,
        }
    }
    (was.inlines.len() == is.inlines.len()).then_some(fields)
}

/// Where the character `place` of a paragraph stands once its fields `fields`, in the order they have in it, show other words.
fn moved(place: u32, fields: &[MovedField]) -> u32 {
    let was = usize::try_from(place).unwrap_or(usize::MAX);
    let over = fields.partition_point(|field| field.was.1 <= was);
    let is = match (fields.get(over).filter(|field| field.was.0 < was), over.checked_sub(1).and_then(|before| fields.get(before))) {
        // In a field.
        (Some(field), _) => field.is.0.saturating_add(was.saturating_sub(field.was.0)).min(field.is.1),
        (None, Some(before)) => before.is.1.saturating_add(was.saturating_sub(before.was.1)),
        (None, None) => was,
    };
    u32::try_from(is).unwrap_or(u32::MAX)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/page_fields/tests.rs"]
mod tests;
