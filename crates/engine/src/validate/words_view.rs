//! The drawing as a rule's expressions read it: a group that sends typing to a member shows its words there, and `SHAPETEXT(TheText)` of the group reads them. The drawing
//! itself is not changed.

use std::borrow::Cow;
use std::sync::Arc;

use diacraft_doc::{Document, Owner, ShapeRef, ShapeType, Text};

use crate::draw::{Reader, shape_mut, words_holder};

/// `doc` with each group of a page that holds its words on a member holding them too.
pub(super) fn of(doc: &Document) -> Cow<'_, Document> {
    let mut moved: Vec<(u32, u32, Arc<Text>)> = Vec::new();
    {
        let reader = Reader::new(doc);
        for page in doc.pages.iter() {
            for (place, shape) in page.shapes.iter().enumerate() {
                let Ok(place) = u32::try_from(place) else { break };
                if shape.del || shape.kind != ShapeType::Group {
                    continue;
                }
                let at = ShapeRef::top(Owner::Page(page.id), place);
                let holder = words_holder(&reader, &at);
                if holder != at
                    && let Some(text) = doc.shape(&holder).and_then(|member| member.text.clone())
                {
                    moved.push((page.id, place, text));
                }
            }
        }
    }
    if moved.is_empty() {
        return Cow::Borrowed(doc);
    }
    let mut view = doc.clone();
    for (page, place, text) in moved {
        if let Some(shape) = shape_mut(&mut view, page, &[place]) {
            shape.text = Some(text);
        }
    }
    Cow::Owned(view)
}
