//! The commands of the source as another task of `cargo xtask` takes them: the id, the name, the menu path and the file of each.

use std::path::Path;

use super::defs::Defs;
use super::{engine_rows, sources, window_rows};

/// A command of the engine or of the window.
pub(crate) struct Named {
    pub(crate) id: String,
    pub(crate) label: String,
    /// Its menu path, outermost first; empty for a command that is in no menu.
    pub(crate) menu: Vec<String>,
    /// The file that declares it, from the root of the repository.
    pub(crate) file: String,
}

/// Every command of the source under `root`, read as `cargo xtask commands` reads it: the engine's, then the window's.
pub(crate) fn named(root: &Path) -> Result<Vec<Named>, String> {
    let files = sources::engine(root)?;
    let defs = Defs::collect(&files);
    let engine = engine_rows::rows(&files, &defs)?;
    let window = window_rows::rows(root, &defs)?;
    Ok(engine.into_iter().chain(window).map(|row| Named { id: row.id, label: row.label, menu: row.menu, file: row.file }).collect())
}
