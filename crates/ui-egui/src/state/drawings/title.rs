//! The name the window gives each drawing and each window of one: its name, the folder that tells it apart and the star of its unsaved changes.

use std::path::{Path, PathBuf};

use diacraft_engine::doc::Document;
use diacraft_engine::file::OpenFile;
use diacraft_engine::{Session, shown};

use super::copy_name::CopyName;
use super::id::DrawingId;
use super::names::{Named, told_apart};
use super::tab::Tab;
use crate::app::DiacraftApp;
use crate::window::drawing_views::{master_title, suffix_of_group};
use crate::window::title_bar::APP_NAME;

/// The name the engine gives a drawing that has none yet; the window calls such a drawing `Drawing1`, `Drawing2`...
const UNNAMED: &str = "Untitled";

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
    /// The drawing's name, or that of the master the window shows, which nothing follows.
    pub(crate) name: String,
    /// What follows the name: the folder that tells the drawing apart from another of its name, and the number of the window while the drawing has several, or the group that it shows.
    pub(crate) suffix: String,
    /// Whether the document that the window shows has changes that are not saved.
    pub(crate) unsaved: bool,
    /// The full path of the drawing's file; none for the window of a master.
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
                let parked = self.drawings.parked(drawing.drawing);
                let views = &parked.map_or(&self.ui, |parked| &*parked.ui).drawing_views;
                let session = parked.map_or(&self.session, |parked| &parked.session);
                let doc = session.drawing_document();
                tabs.iter().filter(move |tab| tab.drawing == drawing.drawing).filter_map(move |tab| {
                    let document = views.document_of(tab.view);
                    if document.is_master() {
                        let title = master_title(session, document)?;
                        let is_typed_in = parked.is_none() && tab.view == views.active() && self.has_unsent_text();
                        return Some(WindowName {
                            tab: *tab,
                            name: title.name,
                            suffix: String::new(),
                            unsaved: title.unsaved || is_typed_in,
                            path: None,
                        });
                    }
                    // A window of a group is named after the group, and a window of the page by its number.
                    let own = match views.group_of(tab.view) {
                        Some(group) => suffix_of_group(&group.title(doc)),
                        None => views.suffix(views.number(tab.view)?),
                    };
                    Some(WindowName {
                        tab: *tab,
                        name: drawing.name.clone(),
                        suffix: format!("{folder}{own}"),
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

    /// The drawing `id`: the one in the window's fields is read there, and a parked one in its place. Its name and its changes are its own, whichever of its documents is on view.
    fn titled(&self, id: DrawingId) -> Titled {
        match self.drawings.parked(id) {
            Some(parked) => {
                let file = parked.session.drawing_path().map(Path::to_path_buf);
                Titled { drawing: id, name: parked.name(), file, unsaved: parked.is_unsaved() }
            }
            None => {
                let is_typed_in = !self.ui.drawing_views.shows_a_master() && self.has_unsent_text();
                let unsaved = self.session.drawing_is_dirty() || self.save_is_not_handed_over() || is_typed_in;
                Titled { drawing: id, name: self.drawing_name(), file: self.session.drawing_path().map(Path::to_path_buf), unsaved }
            }
        }
    }

    /// The name of the window of a master that is in front, without its star. `None` with a window of the drawing there.
    pub(crate) fn master_in_front(&self) -> Option<String> {
        let views = &self.ui.drawing_views;
        let document = views.document_of(views.active());
        if document.is_master() { master_title(&self.session, document).map(|title| title.name) } else { None }
    }

    /// [`DiacraftApp::drawing_name`] whole: what the suggested name of a file of the drawing starts from, so that a long name is not cut to what the window has room to show.
    pub(crate) fn file_title(&self) -> String {
        let (source, doc) = (self.session.drawing_source(), self.session.drawing_document());
        let file = |name: &str| shown(name, FILE_MOST);
        let title = |title: &str| {
            let mut name = shown(title, TITLE_BYTES);
            name.truncate(name.floor_char_boundary(TITLE_BYTES));
            name
        };
        named(source, doc, self.recent_menu.copy_name(), self.drawings.number(), &file, &title)
    }

    /// [`DiacraftApp::drawing_name`] as a recovery copy keeps it ([`kept_title_of`]).
    pub(crate) fn kept_drawing_name(&self) -> String {
        let (source, doc) = (self.session.drawing_source(), self.session.drawing_document());
        kept_title_of(source, doc, self.recent_menu.copy_name(), self.drawings.number())
    }
}

/// The name of the document `doc` read from `source`, as the window shows it: of its file, else after `copy_name` for a copy of a file or a recovered drawing, else its title, else `Drawing`
/// and `number`.
pub(crate) fn title_of(source: Option<&OpenFile>, doc: Option<&Document>, copy_name: Option<&CopyName>, number: u32) -> String {
    let cut = |name: &str| shown(name, NAME_MOST);
    named(source, doc, copy_name, number, &cut, &cut)
}

/// [`title_of`] as a recovery copy keeps it: a recovered drawing that has no file yet is kept by its name without the word that it was recovered, which the window adds when it shows it.
pub(crate) fn kept_title_of(source: Option<&OpenFile>, doc: Option<&Document>, copy_name: Option<&CopyName>, number: u32) -> String {
    match copy_name {
        Some(CopyName::Recovered(name)) if file_name(source, &str::to_owned).is_none() => name.clone(),
        _ => title_of(source, doc, copy_name, number),
    }
}

/// [`title_of`], with the name of a file written by `file` and a title by `title`.
fn named(
    source: Option<&OpenFile>,
    doc: Option<&Document>,
    copy_name: Option<&CopyName>,
    number: u32,
    file: &dyn Fn(&str) -> String,
    title: &dyn Fn(&str) -> String,
) -> String {
    let Some(doc) = doc else { return APP_NAME.to_owned() };
    match (file_name(source, file), copy_name) {
        (Some(name), _) => name,
        // A copy of a file (Open a copy) and a recovered drawing are named after what they came from until they have a file of their own.
        (None, Some(copy)) => copy.words(),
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
