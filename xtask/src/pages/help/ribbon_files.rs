//! The ribbon's declaration files, which the help scans read as text.

use std::path::Path;

/// The ribbon's head file, which holds the types and the tabs' functions.
const TABLES: &str = "crates/ui-egui/src/ribbon/spec.rs";
/// The folder beside it, which holds the tables of the tabs and menus.
const FOLDER: &str = "crates/ui-egui/src/ribbon/spec";

/// The paths, from `root`, of the ribbon's declarations: the head file, then every `.rs` file of the folder, sorted by name. A folder that cannot be read,
/// or that holds no `.rs` file, is an error: an empty list would make every check of the controls pass.
pub fn ribbon_files(root: &Path) -> Result<Vec<String>, String> {
    let unreadable = |e: std::io::Error| format!("help: cannot read the folder {FOLDER}: {e}");
    let mut names = Vec::new();
    for entry in std::fs::read_dir(root.join(FOLDER)).map_err(unreadable)? {
        let name = entry.map_err(unreadable)?.file_name().to_string_lossy().into_owned();
        if Path::new(&name).extension().is_some_and(|extension| extension == "rs") {
            names.push(name);
        }
    }
    if names.is_empty() {
        return Err(format!(
            "help: the folder {FOLDER} has no `.rs` file: the ribbon's tables moved, so update xtask/src/pages/help/ribbon_files.rs"
        ));
    }
    names.sort_unstable();
    Ok(std::iter::once(TABLES.to_owned()).chain(names.into_iter().map(|name| format!("{FOLDER}/{name}"))).collect())
}
