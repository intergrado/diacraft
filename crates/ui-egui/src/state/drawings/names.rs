//! The names the tabs show, so that drawings of one name are told apart by their folders.

use std::path::{Component, Path};

use diacraft_engine::shown;

/// The most characters of one folder name that a tab shows.
const FOLDER_MOST: usize = 24;

/// The most characters of a label that holds several folder names.
const LABEL_MOST: usize = 2 * FOLDER_MOST + 1;

/// A drawing as the row names it.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Named<'a> {
    pub(crate) name: &'a str,
    /// The folder of the drawing's file; `None` for a drawing that has no file.
    pub(crate) folder: Option<&'a Path>,
}

/// What each drawing of the row is called, in the order given: its name, and with another drawing of that name in another folder, the
/// name of the folder that tells them apart (`plan.vsdx (north)`). Names and folders are compared as text, ASCII case ignored. A
/// drawing that has no file, one whose name no other has and two of one name in one folder keep their names.
pub(crate) fn told_apart(drawings: &[Named<'_>]) -> Vec<String> {
    let folders: Vec<Vec<String>> = drawings.iter().map(|drawing| folder_names(drawing.folder)).collect();
    let ends: Vec<Option<&[String]>> = (0..drawings.len()).map(|at| distinct_end(drawings, &folders, at)).collect();
    drawings
        .iter()
        .enumerate()
        .map(|(at, drawing)| match label(drawings, &ends, at) {
            Some(label) => format!("{} ({label})", drawing.name),
            None => drawing.name.to_owned(),
        })
        .collect()
}

/// The names of the folders on the way to a drawing's file, the outermost first, each made safe to show and cut.
fn folder_names(folder: Option<&Path>) -> Vec<String> {
    let Some(folder) = folder else { return Vec::new() };
    folder
        .components()
        .filter(|part| !matches!(part, Component::RootDir | Component::CurDir))
        .map(|part| shown(&part.as_os_str().to_string_lossy(), FOLDER_MOST))
        .collect()
}

/// The shortest run of the innermost folders of the drawing `at` that no other drawing of its name ends with. `None` when no other has
/// its name, or when its folders tell it apart from none of them.
fn distinct_end<'f>(drawings: &[Named<'_>], folders: &'f [Vec<String>], at: usize) -> Option<&'f [String]> {
    let (drawing, own) = (drawings.get(at)?, folders.get(at)?);
    let most_alike = drawings
        .iter()
        .zip(folders)
        .enumerate()
        .filter(|(i, (other, _))| *i != at && other.name.eq_ignore_ascii_case(drawing.name))
        .map(|(_, (_, theirs))| own.iter().rev().zip(theirs.iter().rev()).take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count())
        .max()?;
    own.get(own.len().checked_sub(most_alike.saturating_add(1))?..)
}

/// What stands in the brackets after the name of the drawing `at`: the outermost folder of its distinct end, or the whole end where
/// another drawing of its name shows that folder name too.
fn label(drawings: &[Named<'_>], ends: &[Option<&[String]>], at: usize) -> Option<String> {
    let name = drawings.get(at)?.name;
    let end = (*ends.get(at)?)?;
    let folder = end.first()?;
    let shared = drawings.iter().zip(ends).enumerate().any(|(i, (other, theirs))| {
        i != at
            && other.name.eq_ignore_ascii_case(name)
            && theirs.and_then(|theirs| theirs.first()).is_some_and(|theirs| theirs.eq_ignore_ascii_case(folder))
    });
    Some(if shared { shown(&end.join("/"), LABEL_MOST) } else { folder.clone() })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/state/drawings/names/tests.rs"]
mod tests;
