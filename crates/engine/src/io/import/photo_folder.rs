//! The picture files of one folder, by the name each is for (`docs/commands/diagrams.md` "Pictures from a folder").
//! It holds nothing of a session: [`list`] looks at the folder once and opens no file, and [`read`] opens only the files a name wants.
//!
//! **Hostile input.** A folder of more than [`MAX_ENTRIES`] entries is refused before any file is opened. Only a regular file is opened, by what the entry itself is: a link, a pipe, a device and a
//! folder with a picture's name are passed over. A file is held to [`MAX_PICTURE_BYTES`] by its length and again as it is read, and one call reads at most [`LIMITS`].

mod alike;
mod name_key;

pub(crate) use name_key::{key, spelling};

use std::collections::{HashMap, HashSet};
use std::fs::DirEntry;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use alike::Alike;

use crate::draw::pictures::{self, Info, MAX_PICTURE_BYTES};
use crate::file_access::{self, Access};

/// The most entries of a folder that are looked at.
const MAX_ENTRIES: usize = 10_000;

/// The extensions of the files that count, in the order the files of one name are tried after those spelled as the name is.
const TYPES: [&str; 11] = ["png", "jpg", "jpeg", "bmp", "gif", "tif", "tiff", "emf", "wmf", "emz", "wmz"];

/// What one call reads at most.
const LIMITS: Limits = Limits { files: 1_024, bytes: 512 * MIB };

const MIB: u64 = 1024 * 1024;

/// The most files and bytes one call reads.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Limits {
    pub files: usize,
    pub bytes: u64,
}

/// The files of a folder with a picture's name, in the order they are tried, and the entries with such a name that are no files.
#[derive(Debug, Default)]
pub(crate) struct Listing {
    files: Vec<Listed>,
    passed_over: Vec<PassedOver>,
}

/// A picture file of the folder.
#[derive(Debug)]
struct Listed {
    /// The file's name, with its extension.
    name: String,
    /// The file's name without its last extension, as it is written: its [`spelling`].
    spelled: String,
    /// What a person's name is matched to: [`key`] of the file's name without its last extension.
    key: String,
    /// The place of its extension in [`TYPES`].
    kind: usize,
    path: PathBuf,
}

/// Why a folder was not read.
#[derive(Debug)]
pub(crate) enum Unlisted {
    /// What was given is no folder.
    Asked(&'static str),
    /// The folder could not be read, or may not be.
    Failed(String),
}

/// The picture read for a name.
#[derive(Debug)]
pub(crate) struct Photo {
    /// The name of the file it was read from.
    pub file: String,
    pub info: Info,
    pub bytes: Arc<[u8]>,
}

/// An entry that was not used, and why.
#[derive(Debug)]
pub(crate) struct PassedOver {
    pub what: String,
    pub why: String,
}

/// What reading the files that a set of names wants found.
#[derive(Debug, Default)]
pub(crate) struct Photos {
    /// The picture of each name that got one, by its [`spelling`]. Two spellings of one [`key`] may share one.
    pub found: HashMap<String, Arc<Photo>>,
    /// Every picture file of the folder, as its name and its [`key`], in the order of the keys.
    pub listed: Vec<(String, String)>,
    pub passed_over: Vec<PassedOver>,
    /// The files of a wanted name that were never opened, because another file of the name was used.
    pub not_used: usize,
    /// The files that the limits of one call left unread.
    pub not_read: usize,
}

/// The picture read, or why not and whether a limit of the call and not the file stopped it.
type PictureRead = Result<(Info, Arc<[u8]>), (String, bool)>;

/// Looks at `folder` once: its picture files, and what has a picture's name and is no file. No file is opened. Refused in words in a browser, for a folder outside those granted to automation, for one
/// that is not there or is no folder, and for one of more than [`MAX_ENTRIES`] entries.
pub(crate) fn list(folder: &Path) -> Result<Listing, Unlisted> {
    if crate::memfs::active() {
        return Err(Unlisted::Failed("a browser cannot open a folder".to_owned()));
    }
    // The roots are asked first, so that a refusal says nothing about whether the folder is there.
    let real = file_access::allow(folder, Access::Read).map_err(|refusal| Unlisted::Failed(refusal.words().to_owned()))?;
    let meta = std::fs::metadata(&real).map_err(|error| unlisted(&error))?;
    if !meta.is_dir() {
        return Err(Unlisted::Asked("this is not a folder: give the folder that holds the pictures"));
    }
    let mut listing = Listing::default();
    for (n, entry) in std::fs::read_dir(&real).map_err(|error| unlisted(&error))?.enumerate() {
        if n >= MAX_ENTRIES {
            return Err(Unlisted::Failed(format!("the folder holds more than {MAX_ENTRIES} entries, the most this reads: nothing was changed")));
        }
        add(&mut listing, &entry.map_err(|error| unlisted(&error))?);
    }
    listing.files.sort_by(|a, b| (&a.key, a.kind, &a.name).cmp(&(&b.key, b.kind, &b.name)));
    listing.passed_over.sort_by(|a, b| a.what.cmp(&b.what));
    Ok(listing)
}

/// Opens the files of `listing` whose name is one of `wanted` (a set of [`spelling`]s), and gives each of them a picture of its name in any letter case: a file spelled exactly so first, then by type
/// and by name. A file that fails is passed over with its reason and the next file of its name is tried. A file that no name wants is never opened.
pub(crate) fn read(listing: Listing, wanted: &HashSet<String>) -> Photos {
    read_within(listing, wanted, LIMITS)
}

fn read_within(listing: Listing, wanted: &HashSet<String>, limits: Limits) -> Photos {
    let mut photos = Photos { passed_over: listing.passed_over, ..Photos::default() };
    let mut left = limits;
    let asked = by_key(wanted);
    for files in listing.files.chunk_by(|a, b| a.key == b.key) {
        photos.listed.extend(files.iter().map(|file| (file.name.clone(), file.key.clone())));
        let Some(spellings) = files.first().and_then(|file| asked.get(&file.key)) else { continue };
        let mut alike = Alike::new(files);
        for spelling in spellings {
            if let Some(photo) = alike.photo_for(spelling, &mut photos, &mut left, limits) {
                photos.found.insert((*spelling).clone(), photo);
            }
        }
        photos.not_used += alike.not_opened();
    }
    photos
}

/// The spellings of `wanted` by their [`key`], each list in order, so that which picture a limit leaves out does not hang on chance.
fn by_key(wanted: &HashSet<String>) -> HashMap<String, Vec<&String>> {
    let mut by: HashMap<String, Vec<&String>> = HashMap::new();
    for spelling in wanted {
        by.entry(key(spelling)).or_default().push(spelling);
    }
    for spellings in by.values_mut() {
        spellings.sort_unstable();
    }
    by
}

/// Reads the picture at `path` within what is `left` of the call's `limits`. `Err` holds the reason, and whether a limit of the call and not the file stopped it.
fn read_one(path: &Path, left: &mut Limits, limits: Limits) -> PictureRead {
    if left.files == 0 {
        return Err((format!("at most {} files are read in one call", limits.files), true));
    }
    let len = crate::file::file_len(path).map_err(|error| (error.to_string(), false))?;
    if len > MAX_PICTURE_BYTES {
        let why = format!("the file is {} MiB, and a picture may be at most {} MiB", len.div_ceil(MIB), MAX_PICTURE_BYTES / MIB);
        return Err((why, false));
    }
    if len > left.bytes {
        return Err((format!("it would pass the {} MiB of pictures that one call reads", limits.bytes.div_ceil(MIB)), true));
    }
    left.files = left.files.saturating_sub(1);
    let bytes = crate::file::read_file(path, MAX_PICTURE_BYTES.min(left.bytes)).map_err(|error| (error.to_string(), false))?;
    let read = bytes.len() as u64;
    left.bytes = left.bytes.saturating_sub(read);
    let bytes = pictures::metafile::unpacked(bytes).map_err(|problem| (problem.message, false))?;
    // What a compressed metafile unpacks to is what is held, so that is charged too: a folder of small files that unpack to much is held to the same bytes.
    let more = (bytes.len() as u64).saturating_sub(read);
    if more > left.bytes {
        return Err((format!("it would pass the {} MiB of pictures that one call reads", limits.bytes.div_ceil(MIB)), true));
    }
    left.bytes = left.bytes.saturating_sub(more);
    let info = pictures::inspect(&bytes).map_err(|problem| (problem.message, false))?;
    Ok((info, Arc::from(bytes)))
}

/// Puts `entry` into `listing` if its name is a picture's. What the entry itself is counts, so a link is never followed.
fn add(listing: &mut Listing, entry: &DirEntry) {
    let os = entry.file_name();
    let path = Path::new(&os);
    let extension = path.extension().and_then(|e| e.to_str());
    let Some(kind) = extension.and_then(|e| TYPES.iter().position(|t| e.eq_ignore_ascii_case(t))) else { return };
    let mut pass = |why: String| listing.passed_over.push(PassedOver { what: os.to_string_lossy().into_owned(), why });
    match entry.metadata() {
        Ok(meta) if meta.file_type().is_symlink() => pass("a link is not followed".to_owned()),
        Ok(meta) if !meta.is_file() => pass("this is not a file".to_owned()),
        Ok(_) => match (os.to_str(), path.file_stem().and_then(|s| s.to_str())) {
            (Some(name), Some(stem)) => {
                listing.files.push(Listed { name: name.to_owned(), spelled: spelling(stem), key: key(stem), kind, path: entry.path() })
            }
            _ => pass("the file's name is not text".to_owned()),
        },
        Err(error) => pass(format!("the file could not be looked at: {error}")),
    }
}

fn unlisted(error: &std::io::Error) -> Unlisted {
    if error.kind() == std::io::ErrorKind::NotFound {
        Unlisted::Asked("there is no such folder")
    } else {
        Unlisted::Failed(format!("the folder could not be read: {error}"))
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/import/photo_folder/tests.rs"]
mod tests;
