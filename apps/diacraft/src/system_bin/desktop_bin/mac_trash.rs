//! The Mac's check of a file before Delete file moves it: whether the system finds a Trash for the disk the file is on.

use std::path::{Path, PathBuf};

use diacraft_engine::shown;

use super::{SHOWN_ERROR, Verdict};

/// Whether the Trash may be asked to take the file at `path`: `None` when it may, else why not. It decides, and moves and deletes nothing. The words of a verdict follow
/// "It cannot be moved because " (no full stop at the end).
///
/// `whole` makes the path whole ([`folder_made_whole`]); `None` when its folder cannot be reached, which is a refusal and no offer to delete. `find_trash` asks the
/// system for the Trash of the file at that path. An error of its holds the system's words, which go to the log, cut short, and never to the person. The system names
/// no Trash for a disk that has no Trash folder yet, though Finder makes one there when it takes a file; `on_this_machine` says whether the disk is one of this
/// machine's, so that only a disk or share elsewhere that names no Trash has none to take the file.
pub(super) fn trash_check(
    path: &Path,
    whole: impl FnOnce(&Path) -> Option<PathBuf>,
    find_trash: impl FnOnce(&Path) -> Result<(), String>,
    on_this_machine: impl FnOnce(&Path) -> bool,
) -> Option<Verdict> {
    let Some(whole) = whole(path) else { return Some(Verdict::Refused("its folder could not be reached".to_owned())) };
    let error = find_trash(&whole).err()?;
    if on_this_machine(&whole) {
        return None;
    }
    log::warn!("no Trash was found for a file: {}", shown(&error, SHOWN_ERROR));
    Some(Verdict::NoBin("no Trash was found for the disk it is on".to_owned()))
}

/// `path` with its folder made whole and its own name kept, so that a link is judged by the folder it is in and not by where it leads. `None` when the folder cannot be
/// made whole, or the path has no folder or no name.
pub(super) fn folder_made_whole(path: &Path) -> Option<PathBuf> {
    Some(std::fs::canonicalize(path.parent()?).ok()?.join(path.file_name()?))
}

/// The Mac's question: the Trash the system has for the file at `path`. `create` is false: only what the system answers is wanted, and nothing is made.
#[cfg(target_os = "macos")]
pub(super) fn system_trash(path: &Path) -> Result<(), String> {
    use objc2_foundation::{NSFileManager, NSSearchPathDirectory, NSSearchPathDomainMask, NSURL};

    let url = NSURL::from_file_path(path).ok_or_else(|| "no file URL could be made of its path".to_owned())?;
    NSFileManager::defaultManager()
        .URLForDirectory_inDomain_appropriateForURL_create_error(
            NSSearchPathDirectory::TrashDirectory,
            NSSearchPathDomainMask::UserDomainMask,
            Some(&url),
            false,
        )
        .map(|_| ())
        .map_err(|e| e.to_string())
}

/// Whether the disk that holds the file at `path` is one of this machine's, and not a share's (`NSURLVolumeIsLocalKey`). What cannot be read is not shown to be one.
#[cfg(target_os = "macos")]
pub(super) fn on_this_machine(path: &Path) -> bool {
    use objc2_foundation::{NSArray, NSNumber, NSString, NSURL};

    let Some(url) = NSURL::from_file_path(path) else { return false };
    // The text of the system's constant is its name; the constant itself is a `static` of the system's library, which only `unsafe` code reads.
    let key = NSString::from_str("NSURLVolumeIsLocalKey");
    let Ok(values) = url.resourceValuesForKeys_error(&NSArray::from_slice(&[&*key])) else { return false };
    values.objectForKey(&key).and_then(|value| value.downcast::<NSNumber>().ok()).is_some_and(|local| local.boolValue())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/apps/diacraft/src/system_bin/desktop_bin/mac_trash/tests.rs"]
mod tests;
