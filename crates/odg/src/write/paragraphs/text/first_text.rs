//! The first text of a shape whose element holds no paragraph.

use std::collections::HashMap;
use std::sync::Arc;

use super::links::came_back::without_unwritable;
use super::{Retexted, TextEdit};
use crate::write::elements::frame::Editor;
use crate::write::elements::picture_words::WORDS_OBJECT_FRAME;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{ChildKind, Kid, Kind, ScanShape};
use crate::write::paragraphs::runs::Props;
use crate::write::splice::shapes::flip::is_empty_element;
use crate::write::{WriteError, splice};

/// The words of a refusal of a text set on a shape whose element has none in its content model.
const WORDS_NO_PLACE: &str = "a text on a shape whose element in the file has no place for one (a 3-D scene or a form control)";

impl Editor<'_, '_> {
    /// Whether the shape's element holds no paragraph: other programs write such an element for a shape with no text, which the reader reads as one empty paragraph.
    pub(crate) fn holds_no_paragraph(&self, shape: &ScanShape) -> bool {
        !self.kids_of(shape).iter().any(|kid| matches!(kid, Kid::Para { .. }))
    }

    /// **The paragraphs of the model for a shape that holds none**, as new markup that stands where the shape's text does ([`Editor::put_first_text`]), and what a retext of the shape gives. The
    /// paragraphs of a list's rows are items of lists made here. A link stands round its words: the file has none, so each that the text has came back with an undo.
    pub(crate) fn first_paragraphs(&mut self, shape: &ScanShape, edit: &TextEdit) -> Result<(String, Retexted), WriteError> {
        if edit.old.iter().any(|old| !old.chars.is_empty()) {
            return Err(WriteError::Mismatch("a shape with no paragraph that the model had a text of"));
        }
        let pfx = Pfx::of(&mut self.scopes, shape.scope, self.work);
        let t = &pfx.text;
        let mut out = String::new();
        let mut styles: crate::write::StyleNames = Vec::new();
        let mut list: Option<(Arc<Props>, Vec<String>)> = None;
        let mut links_left = edit.links.as_ref().map_or(0, |links| links.lost);
        for (ix, new) in edit.new.iter().enumerate() {
            let style = self.paragraph_style(&new.pp)?;
            let shown = (new.chars.as_str(), new.runs.as_slice());
            let mut tags = edit.links.as_ref().map_or(Ok(Vec::new()), |links| links.back.tags_in(ix))?;
            links_left = links_left.saturating_add(without_unwritable(self, &mut tags)?);
            let body = if tags.is_empty() {
                self.content_of(shown, t, "", &[], (&HashMap::new(), None))?
            } else {
                self.content_with_zeros(shown, &mut tags, (t, ""), (&[], None), shape.scope)?.0
            };
            self.work.charge_copy(new.chars.len(), self.limits)?;
            self.work.charge_attribute(self.limits)?;
            let attr = style.as_deref().map(|n| format!(" {t}:style-name=\"{}\"", splice::escape_value(n, b'"'))).unwrap_or_default();
            styles.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the paragraphs of a shape", max: ix as u64 })?;
            styles.push((ix, style));
            let row = new.pp.as_ref().filter(|p| p.bullet);
            if let Some((props, items)) = list.take() {
                match row {
                    Some(p) if p.key == props.key => list = Some((props, items)),
                    _ => out.push_str(&self.list_of(&props, &items, &pfx)?),
                }
            }
            let declare = if row.is_some() { "" } else { pfx.declare.as_str() };
            let paragraph = if body.is_empty() { format!("<{t}:p{declare}{attr}/>") } else { format!("<{t}:p{declare}{attr}>{body}</{t}:p>") };
            match row {
                Some(p) => {
                    let item = format!("<{t}:list-item>{paragraph}</{t}:list-item>");
                    self.count_markup(item.len())?;
                    list.get_or_insert_with(|| (Arc::clone(p), Vec::new())).1.push(item);
                }
                None => self.push_markup(&mut out, &paragraph)?,
            }
        }
        if let Some((props, items)) = list {
            out.push_str(&self.list_of(&props, &items, &pfx)?);
        }
        self.texts.restructured = true;
        Ok((out, Retexted { styles, expect: Vec::new(), links_left }))
    }

    /// A list of the items `items`, in the list style of the row `props`.
    fn list_of(&mut self, props: &Props, items: &[String], pfx: &Pfx) -> Result<String, WriteError> {
        let name = self.list_style(props)?;
        self.work.charge_attribute(self.limits)?;
        let t = &pfx.text;
        let items = items.concat();
        let list = format!("<{t}:list{} {t}:style-name=\"{}\">{items}</{t}:list>", pfx.declare, splice::escape_value(&name, b'"'));
        // (Its items are counted.)
        self.count_markup(list.len().saturating_sub(items.len()))?;
        Ok(list)
    }

    /// Puts the first text of the shape, `text`, where the element's content model has it ([ODF 1.4 Part 3 §10.3, §10.4.3, §10.6]): after the title, the description and the
    /// glue points and before a custom shape's geometry, and in the text box of a frame. A frame that shows no text box has no place for it. `rewritten` says that the save makes the element a
    /// custom shape, whose geometry is put after the text. An element written empty has no place to put it in: the text is given back, for the caller to open the element with.
    pub(crate) fn put_first_text(&mut self, shape: &ScanShape, rewritten: bool, text: String) -> Result<String, WriteError> {
        if matches!(shape.kind, Kind::Scene | Kind::Control | Kind::Group) {
            return Err(WriteError::Unsupported(WORDS_NO_PLACE));
        }
        if shape.kind == Kind::Frame && !rewritten {
            let text_box = self.kids_of(shape).iter().find_map(|kid| match *kid {
                Kid::Child { what: ChildKind::TextBox, open, close_start, end, .. } => Some((open, close_start, end)),
                _ => None,
            });
            let Some((open, close_start, end)) = text_box else { return Err(WriteError::Unsupported(WORDS_OBJECT_FRAME)) };
            if end == open.1 {
                let name = self.name_at(open).into_owned();
                self.splicer.replace(open.1.saturating_sub(2), open.1, format!(">{text}</{name}>"));
            } else {
                self.splicer.insert(close_start, text);
            }
        } else if is_empty_element(shape) {
            return Ok(text);
        } else {
            let geometry = self.kids_of(shape).iter().find_map(|kid| if let Kid::Geometry { open, .. } = kid { Some(open.0) } else { None });
            self.splicer.insert(geometry.unwrap_or(shape.close_start), text);
        }
        Ok(String::new())
    }
}
