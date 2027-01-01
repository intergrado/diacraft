//! What the look of the shapes that follow the theme rests on, as the file was last read or saved.

use std::collections::HashMap;
use std::sync::{Arc, Weak};

use diacraft_doc::{Document, Page, Shape, SharedVec, Style, Theme};

/// The style sheets and the themes of a drawing, what each page selects of a theme, and its shapes.
#[derive(Clone, Debug)]
pub(crate) struct ThemeSeen {
    styles: SharedVec<Arc<Style>>,
    themes: SharedVec<Arc<Theme>>,
    selections: HashMap<u32, [u32; 7]>,
    /// The shapes of the top level of the drawing, by the `ID` of the page and their own. **They are not kept alive**: a shape that this held too would
    /// be copied by its next edit, with all that it shares.
    shapes: HashMap<(u32, u32), Weak<Shape>>,
}

impl ThemeSeen {
    /// What the drawing `doc` has.
    pub(crate) fn of(doc: &Document) -> ThemeSeen {
        let selections = doc.pages.iter().map(|page| (page.id, crate::theme::selection_of(doc, page.id).unwrap_or_default().numbers())).collect();
        let shapes = doc.pages.iter().flat_map(|page| page.shapes.iter().map(move |shape| ((page.id, shape.id), Arc::downgrade(shape)))).collect();
        ThemeSeen { styles: doc.styles.clone(), themes: doc.themes.clone(), selections, shapes }
    }

    /// Whether the shapes of `page` take the look they took then.
    pub(in super::super) fn still_holds(&self, doc: &Document, page: &Page, selection: [u32; 7]) -> bool {
        self.styles.is_same_list_as(&doc.styles) && self.themes.is_same_list_as(&doc.themes) && self.selections.get(&page.id) == Some(&selection)
    }

    /// Whether `shape`, one of the top level of the page `page`, was edited since.
    pub(in super::super) fn edited(&self, page: u32, shape: &Arc<Shape>) -> bool {
        !self.shapes.is_empty() && !self.shapes.get(&(page, shape.id)).is_some_and(|was| std::ptr::eq(was.as_ptr(), Arc::as_ptr(shape)))
    }
}
