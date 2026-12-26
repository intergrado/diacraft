//! The drawing area as a node for assistive technology: named by its page, with the words of the selection as its value, a live region that says those words when they change, and one that says why a
//! connector was refused.

use diacraft_engine::shown;
use diacraft_i18n::{Lang, tl};
use egui::{Response, Role, Ui, WidgetInfo};

use super::selection_words::of_selection;
use crate::app::DiacraftApp;
use crate::window::widgets::live_region;

/// The most characters of the page's name that are said.
const PAGE_CHARS: usize = 80;

/// Whether the system's accessibility interface has no place for the value of a node that is no text and no number (AT-SPI): its description holds the words there too.
const VALUE_IS_UNHEARD: bool = cfg!(all(unix, not(target_vendor = "apple")));

/// What is said of the drawing and of its selection, kept while what it was read of stays as it was.
#[derive(Debug, Default)]
pub(crate) struct DrawingWords {
    key: Option<Key>,
    /// "Drawing, Page-1".
    name: String,
    /// The words of the selection.
    selection: String,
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

impl DiacraftApp {
    /// Names `response`, the drawing area on `page`, for assistive technology, and says the selection when it is another than the last frame's. Called when the frame's input has been
    /// acted on. Reads nothing while no assistive technology asked for the tree of nodes.
    pub(super) fn tell_of_the_drawing(&mut self, ui: &Ui, response: &Response, page: u32) {
        if !ui.ctx().has_accesskit_node(egui::accesskit_root_id()) {
            return;
        }
        self.read_drawing_words(page);
        let words = &self.ui.drawing_words;
        response.widget_info(|| {
            let mut info = WidgetInfo::labeled(Role::Canvas, true, &words.name);
            info.current_text_value = Some(words.selection.clone());
            info
        });
        if VALUE_IS_UNHEARD {
            ui.ctx().accesskit_node_builder(response.id, |node| node.set_description(words.selection.as_str()));
        }
        live_region(ui.ctx(), "canvas.selection", response.rect.left_top(), &words.selection);
        // Why a connector may not go where it was about to, said as the status bar says it.
        live_region(ui.ctx(), "window.refusal", response.rect.left_top(), self.refusal_words().unwrap_or(""));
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
        self.ui.drawing_words = DrawingWords { key: Some(key), name, selection };
    }
}
