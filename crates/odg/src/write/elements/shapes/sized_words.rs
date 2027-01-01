//! The size and the face that a text has when it states none, said in the markup: LibreOffice takes no size from a default or from a shape's style, and draws a text with no
//! face in one of its own.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, Lookup, Owner, Reading, RowKey, Shape, ShapeRef, SheetRef, TextPart, Value};

use super::{NewShape, Paragraphs, WriteError, paragraphs};
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::ScanPage;
use crate::write::model::text_model::inherited_run_size;
use crate::write::splice;

impl Editor<'_, '_> {
    /// [`Self::paragraphs_text`], **with the size and the face the text has when it states none said**: LibreOffice draws text that says no size at 18 points where the root says 12,
    /// and takes no size from a default or a shape's style, so each paragraph's characters are put in a span of one shared style that says it. A text whose rows all state both is written as it was,
    /// and so is the text of a shape read from a file (`as_read`) where that file is written whole: another program's text is drawn as it draws it. In a save into a file the shape is a new one, a copy
    /// of a shape of the file, whose words may have been typed since.
    pub(super) fn paragraphs_sized(&mut self, n: &NewShape, pfx: &Pfx, as_read: bool) -> Result<Paragraphs, WriteError> {
        let mut made = self.paragraphs_text(n, pfx)?;
        if as_read && self.work.model_path || !made.1 {
            return Ok(made);
        }
        made.0 = self.sized(std::mem::take(&mut made.0), &n.shape, &n.at, pfx)?;
        Ok(made)
    }

    /// The paragraphs `xml`, each paragraph's characters in a span of the size and the face the text of `shape` has when it states none ([`Self::unsized_run_size`], [`Self::unnamed_run_face`]).
    fn sized(&mut self, xml: String, shape: &Shape, at: &ShapeRef, pfx: &Pfx) -> Result<String, WriteError> {
        let used = rows_used(shape);
        let (inches, face) = (self.unsized_run_size(shape, &used, at), self.unnamed_run_face(shape, &used, at));
        if inches.is_none() && face.is_none() {
            return Ok(xml);
        }
        let style = self.default_run_style(inches, face.as_deref())?;
        let spanned = paragraphs::text::wrap_paragraphs(&xml, &pfx.text, &style, self.markup_left());
        // (The paragraphs are counted: the spans are what is added.)
        self.count_markup(spanned.len().saturating_sub(xml.len()))?;
        Ok(spanned)
    }

    /// The size the text of `shape` has where a row of those `used` states none, from the root or the master of the shape `at` (`inherited_run_size`), in inches: `None` when each states a `Size` of its
    /// own, and when the first that has none comes to no size of the root's or the master's.
    fn unsized_run_size(&self, shape: &Shape, used: &BTreeSet<u32>, at: &ShapeRef) -> Option<f64> {
        let stated = |ix: u32| run_cell(shape, ix, "Size").is_some();
        let ix = used.iter().copied().find(|ix| !stated(*ix))?;
        let at = SheetRef::Shape(at.clone());
        let cell = inherited_run_size(&self.resolver, &at, ix)?;
        cell.value.as_ref()?.number().filter(|v| v.is_finite() && *v > 0.0)
    }

    /// The face the text of `shape` is drawn in where a row of those `used` names none, as the caller found it (`WriteOptions::text_faces`): `None` when each names one, when the caller knows none and
    /// for a name that no file can hold. The word that stands for the theme's face (`Themed`) and the number 0 name none.
    fn unnamed_run_face(&self, shape: &Shape, used: &BTreeSet<u32>, at: &ShapeRef) -> Option<Arc<str>> {
        let Owner::Page(page) = at.owner else { return None };
        let named = |ix: u32| {
            run_cell(shape, ix, "Font").is_some_and(|font| !matches!(font.reading(), Reading::Empty | Reading::Themed) && font.number() != Some(0.0))
        };
        if used.iter().all(|ix| named(*ix)) {
            return None;
        }
        self.work.text_faces.get(&(page, shape.id)).filter(|face| !face.is_empty() && !splice::has_bad_char(face) && !face.contains('\r')).cloned()
    }

    /// The paragraphs of a face's words (`w`, the shape [`crate::write::elements::groups::words_of`] gave), the plain characters written, and whether they say a look in a save into a file: runs,
    /// paragraphs, lists and fields, or plain characters for words of characters alone in a save into a file, as a new shape's text is written ([`Self::rich_text_of`]). **They say the size the
    /// words have when they state none**, as a shape's do ([`Self::paragraphs_sized`]); words read from a file are as that file has them.
    pub(in crate::write) fn face_paragraphs(
        &mut self,
        (w, at): (&Shape, Option<&ShapeRef>),
        scan: &ScanPage,
        pfx: &Pfx,
        page_at: usize,
    ) -> Result<(String, String, bool), WriteError> {
        if (self.work.model_path || self.text_has_a_look(w)?)
            && let Some(rich) = self.rich_text(w, scan, pfx, page_at, None)?
        {
            return Ok((self.face_sized(w, at, rich.xml, pfx)?, rich.plain, rich.look));
        }
        let (xml, _, _, plain, _) = self.plain_paragraphs(w.text.as_deref(), pfx)?;
        let xml = if plain.is_empty() { xml } else { self.face_sized(w, at, xml, pfx)? };
        Ok((xml, plain, false))
    }

    /// The paragraphs `xml` of a face's words, each in a span of the size and the face the words `w` of the group `at` have when they state none.
    fn face_sized(&mut self, w: &Shape, at: Option<&ShapeRef>, xml: String, pfx: &Pfx) -> Result<String, WriteError> {
        let read = w.text.as_deref().and_then(|text| text.ext.get()).is_some_and(|held| held.odf.is_of_a_file());
        match at.filter(|_| !read) {
            Some(at) => self.sized(xml, w, at, pfx),
            None => Ok(xml),
        }
    }
}

/// The rows of `Character` that the characters of the text of `shape` are on: row 0 until a marker names another.
fn rows_used(shape: &Shape) -> BTreeSet<u32> {
    let (mut row, mut used) = (0u32, BTreeSet::new());
    for part in shape.text.iter().flat_map(|text| text.parts.iter()) {
        match part {
            TextPart::Cp(ix) => row = *ix,
            TextPart::Chars(c) | TextPart::Hidden(c) if !c.is_empty() => {
                used.insert(row);
            }
            TextPart::Fld { text, .. } if !text.is_empty() => {
                used.insert(row);
            }
            _ => {}
        }
    }
    used
}

/// The value that the row `ix` of `Character` of `shape` holds for `cell`.
fn run_cell<'s>(shape: &'s Shape, ix: u32, cell: &str) -> Option<&'s Value> {
    match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(ix), cell)) {
        Lookup::Found(cell) => cell.value.as_ref(),
        _ => None,
    }
}
