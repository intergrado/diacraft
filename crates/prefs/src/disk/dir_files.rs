//! The files beside `config.toml`, in `<config>/proofing/<folder>/`.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use craft_atomic::{NewFilePermissions, WriteOptions};

use crate::files::{Edit, FileHost, FileKind, FileName, PrefsError, apply};
use crate::lock::Lock;
use crate::shown;

/// How many times the lock of the folder is tried for, ten milliseconds apart: ten seconds at most. A change holds it for a read and an atomic write (a flush to the disk),
/// which a loaded machine can make slow; giving up early would lose the other program's word or this one's.
const LOCK_TRIES: u32 = 1_000;

/// The folder of the files beside `config.toml`.
pub(super) const PROOFING_DIR: &str = "proofing";

/// The most files a listing names.
const MAX_LISTED: usize = 1_024;

/// The most entries of a folder that are looked at: a folder somebody filled with files is not read to its end.
const MAX_SCANNED: usize = 16_384;

/// The files beside `config.toml`, in `<config>/proofing/<folder>/`.
pub(crate) struct DirFiles {
    pub root: PathBuf,
}

impl DirFiles {
    /// The path of `file`: its name as it is written, else the file the folder holds under another case of the extension (`words.DIC` for `words.dic`), which is what a listing names.
    fn path(&self, file: &FileName) -> PathBuf {
        let folder = self.root.join(file.kind().folder());
        let plain = folder.join(file.file());
        if fs::symlink_metadata(&plain).is_ok() {
            return plain;
        }
        files_of(&folder, file.kind()).into_iter().flatten().find(|(name, _)| name == file).map_or(plain, |(_, path)| path)
    }
}

impl FileHost for DirFiles {
    fn read(&self, file: &FileName, limit: usize) -> Result<Option<Vec<u8>>, PrefsError> {
        let path = self.path(file);
        let too_big = || PrefsError::Refused(format!("{} is more than {limit} bytes", shown(&file.key(), 80)));
        match fs::metadata(&path) {
            // A link whose target is not there is a file that cannot be read, not one that is missing.
            Err(e) if e.kind() == std::io::ErrorKind::NotFound && fs::symlink_metadata(&path).is_ok() => {
                return Err(PrefsError::Io(format!("{} is a link to a file that is not there", shown(&file.key(), 80))));
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(PrefsError::io(&file.key(), &e)),
            // A folder, a device or a pipe is not a file of ours, and a pipe would block the open.
            Ok(meta) if !meta.is_file() => return Err(PrefsError::Refused(format!("{} is not a regular file", shown(&file.key(), 80)))),
            Ok(meta) if meta.len() > limit as u64 => return Err(too_big()),
            Ok(_) => {}
        }
        let opened = fs::File::open(&path).map_err(|e| PrefsError::io(&file.key(), &e))?;
        let mut bytes = Vec::new();
        opened.take(limit as u64 + 1).read_to_end(&mut bytes).map_err(|e| PrefsError::io(&file.key(), &e))?;
        if bytes.len() > limit { Err(too_big()) } else { Ok(Some(bytes)) }
    }

    fn write(&self, file: &FileName, bytes: &[u8]) -> Result<(), PrefsError> {
        let path = self.path(file);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|e| PrefsError::io(&file.key(), &e))?;
        }
        crate::written(WriteOptions::default().with_new_file_permissions(NewFilePermissions::Private).atomic_write(&path, bytes))
            .map_err(|e| PrefsError::io(&file.key(), &e))
    }

    fn remove(&self, file: &FileName) -> Result<bool, PrefsError> {
        match fs::remove_file(self.path(file)) {
            Ok(()) => Ok(true),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
            Err(e) => Err(PrefsError::io(&file.key(), &e)),
        }
    }

    fn list(&self, kind: FileKind) -> Result<Vec<FileName>, PrefsError> {
        let files = files_of(&self.root.join(kind.folder()), kind).map_err(|e| PrefsError::io(kind.folder(), &e))?;
        let mut names: Vec<FileName> = files.map(|(name, _)| name).collect();
        names.sort();
        // Two files that differ in the case of the extension alone are one name.
        names.dedup();
        names.truncate(MAX_LISTED);
        Ok(names)
    }

    fn update(&self, file: &FileName, change: &mut dyn FnMut(Option<Vec<u8>>) -> Result<Edit, PrefsError>) -> Result<(), PrefsError> {
        fs::create_dir_all(&self.root).map_err(|e| PrefsError::io(PROOFING_DIR, &e))?;
        // A lock another program holds for all the tries is an error, and nothing is changed.
        let _lock = Lock::take(&self.root.join(".lock"), LOCK_TRIES).ok_or_else(|| {
            PrefsError::Io("another program has been changing DiaCraft's word lists for ten seconds; try again in a moment".to_owned())
        })?;
        let old = self.read(file, file.kind().max_bytes())?;
        apply(self, file, change(old)?)
    }
}

/// The files of `folder` that are files of `kind`, each with its path, from at most [`MAX_SCANNED`] entries. A folder that is not there has none. An entry of such a name that cannot
/// be looked at (a link to a drive that is not there) is a file, so that reading it says why; a folder or a device of such a name is not.
fn files_of(folder: &Path, kind: FileKind) -> std::io::Result<impl Iterator<Item = (FileName, PathBuf)> + use<>> {
    let entries = match fs::read_dir(folder) {
        Ok(entries) => Some(entries),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e),
    };
    Ok(entries.into_iter().flatten().flatten().take(MAX_SCANNED).filter_map(move |entry| {
        let name = entry.file_name().to_str().and_then(|name| FileName::new(kind, name).ok())?;
        fs::metadata(entry.path()).map_or(true, |m| m.is_file()).then(|| (name, entry.path()))
    }))
}
