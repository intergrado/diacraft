//! The look that the first word of a shape with none will have, on the one empty paragraph of its element.

use diacraft_doc::{ShapeType, Sheet};

use super::{Editor, Written};
use crate::read::values::names::Ns;
use crate::write::elements::own::Tier2Edit;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{Fam, Kid, ScanShape};
use crate::write::paragraphs::runs::Props;
use crate::write::{WriteError, splice};

impl Editor<'_, '_> {
    /// Has the empty paragraph of the shape whose element is `shape` name a style that says the first rows of `sheet`, so that another program gives a word typed there the look that DiaCraft gives it. The
    /// rows ride in DiaCraft's data all the same, and are read from there. **An element with no paragraph, with more than one, or with one in a list keeps what it has**: the data alone says the format.
    pub(crate) fn dress_empty_paragraph(&mut self, shape: &ScanShape, sheet: &Sheet) -> Result<(), WriteError> {
        let mut paragraphs = self.kids_of(shape).iter().filter(|kid| matches!(kid, Kid::Para { .. }));
        let (first, more) = (paragraphs.next().cloned(), paragraphs.next().is_some());
        let Some(Kid::Para { open, empty, close_start, scope, item: None, list: None, .. }) = first.filter(|_| !more) else { return Ok(()) };
        if !empty && close_start != open.1 {
            return Ok(());
        }
        let paragraph = self.first_row_props(sheet, true)?;
        let run = self.first_row_props(sheet, false)?;
        let name = self.look_style(paragraph.as_deref(), run.as_deref())?;
        self.set_style_name(open, scope, name.as_deref(), Fam::Paragraph)
    }

    /// The automatic paragraph style that says what `paragraph` and `run` do, in its two properties elements: made once for the rows of the save, and `None` for rows that say nothing.
    fn look_style(&mut self, paragraph: Option<&Props>, run: Option<&Props>) -> Result<Option<String>, WriteError> {
        let nothing = Props::nothing();
        let (paragraph, run) = (paragraph.unwrap_or(&nothing), run.unwrap_or(&nothing));
        if !run.writes() {
            return if paragraph.writes() { self.style_for(Fam::Paragraph, paragraph) } else { Ok(None) };
        }
        // (No row's own key holds this character.)
        let key = format!("{}\u{0}{}", paragraph.key, run.key);
        if let Some(done) = self.texts.made.get(&Fam::Paragraph).and_then(|made| made.get(&key)) {
            return Ok(done.clone());
        }
        let ops = [self.style_ops(paragraph)?, self.style_ops(run)?];
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a text format without the styles of the part"))?;
        let name = book.names.next(Fam::Paragraph);
        let scope =
            book.auto.as_ref().map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let (inner, s) = (pfx.without_declarations(), &pfx.style);
        let mut wrote: [Vec<(Ns, &'static str)>; 2] = Default::default();
        let mut said = String::new();
        for ((ops, wrote), element) in ops.iter().zip(&mut wrote).zip(["paragraph-properties", "text-properties"]) {
            let attrs = self.ctx().attributes(&inner, ops, wrote)?;
            if !attrs.is_empty() {
                said.push_str(&format!("<{s}:{element}{attrs}/>"));
            }
        }
        self.put_style(format!(
            "<{s}:style {s}:name=\"{}\" {s}:family=\"paragraph\"{}>{said}</{s}:style>",
            splice::escape_value(&name, b'"'),
            pfx.declare
        ))?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a text format without the styles of the part"))?;
        for (attrs, prop) in wrote.into_iter().zip([1, 2]).filter(|(attrs, _)| !attrs.is_empty()) {
            book.written.push(Written { name: name.clone(), family: Fam::Paragraph, attrs, prop });
        }
        let made = self.texts.made.entry(Fam::Paragraph).or_default();
        made.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
        made.insert(key, Some(name.clone()));
        Ok(Some(name))
    }
}

/// Whether the edit `edit` of a shape's data changed the rows of a text that the shape has not: a format set where there are no words. A picture's words are its image's, and are written there.
pub(crate) fn has_a_look(edit: Option<&Tier2Edit>) -> bool {
    edit.is_some_and(|edit| edit.delta.text && edit.model.text.is_none() && edit.model.kind != ShapeType::Foreign)
}
