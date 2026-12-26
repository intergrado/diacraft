//! The source files the tables are read from.

use std::path::Path;

use super::source_file::SourceFile;
use crate::pages::help::engine_commands::{self, FOLDER};

/// Every logic file of the engine's commands under `root`, in the order of their paths.
pub(super) fn engine(root: &Path) -> Result<Vec<SourceFile>, String> {
    let mut files = Vec::new();
    for path in engine_commands::files(root)? {
        let rel = path.strip_prefix(root).unwrap_or(&path).to_string_lossy().replace('\\', "/");
        let module = module_of(&rel).ok_or_else(|| format!("commands: {rel} is not under {FOLDER}"))?;
        let text = engine_commands::read(&path)?.replace("\r\n", "\n");
        files.push(SourceFile { rel, module, text });
    }
    Ok(files)
}

/// The module of the engine's commands a file is part of: the first folder or file name under [`FOLDER`].
fn module_of(rel: &str) -> Option<String> {
    let inside = rel.strip_prefix(FOLDER)?.strip_prefix('/')?;
    let first = inside.split('/').next()?;
    Some(first.strip_suffix(".rs").unwrap_or(first).to_owned())
}
