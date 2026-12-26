//! The mark of a copy whose drawing was closed without saving: a file `closed` in its slot that holds when that was.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read, Write};
use std::path::Path;

use jiff::Timestamp;

use super::slot::sync_folder;
use super::{CLOSED, PREFIX, name_is_slot, remove_file};

/// The most bytes of a mark that are read: a time as text is far shorter.
const MOST_BYTES: u64 = 64;

/// Marks the slot `folder` as a drawing closed without saving at `at`, and waits until the mark is on the disk. A mark that is there already is written again.
pub(in crate::files::recovery) fn write(folder: &Path, at: Timestamp) -> io::Result<()> {
    if !name_is_slot(folder) || !fs::symlink_metadata(folder)?.is_dir() {
        return Err(io::Error::other("an invalid recovery slot"));
    }
    let path = folder.join(CLOSED);
    remove_file(&path)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(&path)?;
    file.write_all(at.to_string().as_bytes())?;
    file.sync_all()?;
    sync_folder(folder)
}

/// When the drawing of the slot `folder` was closed without saving: `None` when it has no mark. Whatever stands where the mark does says that it was closed, and one that
/// cannot be read counts as the time of the slot's name.
pub(super) fn read(folder: &Path) -> Option<Timestamp> {
    let path = folder.join(CLOSED);
    match fs::symlink_metadata(&path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Ok(meta) if meta.is_file() && meta.len() <= MOST_BYTES => Some(time_of(&path).unwrap_or_else(|| named_at(folder))),
        _ => Some(named_at(folder)),
    }
}

/// Takes the mark off: a file, or an empty folder that stands in its place.
pub(super) fn remove(folder: &Path) -> io::Result<()> {
    let path = folder.join(CLOSED);
    if fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_dir()) {
        return fs::remove_dir(path);
    }
    remove_file(&path)
}

fn time_of(path: &Path) -> Option<Timestamp> {
    let mut words = String::new();
    File::open(path).ok()?.take(MOST_BYTES).read_to_string(&mut words).ok()?;
    words.trim().parse().ok()
}

/// The time a slot's name begins with, and now for a name that holds none, so that a copy with a strange name is not taken for an old one.
fn named_at(folder: &Path) -> Timestamp {
    folder
        .file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix(PREFIX))
        .and_then(|id| id.split('-').next())
        .and_then(|millis| millis.parse::<i64>().ok())
        .and_then(|millis| Timestamp::from_millisecond(millis).ok())
        .unwrap_or_else(Timestamp::now)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/files/recovery/store/closed_mark/tests.rs"]
mod tests;
