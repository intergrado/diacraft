//! A picture opened once it is exported (File, Options, Save, Open a picture after exporting it): the setting, whether the export was the person's, and the file handed to the
//! opener the app gave (`with_picture_opener`), on a thread of its own: a path DiaCraft made and wrote, **never an address of a drawing**. Only a person's export opens a
//! picture: a program's export, and a program's press on a control of one, opens nothing. The browser has no opener, and so no box.

use std::path::Path;

use diacraft_engine::shown;
use diacraft_i18n::{filled, n_, text};
use egui::Context;

use crate::app::DiacraftApp;
use crate::files::link_open::OpenError;
use crate::files::opener_run::OpenerRun;
use crate::files::picture_options::picture_type;
use crate::files::web_export::FileOpener;

/// What the window says when the picture is written and no program shows it.
// i18n: A notice after an export. The picture is written and stays; no program could show it. `{name}` is the file's name.
const NOT_SHOWN: &str = n_!("Exported {name}, but no program could be started to show it.");

/// What the window keeps of opening exported files.
#[derive(Default)]
pub(crate) struct OpenExported {
    opener: Option<FileOpener>,
    /// The box of a window with no settings, for its run: `None` is ticked.
    ticked: Option<bool>,
    /// A program started the export under way, or pressed on a control of it.
    by_program: bool,
    opening: Option<OpenerRun>,
}

impl DiacraftApp {
    /// Gives the window the way to show a picture it wrote with the system's program for its type. Without one (the browser version) Options has no box for it.
    #[must_use]
    pub fn with_picture_opener(mut self, opener: FileOpener) -> DiacraftApp {
        self.exporting.opened.opener = Some(opener);
        self
    }

    /// Whether the window can open a picture it wrote: the app gave an opener, and the files are on a disk (those of a host are not).
    pub(crate) fn can_open_exported_pictures(&self) -> bool {
        self.exporting.opened.opener.is_some() && !self.has_file_host()
    }

    /// Whether Open a picture after exporting it is ticked: it is at first. A window with no settings keeps the choice for its run.
    pub(crate) fn opens_exported_pictures(&self) -> bool {
        match self.prefs() {
            Some(profile) => profile.get().interface.open_exported_picture,
            None => self.exporting.opened.ticked.unwrap_or(true),
        }
    }

    /// Ticks or clears the box.
    #[cfg(not(target_arch = "wasm32"))]
    pub(crate) fn set_open_exported_picture(&mut self, on: bool) {
        match self.prefs_mut() {
            Some(profile) => {
                profile.update(|prefs| prefs.interface.open_exported_picture = on);
            }
            None => self.exporting.opened.ticked = Some(on),
        }
    }

    /// An export is asked for: notes whether a program asks.
    pub(crate) fn note_export_asked(&mut self) {
        self.exporting.opened.by_program = self.automated();
    }

    /// The export goes on by a press (OK of its card, an answer to its question): a program's press marks it as a program's.
    pub(crate) fn note_export_pressed(&mut self) {
        self.exporting.opened.by_program |= self.automated();
    }

    /// An export of `path` ended well: a picture of shapes that a person asked for is opened while the box is ticked. A PDF, a web page, a diagram, a diagram inside a picture
    /// and a presentation are not pictures of shapes.
    pub(crate) fn show_exported_picture(&mut self, ctx: &Context, path: &Path) {
        let picture = path.to_str().is_some_and(|name| picture_type(name).is_some());
        if picture
            && !self.exporting.opened.by_program
            && self.opens_exported_pictures()
            && !self.has_file_host()
            && let Some(opener) = self.exporting.opened.opener.clone()
        {
            self.open_written_file(ctx, opener, path);
        }
    }

    /// Shows a file the window wrote with `opener`, the app's way to a system program, on a thread of its own: the answer is taken by
    /// [`DiacraftApp::advance_file_opening`].
    pub(crate) fn open_written_file(&mut self, ctx: &Context, opener: FileOpener, path: &Path) {
        let name = path.file_name().map(|n| shown(&n.to_string_lossy(), 64)).unwrap_or_default();
        match OpenerRun::start(ctx, "diacraft-open-exported", opener, path, name) {
            Ok(run) => self.exporting.opened.opening = Some(run),
            Err((name, why)) => self.say_file_not_shown(&name, &why),
        }
    }

    /// Takes the answer of the thread that started the program, when it has come. Runs before every frame.
    pub(crate) fn advance_file_opening(&mut self, ctx: &Context) {
        let Some((name, result)) = OpenerRun::answered(&mut self.exporting.opened.opening, ctx) else { return };
        if let Err(OpenError::Refused(why) | OpenError::NotStarted(why)) = result {
            self.say_file_not_shown(&name, &why);
        }
        ctx.request_repaint();
    }

    /// The file is written and stays; no program showed it. The reason goes to the log, as for an address.
    fn say_file_not_shown(&mut self, name: &str, why: &str) {
        log::warn!("an exported file could not be shown: {why}");
        self.set_notice(&filled(text(NOT_SHOWN), &[("name", name)]));
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../../unit-tests/crates/ui-egui/src/files/open_exported/seams.rs"]
mod seams;
