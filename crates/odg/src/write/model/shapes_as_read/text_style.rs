//! The paragraph style a shape of a file names for its text by `draw:text-style-name`: written under that name, or one of its own, with what the shape's paragraph row says.

use std::sync::Arc;

use diacraft_doc::Sheet;

use crate::write::WriteError;
use crate::write::changes::compare::NewShape;
use crate::write::elements::shapes::{Editor, KeptMarkup, Parents};
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{DRAW_URI, Fam};
use crate::write::model::sheets::row_zero;
use crate::write::paragraphs::runs::Props;
use crate::write::styling::styles::{InPart, Written};

/// The attribute of a shape that names the paragraph style of its text.
const NAMED_BY: &str = "draw:text-style-name";

impl Editor<'_, '_> {
    /// The automatic paragraph style a shape of a file names for its text by `draw:text-style-name`, which is written among the attributes it kept, is **noted** here and written once at the
    /// end of the part by [`Editor::put_held_paragraphs`], with what the paragraph row of `sheet` says (a paragraph of the file that names the style has it written by the text writer by
    /// then). The shapes that name one style, put words at one side and have the same parents share it; a shape that differs takes a name of its own. A common style of the name is the one named: no
    /// automatic style is written in front of it. A save into a file names the file's own style while the file has it and it puts the words where they are. A shape with no text whose kept empty
    /// paragraph says its rows names the style as it was, and so does one whose first paragraph says no side, for a style that the drawing keeps whole. `parents` are those of the shape's links
    /// (`Editor::parents_of`).
    pub(in crate::write) fn text_style_element(&mut self, sheet: &Sheet, parents: &Parents) -> Result<(), WriteError> {
        self.text_style_beside(sheet, parents, self.kept.beside.says_the_rows)
    }

    /// A shape of a file that a save into a file writes from the model takes nothing else of the file's markup, but it keeps the name of the paragraph style that the file names for its text while
    /// the drawing keeps that style whole and the first paragraph says no side of its own: no cell says the side of the style, which places a line wider than its area.
    pub(in crate::write) fn keep_named_side(&mut self, n: &NewShape, pfx: &Pfx, out: &mut KeptMarkup) -> Result<(), WriteError> {
        let Some(name) = n.shape.ext.get().and_then(|data| data.odf.kept.raw.get(NAMED_BY)) else { return Ok(()) };
        let says_a_side = row_zero(&n.shape.sheet, "Paragraph").is_some_and(|row| row.cells.contains_key("HorzAlign"));
        // (The kept names are those of the usual prefix, so a file that binds the drawing's namespace to another has the name of the writer.)
        if says_a_side || pfx.draw != "draw" || !self.keeps_whole("paragraph", name)? {
            return Ok(());
        }
        self.work.charge_copy(name.len(), self.limits)?;
        out.beside.keeps_named = true;
        out.attrs.push((NAMED_BY.to_owned(), name.to_owned(), Some(DRAW_URI.to_owned())));
        Ok(())
    }

    /// [`Editor::text_style_element`]. `as_it_was` tells that the words of the shape are markup kept as it was, or none, so the style is named with all that the file said of it.
    pub(in crate::write) fn text_style_beside(&mut self, sheet: &Sheet, parents: &Parents, as_it_was: bool) -> Result<(), WriteError> {
        let Some(name) = self.kept.attrs.iter().find(|(n, _, _)| n == NAMED_BY).map(|(_, v, _)| v.clone()) else { return Ok(()) };
        self.work.charge_steps(1)?;
        if self.commons.contains(&name) {
            return Ok(());
        }
        // The row of a shape with no text is what its kept empty paragraph makes of that style's: the part holds the style as the file had it, or is given it, and it is the one named.
        if as_it_was && self.holds_style(Fam::Paragraph, &name) {
            return Ok(());
        }
        // Where the first paragraph's row says no side, that of the named style places a line wider than its area, so the style is named as the file had it: the part holds it,
        // or the drawing keeps it whole.
        let says_no_side = row_zero(sheet, "Paragraph").is_none_or(|row| !row.cells.contains_key("HorzAlign"));
        if says_no_side && self.holds_side(&name)? {
            return Ok(());
        }
        if (as_it_was || says_no_side) && self.keeps_whole("paragraph", &name)? {
            if let Some(new) = self.name_that_leads("paragraph", &name)? {
                self.name_text_style(new.to_string());
            }
            return Ok(());
        }
        let props = self.first_row_props(sheet, true)?.unwrap_or_else(|| Arc::new(Props::nothing()));
        // A name that the file has no style of stays as the file has it, where there is nothing to say of the style.
        let is_missing = self.book.as_ref().is_some_and(|book| book.is_missing(&name));
        if is_missing && props.key.is_empty() && *parents == Parents::default() {
            return Ok(());
        }
        self.work.charge_copy(parents.graphic.iter().chain(&parents.text).map(String::len).sum(), self.limits)?;
        if self.kept.beside.no_words && props.key.is_empty() && self.note_name_alone(&name, parents)? {
            return Ok(());
        }
        let side = row_zero(sheet, "Paragraph").and_then(|row| row.cells.get("HorzAlign")).and_then(|cell| cell.value.as_ref()?.number());
        let side = (name.clone(), side.filter(|side| *side != 0.0).map(f64::to_bits), parents.clone());
        let key = (name.clone(), props.key.clone(), parents.clone());
        let known = self.book.as_ref().and_then(|book| book.held_paragraphs.names.get(&key).cloned());
        let written = match known {
            Some(written) => written,
            None => {
                // The file's style of the name, which the part holds as it was for the kept markup that names it, is the shape's while it says what the shape's row does.
                let in_part = self.row_in_part(&name, &props, parents)?;
                let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
                if in_part == InPart::Same {
                    if let Some(at) = book.find_def(&name, Fam::Paragraph) {
                        book.add_reference(at);
                    }
                    book.held_paragraphs.names.insert(key, name);
                    return Ok(());
                }
                // The paragraphs say the rest of themselves, so a style made for a shape with the same parents that puts words at the same side is this shape's too.
                if let Some(written) = book.held_paragraphs.sides.get(&side).filter(|_| self.work.model_path).cloned() {
                    book.held_paragraphs.names.insert(key, written.clone());
                    written
                } else {
                    let taken = is_missing || in_part == InPart::Other || book.names.is_made(&name);
                    let written = if taken { book.names.next(Fam::Paragraph) } else { name.clone() };
                    book.names.make(&written);
                    book.held_paragraphs.styles.insert(written.clone(), (name.clone(), props, parents.clone()));
                    book.held_paragraphs.names.insert(key, written.clone());
                    book.held_paragraphs.sides.insert(side, written.clone());
                    written
                }
            }
        };
        if written != name {
            self.name_text_style(written);
        }
        Ok(())
    }

    /// Notes the paragraph style `name` for a shape with no words whose row says nothing, where a drawing with no file has no style of the name yet: a shape with words takes the name for its own style, and else an
    /// empty one is written. Gives whether it was noted.
    fn note_name_alone(&mut self, name: &str, parents: &Parents) -> Result<bool, WriteError> {
        if !self.work.model_path {
            return Ok(false);
        }
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        if book.is_missing(name) || book.find_def(name, Fam::Paragraph).is_some() {
            return Ok(false);
        }
        let name = name.to_owned();
        book.names.avoid(std::slice::from_ref(&name));
        book.held_paragraphs.styles.entry(name.clone()).or_insert_with(|| (name, Arc::new(Props::nothing()), parents.clone()));
        Ok(true)
    }

    /// The shape names the paragraph style `name` for its text.
    fn name_text_style(&mut self, name: String) {
        if let Some(attr) = self.kept.attrs.iter_mut().find(|(n, _, _)| n == NAMED_BY) {
            attr.1 = name;
        }
    }

    /// What the part holds of the paragraph style `name` beside the one that says `props` under the parent that `parents` give it: a style of another parent is another style. (What the look leaves out of a style is counted when the style is written.)
    fn row_in_part(&mut self, name: &str, props: &Props, parents: &Parents) -> Result<InPart, WriteError> {
        if self.book.as_ref().is_none_or(|book| book.find_def(name, Fam::Paragraph).is_none()) {
            return Ok(InPart::No);
        }
        let left = self.texts.style_attributes_left;
        let ops = self.style_ops_without(props, &[])?;
        let (kept, parent_stays) = self.remainder_of_text_link(name, &ops, parents)?;
        let made = self.named_style(Fam::Paragraph, (name, name), &ops, &[], Some(kept), &[])?;
        self.texts.style_attributes_left = left;
        let made = made.as_ref().map(|made| made.text.as_str());
        if !self.work.model_path {
            return self.text_style_in_file(name, made);
        }
        let in_part = self.text_style_beside_row(name, made)?;
        Ok(if in_part == InPart::Same && !parent_stays { InPart::Other } else { in_part })
    }

    /// Writes the paragraph styles the shapes' `draw:text-style-name` names that no style of the text writer stands for (see [`Editor::text_style_element`]): each once, in the order of
    /// their names, with what its shapes' rows say and what the file's style of the name kept, empty when there is nothing of either. A name the text writer made a style under is left to it.
    pub(crate) fn put_held_paragraphs(&mut self) -> Result<(), WriteError> {
        let styles = match self.book.as_mut() {
            Some(book) => std::mem::take(&mut book.held_paragraphs.styles),
            None => return Ok(()),
        };
        for (name, (source, props, parents)) in styles {
            if self.work.written_styles.texts.contains(&(self.part, false, name.clone())) {
                continue;
            }
            self.work.charge_steps(1)?;
            let ops = self.style_ops_without(&props, &[])?;
            if self.make_style_of_text_link(&name, &source, &ops, &parents)? {
                self.work.written_styles.of_shapes.insert((self.part, source));
                continue;
            }
            let scope = self
                .book
                .as_ref()
                .and_then(|b| b.auto.as_ref())
                .map(|a| a.scope)
                .ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
            let pfx = Pfx::of(&mut self.scopes, scope, self.work);
            self.put_style(format!(
                "<{0}:style {0}:name=\"{1}\" {0}:family=\"paragraph\"{2}/>",
                pfx.style,
                crate::write::splice::escape_value(&name, b'"'),
                pfx.declare
            ))?;
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
            book.written.push(Written { name, family: Fam::Paragraph, attrs: Vec::new(), prop: 0 });
        }
        Ok(())
    }
}
