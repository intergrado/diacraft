//! The words of a shape at Change Shape (R31 (m)): they go along, with the format of their letters and paragraphs, and land
//! where typing on the new shape would put them. A field that names a cell goes on naming it (`field_refs`), and one that cannot keeps the words it showed.

use std::sync::Arc;

use diacraft_doc::{Cell, Document, Section, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Text, TextPart};

use crate::draw::{Problem, Reader, field_refs, shape_mut, shows_something, typing_member, words_holder};

/// The sections that say how words look and what their fields show.
const OF_WORDS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The words of a shape before it is changed.
pub(super) struct Words {
    text: Arc<Text>,
    sections: Vec<Arc<Section>>,
    /// They stood on a member of the shape, not on the shape itself.
    on_member: bool,
}

impl Words {
    /// The cells of the fields, which name shapes by `ID`: the `ID`s of the change are followed in them.
    pub(super) fn field_cells(&mut self) -> impl Iterator<Item = &mut Cell> {
        self.sections
            .iter_mut()
            .filter(|section| section.name.as_str() == "Field")
            .flat_map(|section| Arc::make_mut(section).rows.iter_mut().flat_map(|row| Arc::make_mut(row).cells.iter_mut().map(|(_, cell)| cell)))
    }

    /// Puts these words where typing on the changed shape at `at` of `page` would put them: on the member that typing goes to, else on the shape itself. `master_has_text` says that
    /// the new master's own shape has words, which the shape that gave its words away must not show again.
    pub(super) fn put(mut self, doc: &mut Document, page: u32, at: &ShapeRef, master_has_text: bool) -> Result<(), Problem> {
        let to = typing_member(&Reader::new(doc), at);
        // Words that stood on the shape and stay there are as the merged sheet holds them.
        if to == *at && !self.on_member {
            return Ok(());
        }
        let id = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?.id;
        if to == *at {
            self.rewrite(|source| field_refs::unqualified(source, id));
        } else if !self.on_member {
            self.rewrite(|source| field_refs::qualified(source, id));
        }
        if to != *at {
            let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
            shape.text = master_has_text.then(|| Arc::new(Text::default()));
            shape.counted_sheet().remove_sections(|section| section.name.as_str() == "Field");
        }
        let shape = shape_mut(doc, page, &to.path).ok_or_else(|| Problem::failed("the shape went away"))?;
        shape.text = Some(Arc::clone(&self.text));
        let mut counted = shape.counted_sheet();
        // A shape that takes the words of its old member drops what the old group held of them; a member keeps what the words do not bring.
        if to == *at {
            counted.remove_sections(|section| OF_WORDS.contains(&section.name.as_str()));
        } else {
            counted.remove_sections(|section| self.sections.iter().any(|held| held.name == section.name && held.ix == section.ix));
        }
        for section in &self.sections {
            counted.push_section(Arc::clone(section));
        }
        flatten_broken(doc, page, &to)
    }

    /// Rewrites the formulas of the fields by `with`, which answers `None` for a formula that stays.
    fn rewrite(&mut self, with: impl Fn(&str) -> Option<String>) {
        for cell in self.field_cells() {
            let Some(source) = cell.formula.text() else { continue };
            let Some(rewritten) = with(source) else { continue };
            cell.formula = Cell::with_formula(&rewritten, None).formula;
        }
    }
}

/// The words of the shape at `at` of `doc`, which is `shape`: its own when it shows any, else those of the member that typing goes to (`draw::words_holder`). `None` when it holds none.
/// The words of the other members are not carried.
pub(super) fn of(doc: &Document, at: &ShapeRef, shape: &Shape) -> Option<Words> {
    // Only a group may hold its words on a member: a plain shape is read as it is, without a reader of the drawing.
    let holder = if shape.kind == ShapeType::Group { words_holder(&Reader::new(doc), at) } else { at.clone() };
    let held = if holder == *at { shape } else { doc.shape(&holder)? };
    let text = held.text.as_ref().filter(|text| shows_something(&text.parts))?;
    let sections = held.sheet.sections.iter().filter(|section| OF_WORDS.contains(&section.name.as_str())).cloned().collect();
    Some(Words { text: Arc::clone(text), sections, on_member: holder != *at })
}

/// Gives each field of the shape at `at` whose formula names a cell that is not there the words it showed, in place of the field.
fn flatten_broken(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let broken: Vec<u32> = shape
        .sheet
        .sections
        .iter()
        .filter(|section| section.name.as_str() == "Field")
        .flat_map(|section| section.rows.iter())
        .filter_map(|row| {
            let source = row.cells.get("Value")?.formula.text()?;
            let ix = row.ix?;
            (!field_refs::reads(doc, &sheet, source)).then_some(ix)
        })
        .collect();
    if broken.is_empty() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    if let Some(text) = &shape.text {
        let mut text = (**text).clone();
        for part in &mut text.parts {
            if let TextPart::Fld { ix, text: shown } = part
                && broken.contains(ix)
            {
                *part = TextPart::Chars(Arc::clone(shown));
            }
        }
        shape.text = Some(Arc::new(text));
    }
    let key = SectionKey::new("Field", None);
    if shape.sheet.section(&key).is_some()
        && let Ok(section) = shape.counted_sheet().section_mut(&key)
    {
        section.retain_rows(|row| row.ix.is_none_or(|ix| !broken.contains(&ix)));
    }
    Ok(())
}
