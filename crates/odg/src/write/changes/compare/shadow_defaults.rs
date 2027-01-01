//! What gives the shapes of a drawing the shadow they hold none of, compared between the file and the model: the shadow cells of each page, the style sheets and the
//! shapes of the masters. A save looks at them once, and asks a shape what it shows only where one of them changed ([`super::page_shadows`]).

use std::cell::OnceCell;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Document, MAX_SHAPE_DEPTH, Page, ShapeList, SharedVec, Sheet, Value};

use super::words_look::WordsLook;
use crate::ext::docfile::NativeStyle;
use crate::ext::fingerprint::SHADOW_CELLS;
use crate::write::styling::shadow::{same_in, same_value};

/// The cells of a page that a shadow of the page's default type is drawn with.
const PAGE_DEFAULTS: [&str; 3] = ["ShdwType", "ShdwOffsetX", "ShdwOffsetY"];

/// The cell of a style sheet that says whether it gives the cells of a fill and a shadow at all.
const GIVES_FILL: &str = "EnableFillProps";

/// What gives the shapes of a drawing a shadow, in the model and in the file.
pub(super) struct ShadowDefaults<'d> {
    doc: &'d Document,
    base: &'d Document,
    /// What gives the words of a group their look, asked of the same two drawings.
    pub(super) words: WordsLook<'d>,
    /// Whether a style sheet or a master gives another shadow than in the file: looked at the first time a page asks.
    shared: OnceCell<bool>,
    /// The sheet that the markup alone gives each style sheet of the file, by its `ID`: made the first time an edit of a shadow asks.
    markup: OnceCell<HashMap<u32, Arc<Sheet>>>,
}

impl<'d> ShadowDefaults<'d> {
    pub(super) fn new(doc: &'d Document, base: &'d Document) -> ShadowDefaults<'d> {
        ShadowDefaults { doc, base, words: WordsLook::new(doc, base), shared: OnceCell::new(), markup: OnceCell::new() }
    }

    /// Whether a shape of the page `now` may show another shadow than it did on `was`, its page in the file, though no cell of its own changed. The style sheets and the masters are looked at once
    /// for the whole drawing, each sheet a step.
    pub(super) fn changed_for(&self, now: &Page, was: &Page, steps: &mut u64) -> bool {
        *steps = steps.saturating_add(1);
        PAGE_DEFAULTS.iter().any(|name| !same_in(name, &was.sheet, &now.sheet))
            || *self.shared.get_or_init(|| self.styles_differ(steps) || self.masters_differ(steps))
    }

    /// The drawing of the file with the page `page` alone: the page as the comparison has it, which is the page a save made where one did, under the masters and the style sheets of the file.
    pub(super) fn file_with(&self, page: &Page) -> Document {
        Document { pages: SharedVec::from_vec(vec![Arc::new(page.clone())]), ..self.base.clone() }
    }

    /// Whether the markup of the style sheet `style` gives the cell `name` the value `value`, so that another program reads it for itself. `file` is what the markup gives the style sheets of the
    /// file, in their order. **It is empty for a drawing with no document file** (a flat one), whose markup says all that its style sheets hold.
    pub(super) fn said(&self, file: &[NativeStyle], (style, name): (u32, &str), value: &Value) -> bool {
        let markup = self.markup.get_or_init(|| {
            let mut sheets = HashMap::new();
            for (style, native) in self.base.styles.iter().zip(file) {
                sheets.entry(style.id).or_insert_with(|| Arc::clone(&native.sheet));
            }
            sheets
        });
        match markup.get(&style) {
            Some(sheet) => sheet.cells.get(name).and_then(|cell| cell.value.as_ref()).is_some_and(|said| same_value(said, value)),
            None => file.is_empty(),
        }
    }

    /// Whether a style sheet of the file is gone, or gives another shadow. (One the file lacks is named by no shape as the file has it.)
    fn styles_differ(&self, steps: &mut u64) -> bool {
        *steps = steps.saturating_add(self.base.styles.len() as u64);
        let mut now = HashMap::new();
        for style in self.doc.styles.iter() {
            now.entry(style.id).or_insert(style);
        }
        self.base.styles.iter().any(|was| {
            now.get(&was.id)
                .is_none_or(|now| !Arc::ptr_eq(was, now) && (gives_another(&was.sheet, &now.sheet) || !same_in(GIVES_FILL, &was.sheet, &now.sheet)))
        })
    }

    /// Whether a master of the file is gone, or a shape of it gives another shadow. (One the file lacks is named by no shape as the file has it.)
    fn masters_differ(&self, steps: &mut u64) -> bool {
        let mut now = HashMap::new();
        for master in self.doc.masters.iter() {
            now.entry(master.id).or_insert(master);
        }
        self.base.masters.iter().any(|was| {
            *steps = steps.saturating_add(1);
            now.get(&was.id).is_none_or(|now| !Arc::ptr_eq(was, now) && shapes_differ(&was.shapes, &now.shapes, steps))
        })
    }
}

/// Whether two sheets give the shapes that follow them another shadow, or name another style sheet for it.
fn gives_another(was: &Sheet, now: &Sheet) -> bool {
    was.links.fill != now.links.fill || SHADOW_CELLS.iter().any(|name| !same_in(name, was, now))
}

/// Whether the shapes of a master are other shapes than they were in the file, or one gives another shadow: each shape a step, no deeper than the model allows.
fn shapes_differ(was: &ShapeList, now: &ShapeList, steps: &mut u64) -> bool {
    let mut lists: Vec<(&ShapeList, &ShapeList, usize)> = vec![(was, now, 1)];
    while let Some((was, now, depth)) = lists.pop() {
        if was.len() != now.len() || depth > MAX_SHAPE_DEPTH {
            return true;
        }
        for (was, now) in was.iter().zip(now.iter()) {
            *steps = steps.saturating_add(1);
            if Arc::ptr_eq(was, now) {
                continue;
            }
            if was.id != now.id || was.del != now.del || gives_another(&was.sheet, &now.sheet) {
                return true;
            }
            lists.push((&was.children, &now.children, depth.saturating_add(1)));
        }
    }
    false
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/changes/compare/shadow_defaults/tests.rs"]
mod tests;
