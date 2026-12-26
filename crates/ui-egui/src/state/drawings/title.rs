//! The name the window gives each drawing and each window of one: its name, the folder that tells it apart and the star of its unsaved changes.

use std::path::{Path, PathBuf};

use diacraft_engine::doc::Document;
use diacraft_engine::file::OpenFile;
use diacraft_engine::{Session, shown};

use super::id::DrawingId;
use super::names::{Named, told_apart};
use super::tab::Tab;
use crate::app::DiacraftApp;
use crate::window::title_bar::APP_NAME;

/// The name the engine gives a drawing that has none yet; the window calls such a drawing `Drawing1`, `Drawing2`...
const UNNAMED: &str = "Untitled";

/// The most characters of a master window's name that a title shows.
const MASTER_MOST: usize = 128;

/// The most characters of a path that a tip shows.
const PATH_MOST: usize = 512;

/// The most characters of a file's or a title's name that the window shows.
const NAME_MOST: usize = 64;

/// The most characters of the name of a file that a suggested name is made of: all of any name a file system holds.
const FILE_MOST: usize = 512;

/// The most bytes of a title that a suggested name is made of, which a name of a file holds with its type.
const TITLE_BYTES: usize = 200;

/// A window as the row of tabs, Switch Windows and the window's title name it.
pub(crate) struct WindowName {
    pub(crate) tab: Tab,
    /// The drawing's name.
    pub(crate) name: String,
    /// What follows the name: the folder that tells the drawing apart from another of its name, and the number of the window while the drawing has several.
    pub(crate) suffix: String,
    /// Whether the drawing has changes that are not saved.
    pub(crate) unsaved: bool,
    /// The full path of the drawing's file.
    pub(crate) path: Option<String>,
}

/// A drawing as its windows are named after it.
struct Titled {
    drawing: DrawingId,
    name: String,
    file: Option<PathBuf>,
    unsaved: bool,
}

impl DiacraftApp {
    /// Every window of every drawing with its name, in the order of the row of tabs.
    pub(crate) fn window_names(&self) -> Vec<WindowName> {
        let tabs = self.all_tabs();
        self.labelled()
            .iter()
            .flat_map(|(drawing, folder)| {
                let views = &self.drawings.parked(drawing.drawing).map_or(&self.ui, |parked| &*parked.ui).drawing_views;
                tabs.iter().filter(move |tab| tab.drawing == drawing.drawing).filter_map(move |tab| {
                    let number = views.number(tab.view)?;
                    Some(WindowName {
                        tab: *tab,
                        name: drawing.name.clone(),
                        suffix: format!("{folder}{}", views.suffix(number)),
                        unsaved: drawing.unsaved,
                        path: drawing.file.as_ref().map(|file| shown(&file.to_string_lossy(), PATH_MOST)),
                    })
                })
            })
            .collect()
    }

    /// Each open drawing in the order of the row of tabs, with its name and what follows the name to tell it from another drawing of that name: the folder, or nothing.
    pub(crate) fn drawing_labels(&self) -> Vec<(DrawingId, String, String)> {
        self.labelled().into_iter().map(|(drawing, folder)| (drawing.drawing, drawing.name, folder)).collect()
    }

    /// The drawings of the row as their tabs name them, each with the folder that tells it apart.
    fn labelled(&self) -> Vec<(Titled, String)> {
        let drawings: Vec<Titled> = self.drawings.order().ids().iter().map(|id| self.titled(*id)).collect();
        let named: Vec<Named<'_>> =
            drawings.iter().map(|drawing| Named { name: &drawing.name, folder: drawing.file.as_deref().and_then(Path::parent) }).collect();
        let labels = told_apart(&named);
        drawings
            .into_iter()
            .zip(labels)
            .map(|(drawing, label)| {
                let folder = label.strip_prefix(&drawing.name).unwrap_or_default().to_owned();
                (drawing, folder)
            })
            .collect()
    }

    /// The file of the open drawing `id`, if it has one.
    pub(crate) fn path_of_drawing(&self, id: DrawingId) -> Option<PathBuf> {
        let session = self.drawings.parked(id).map_or(&self.session, |parked| &parked.session);
        session.drawing_path().map(Path::to_path_buf)
    }

    /// The drawing `id`: the one in the window's fields is read there, as the title of the window names it, and a parked one in its place.
    fn titled(&self, id: DrawingId) -> Titled {
        match self.drawings.parked(id) {
            Some(parked) => {
                let file = parked.session.drawing_path().map(Path::to_path_buf);
                Titled { drawing: id, name: parked.name(), file, unsaved: parked.is_unsaved() }
            }
            None => {
                let unsaved = self.is_dirty() || self.has_unsent_text();
                Titled { drawing: id, name: self.name_in_front(), file: self.session.drawing_path().map(Path::to_path_buf), unsaved }
            }
        }
    }

    /// [`DiacraftApp::display_name`] whole: what the suggested name of a file of the drawing starts from, so that a long name is not cut to what the window has room to show.
    pub(crate) fn file_title(&self) -> String {
        let (source, doc) = (self.session.source(), self.session.document());
        let file = |name: &str| shown(name, FILE_MOST);
        let title = |title: &str| {
            let mut name = shown(title, TITLE_BYTES);
            name.truncate(name.floor_char_boundary(TITLE_BYTES));
            name
        };
        named(source, doc, self.recent_menu.copy_name(), self.drawings.number(), &file, &title)
    }

    /// The name of what is in front of the drawing in the window's fields: a master window's own, which holds its master's name and its owner's and has no number, else the drawing's.
    fn name_in_front(&self) -> String {
        let master = self.session.master_windows().find(|window| window.in_front);
        master.map_or_else(|| self.display_name(), |window| shown(window.title, MASTER_MOST))
    }
}

/// The name of the document `doc` read from `source`, as the window shows it: of its file, else `copy_name` for a copy of a file, else its title, else `Drawing` and `number`.
pub(crate) fn title_of(source: Option<&OpenFile>, doc: Option<&Document>, copy_name: Option<&str>, number: u32) -> String {
    let cut = |name: &str| shown(name, NAME_MOST);
    named(source, doc, copy_name, number, &cut, &cut)
}

/// [`title_of`], with the name of a file written by `file` and a title by `title`.
fn named(
    source: Option<&OpenFile>,
    doc: Option<&Document>,
    copy_name: Option<&str>,
    number: u32,
    file: &dyn Fn(&str) -> String,
    title: &dyn Fn(&str) -> String,
) -> String {
    let Some(doc) = doc else { return APP_NAME.to_owned() };
    match (file_name(source, file), copy_name) {
        (Some(name), _) => name,
        // A copy of a file (Open a copy) is named after it until it has a file of its own.
        (None, Some(name)) => name.to_owned(),
        (None, None) if is_unnamed(doc) => format!("Drawing{}", number.max(1)),
        (None, None) => title(&doc.title),
    }
}

/// Whether the drawing of `session` has no name of its own, neither a file's nor a title: the window names it by a number of its count, or after the file
/// it is a copy of.
pub(crate) fn has_no_name(session: &Session) -> bool {
    file_name(session.drawing_source(), &str::to_owned).is_none() && session.drawing_document().is_some_and(is_unnamed)
}

fn file_name(source: Option<&OpenFile>, written: &dyn Fn(&str) -> String) -> Option<String> {
    source.and_then(|f| f.path().file_name()).map(|n| written(&n.to_string_lossy()))
}

fn is_unnamed(doc: &Document) -> bool {
    doc.title.is_empty() || &*doc.title == UNNAMED
}
