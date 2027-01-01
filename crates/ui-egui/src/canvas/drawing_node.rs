//! The drawing area as a node for assistive technology: named by its page, with the words of the selection as its value, live regions that say the
//! selection and the focused shape when they change, and one that says why a connector was refused.

use diacraft_engine::shown;
use diacraft_i18n::{Lang, tl};
use egui::{Response, Role, Ui, WidgetInfo};

use super::selection_words::{of_selection, of_shape};
use crate::app::DiacraftApp;
use crate::window::widgets::live_region;

/// The most characters of the page's name that are said.
const PAGE_CHARS: usize = 80;

/// Whether the system's accessibility interface has no place for the value of a node that is no text and no number (AT-SPI): its description holds the words there too.
const VALUE_IS_UNHEARD: bool = cfg!(all(unix, not(target_vendor = "apple")));

/// What is said of the drawing, its selection and the shape in focus, kept while what it was read of stays as it was.
#[derive(Debug, Default)]
pub(crate) struct DrawingWords {
    key: Option<Key>,
    /// "Drawing, Page-1".
    name: String,
    /// The words of the selection.
    selection: String,
    /// The words of the focused shape.
    focus: String,
    /// Which of the two focus regions holds the words: false for the first, true for the next.
    focus_region: Option<bool>,
    focus_key: Option<FocusKey>,
}

/// What the words were read of: the window's generation and the session's revision, the page on view, the shapes and the guides selected, and the language they are in.
#[derive(Debug, PartialEq)]
struct Key {
    generation: u64,
    revision: u64,
    page: u32,
    shapes: Vec<u32>,
    guides: Vec<u32>,
    language: Lang,
}

/// What the words of the focused shape were read of: the window's generation and the session's revision, the page on view, the focused shape, and the language they are in.
#[derive(Debug, PartialEq)]
struct FocusKey {
    generation: u64,
    revision: u64,
    page: u32,
    shape: u32,
    language: Lang,
}

impl DiacraftApp {
    /// Names `response`, the drawing area on `page`, for assistive technology, says the selection and the focused shape when they are another than the last frame's, and says why a
    /// connector was refused. Called when the frame's input has been acted on. Reads nothing while no assistive technology asked for the tree of nodes.
    pub(super) fn tell_of_the_drawing(&mut self, ui: &Ui, response: &Response, page: u32) {
        if !ui.ctx().has_accesskit_node(egui::accesskit_root_id()) {
            return;
        }
        self.read_drawing_words(page);
        self.read_focus_words(page);
        let words = &self.ui.drawing_words;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Canvas, true, &words.name);
            info.current_text_value = Some(words.selection.clone());
            info
        });
        if VALUE_IS_UNHEARD {
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(words.selection.as_str()));
        }
        let corner = response.rect.left_top();
        live_region(ui.ctx(), "canvas.selection", corner, &words.selection);
        let first = if words.focus_region == Some(false) { words.focus.as_str() } else { "" };
        let next = if words.focus_region == Some(true) { words.focus.as_str() } else { "" };
        live_region(ui.ctx(), "canvas.shape_focus", corner, first);
        live_region(ui.ctx(), "canvas.shape_focus.next", corner, next);
        // Why a connector may not go where it was about to, said as the status bar says it.
        live_region(ui.ctx(), "window.refusal", corner, self.refusal_words().unwrap_or(""));
    }

    /// Reads the words again when the drawing, the page, the selection or the language is another than the one they were read of.
    fn read_drawing_words(&mut self, page: u32) {
        let edit = &self.ui.edit;
        // Shapes selected on a page that is not on view are no longer selected when it is shown again.
        let shapes: &[u32] = if edit.selection_page() == Some(page) { edit.selection() } else { &[] };
        let (generation, revision, language) = (self.ui.generation, self.session.revision(), diacraft_i18n::current());
        let kept = self.ui.drawing_words.key.as_ref().is_some_and(|key| {
            (key.generation, key.revision, key.page, key.language) == (generation, revision, page, language)
                && key.shapes == shapes
                && key.guides == edit.guides()
        });
        if kept {
            return;
        }
        let Some(doc) = self.session.document() else { return };
        crate::work::count(|w| w.selection_words_read += 1);
        let on = doc.page(page).map_or("", |page| &*page.name);
        // i18n: The drawing area for a screen reader. {page}: the name of the page on view.
        let name = tl!("Drawing, {page}").replace("{page}", &shown(on, PAGE_CHARS));
        let selection = of_selection(doc, edit.scene(), page, shapes, edit.guides());
        let key = Key { generation, revision, page, shapes: shapes.to_vec(), guides: edit.guides().to_vec(), language };
        self.ui.drawing_words.key = Some(key);
        self.ui.drawing_words.name = name;
        self.ui.drawing_words.selection = selection;
    }

    /// Reads the words of the focused shape when the focused shape, the page, the revision, the window's generation or the language is another than they were read of. A step of
    /// the walk puts the words into the empty focus region, and a shape that loses the focus empties both.
    fn read_focus_words(&mut self, page: u32) {
        let stepped = self.ui.edit.focus_walk.take_step();
        let shape = self.ui.edit.focus_walk.focus().filter(|focus| focus.page == page).map(|focus| focus.id);
        let Some(shape) = shape else {
            self.ui.drawing_words.focus_key = None;
            self.ui.drawing_words.focus.clear();
            self.ui.drawing_words.focus_region = None;
            return;
        };
        let (generation, revision, language) = (self.ui.generation, self.session.revision(), diacraft_i18n::current());
        let key = FocusKey { generation, revision, page, shape, language };
        if self.ui.drawing_words.focus_key.as_ref() != Some(&key) {
            let Some(doc) = self.session.document() else { return };
            crate::work::count(|w| w.selection_words_read += 1);
            let words = of_shape(doc, self.ui.edit.scene(), page, shape);
            self.ui.drawing_words.focus = words;
            self.ui.drawing_words.focus_key = Some(key);
        }
        if stepped || self.ui.drawing_words.focus_region.is_none() {
            let next = matches!(self.ui.drawing_words.focus_region, Some(false));
            self.ui.drawing_words.focus_region = Some(next);
        }
    }
}
