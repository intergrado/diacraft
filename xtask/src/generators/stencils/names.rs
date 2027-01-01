//! The title of each stencil of the index and the names of the shapes a person sees in it, in the order the Shapes window lists them: what a
//! website page about a stencil says in words under its picture.

use std::collections::BTreeMap;
use std::path::Path;

use super::listing::{self, Listed, ORDER_FILE};
use super::{MAX_INDEX_FILES, index_names, index_text};

/// A stencil's title and the names of its shapes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Named {
    pub title: String,
    pub names: Vec<String>,
}

/// One stencil's file: what it says of itself, the masters it defines (their names, and whether they show) and the masters it lists, where it lists
/// masters that others define.
struct File {
    stencil: Listed,
    /// Each master or bundled entry: its id (none for an entry), its name and whether it is hidden.
    masters: Vec<(Option<String>, String, bool)>,
    members: Vec<String>,
}

/// The stencils of the index in `dir` by their ids. A stencil whose named shapes are not as many as it says it shows is refused.
pub(crate) fn read(dir: &Path) -> Result<BTreeMap<String, Named>, String> {
    let names = index_names(dir)?;
    if names.len() > MAX_INDEX_FILES {
        return Err(format!("{}: more than {MAX_INDEX_FILES} files of the index", dir.display()));
    }
    let files: Vec<File> = names.iter().filter(|name| name.as_str() != ORDER_FILE).map(|name| file(dir, name)).collect::<Result<_, _>>()?;
    let mut defined: BTreeMap<&str, (&str, bool)> = BTreeMap::new();
    for (id, name, hidden) in files.iter().flat_map(|f| &f.masters) {
        if let Some(id) = id {
            defined.entry(id).or_insert((name.as_str(), *hidden));
        }
    }
    files
        .iter()
        .map(|f| {
            let shown: Vec<String> = if f.members.is_empty() {
                f.masters.iter().filter(|m| !m.2).map(|m| m.1.clone()).collect()
            } else {
                f.members.iter().filter_map(|id| defined.get(id.as_str())).filter(|m| !m.1).map(|m| m.0.to_owned()).collect()
            };
            let Listed { id, title, shown: said, .. } = &f.stencil;
            if usize::try_from(*said) != Ok(shown.len()) {
                return Err(format!("stencil `{id}`: the index names {} shapes of it, and says it shows {said}", shown.len()));
            }
            Ok((id.clone(), Named { title: title.clone(), names: shown }))
        })
        .collect()
}

/// What the file `name` of the folder `dir` says.
fn file(dir: &Path, name: &str) -> Result<File, String> {
    let text = index_text(&dir.join(name))?;
    let (mut stencil, mut masters, mut members) = (None, Vec::new(), Vec::new());
    for line in text.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        match fields.as_slice() {
            ["stencil" | "bundled", rest @ ..] => stencil = listing::header(rest.iter().copied()),
            ["master", id, shape, flags @ ..] => masters.push((Some((*id).to_owned()), (*shape).to_owned(), flags.contains(&"hidden"))),
            ["entry", _, shape, flags @ ..] => masters.push((None, (*shape).to_owned(), flags.contains(&"hidden"))),
            ["member", id, ..] => members.push((*id).to_owned()),
            _ => {}
        }
    }
    let stencil = stencil.ok_or_else(|| format!("{name}: no `stencil` line with an id, title, folder and count of masters"))?;
    Ok(File { stencil, masters, members })
}

#[cfg(test)]
#[path = "../../../../unit-tests/xtask/src/generators/stencils/names/tests.rs"]
mod tests;
