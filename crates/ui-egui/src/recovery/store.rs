//! Private, bounded recovery snapshots. Every live slot owns a native file lock.

use std::fs::{self, File, OpenOptions, TryLockError};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use serde::{Deserialize, Serialize};

const PREFIX: &str = "recovery-";
const LOCK: &str = "live.lock";
const INFO: &str = "drawing.json";
const DRAWING: &str = "drawing.diacraft";
const OTHER_INFO: &str = "drawing-next.json";
const OTHER_DRAWING: &str = "drawing-next.diacraft";
const ACTIVE: &str = "active";
const PENDING_ACTIVE: &str = "pending-active";
const PENDING_INFO: &str = "pending.json";
const PENDING_DRAWING: &str = "pending.diacraft";
const RETIRED: &str = "retired";
const MAX_SLOTS: usize = 32;
const MAX_ENTRIES: usize = 256;
const MAX_DRAWING_BYTES: u64 = diacraft_engine::recovery::MAX_BYTES;
const MAX_TOTAL_BYTES: u64 = 160 * 1024 * 1024;
const MAX_INFO_BYTES: usize = 16 * 1024;
const FILES: &[&str] = &[DRAWING, INFO, OTHER_DRAWING, OTHER_INFO, ACTIVE, PENDING_ACTIVE, PENDING_DRAWING, PENDING_INFO, RETIRED];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Checkpoint {
    First,
    Second,
}

impl Checkpoint {
    fn names(self) -> (&'static str, &'static str) {
        match self {
            Self::First => (DRAWING, INFO),
            Self::Second => (OTHER_DRAWING, OTHER_INFO),
        }
    }

    fn alternate(self) -> Self {
        match self {
            Self::First => Self::Second,
            Self::Second => Self::First,
        }
    }

    fn byte(self) -> u8 {
        match self {
            Self::First => b'0',
            Self::Second => b'1',
        }
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub(super) struct Snapshot {
    pub title: String,
    pub original: Option<String>,
    pub saved: String,
}

#[derive(Clone, Debug)]
pub(super) struct Record {
    pub info: Option<Snapshot>,
    pub drawing: PathBuf,
    pub bytes: u64,
    live: bool,
}

pub(super) struct Slot {
    root: PathBuf,
    path: PathBuf,
    live: File,
}

impl Slot {
    pub fn create(root: &Path) -> io::Result<Self> {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        private_dir(root, true)?;
        let guard = root_file(root)?;
        match guard.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(io::Error::from(io::ErrorKind::WouldBlock)),
            Err(TryLockError::Error(error)) => return Err(error),
        }
        let timestamp = jiff::Timestamp::now().as_millisecond();
        let process = std::process::id();
        for _ in 0..MAX_SLOTS {
            let seq = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!("{PREFIX}{timestamp}-{process}-{seq}"));
            match private_dir(&path, false) {
                Ok(()) => {
                    let live = OpenOptions::new().read(true).write(true).create_new(true).open(path.join(LOCK))?;
                    live.lock()?;
                    return Ok(Self { root: root.to_path_buf(), path, live });
                }
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {}
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("no recovery slot was available"))
    }

    /// Writes and validates sizes before publishing the new copy. The retirement marker
    /// makes a copy undiscoverable even if a save overlaps the final rename.
    pub fn write(&mut self, snapshot: &Snapshot, write_model: impl FnOnce(&Path) -> io::Result<()>) -> io::Result<()> {
        let model = self.path.join(PENDING_DRAWING);
        let metadata = self.path.join(PENDING_INFO);
        let result = (|| {
            // Serialize staging across processes as well as publication. UI slot creation only tries this lock.
            let _guard = root_lock(&self.root)?;
            remove_file(&model)?;
            write_model(&model)?;
            let size = fs::symlink_metadata(&model)?;
            if !size.is_file() || size.len() > MAX_DRAWING_BYTES || size.len() == 0 {
                return Err(io::Error::other("a recovery drawing exceeds the 64 MiB snapshot limit"));
            }
            if self.path.join(RETIRED).exists() {
                return Ok(());
            }
            let info = serde_json::to_vec(snapshot).map_err(io::Error::other)?;
            if info.len() > MAX_INFO_BYTES {
                return Err(io::Error::other("recovery metadata is too large"));
            }
            write_pending(&metadata, &info)?;
            prune(&self.root, &self.path, size.len())?;
            if !self.path.join(RETIRED).exists() {
                let old = active(&self.path);
                let next = old.map_or(Checkpoint::First, Checkpoint::alternate);
                let (drawing, info) = next.names();
                fs::rename(&model, self.path.join(drawing))?;
                fs::rename(&metadata, self.path.join(info))?;
                let active_marker = self.path.join(PENDING_ACTIVE);
                write_pending(&active_marker, &[next.byte()])?;
                fs::rename(&active_marker, self.path.join(ACTIVE))?;
                #[cfg(unix)]
                File::open(&self.path)?.sync_all()?;
                if let Some(old) = old {
                    let (drawing, info) = old.names();
                    remove_file(&self.path.join(drawing))?;
                    remove_file(&self.path.join(info))?;
                }
            }
            Ok(())
        })();
        result.and(remove_file(&model)).and(remove_file(&metadata))
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Marks a copy as obsolete before an intentional close can exit the process.
    pub fn retire(path: &Path) -> io::Result<()> {
        if !name_is_slot(path) || !fs::symlink_metadata(path)?.is_dir() {
            return Err(io::Error::other("an invalid recovery slot"));
        }
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(path.join(RETIRED))
            .and_then(|file| file.sync_all())
            .or_else(|error| if error.kind() == io::ErrorKind::AlreadyExists { Ok(()) } else { Err(error) })
    }

    pub fn purge(self) -> io::Result<()> {
        let root = self.root.clone();
        let record = Record { info: None, drawing: self.path.join(DRAWING), bytes: 0, live: false };
        drop(self);
        discard(&root, &record)
    }

    #[cfg(test)]
    pub fn clear(&mut self) -> io::Result<()> {
        for name in FILES {
            remove_file(&self.path.join(name))?;
        }
        Ok(())
    }
}

fn private_dir(path: &Path, recursive: bool) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(recursive);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt as _;
        builder.mode(0o700);
    }
    builder.create(path)?;
    if !fs::symlink_metadata(path)?.is_dir() {
        return Err(io::Error::other("the recovery folder is not a private directory"));
    }
    Ok(())
}

fn write_pending(path: &Path, bytes: &[u8]) -> io::Result<()> {
    remove_file(path)?;
    let mut file = OpenOptions::new().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()
}

fn active(path: &Path) -> Option<Checkpoint> {
    let path = path.join(ACTIVE);
    if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file() && meta.len() == 1) {
        return None;
    }
    let mut byte = [0];
    File::open(path).ok()?.read_exact(&mut byte).ok()?;
    match byte {
        [b'0'] => Some(Checkpoint::First),
        [b'1'] => Some(Checkpoint::Second),
        _ => None,
    }
}

fn complete(path: &Path) -> Option<Checkpoint> {
    let active = active(path)?;
    let has_file = |checkpoint: Checkpoint, metadata: bool| {
        let (drawing, info) = checkpoint.names();
        fs::symlink_metadata(path.join(if metadata { info } else { drawing })).is_ok_and(|meta| meta.is_file())
    };
    if has_file(active, false) {
        Some(active)
    } else {
        // A storage device may have replayed an older directory entry after an interrupted flush.
        // Salvage the complete other pair rather than suppressing it or borrowing its metadata.
        let backup = active.alternate();
        (has_file(backup, false) && has_file(backup, true)).then_some(backup)
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        // Do not remove committed snapshots on an unclean shutdown.
        // The lifetime of this file lock identifies a live window to other processes.
        let _ = self.live.unlock();
    }
}

fn root_lock(root: &Path) -> io::Result<File> {
    let file = root_file(root)?;
    file.lock()?;
    Ok(file)
}

fn root_file(root: &Path) -> io::Result<File> {
    if !fs::symlink_metadata(root)?.is_dir() {
        return Err(io::Error::other("the recovery folder is not a private directory"));
    }
    let path = root.join("recovery.lock");
    if fs::symlink_metadata(&path).is_ok_and(|meta| !meta.is_file()) {
        return Err(io::Error::other("the recovery folder has an invalid lock"));
    }
    OpenOptions::new().read(true).write(true).create(true).truncate(false).open(path)
}

fn name_is_slot(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .and_then(|name| name.strip_prefix(PREFIX))
        .is_some_and(|id| !id.is_empty() && id.len() <= 80 && id.bytes().all(|byte| byte.is_ascii_digit() || byte == b'-'))
}

fn remove_file(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error),
    }
}

fn slot_paths(root: &Path) -> io::Result<Vec<PathBuf>> {
    let entries = match fs::read_dir(root) {
        Ok(entries) => entries,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error),
    };
    let mut paths = Vec::new();
    for (count, entry) in entries.enumerate() {
        if count == MAX_ENTRIES {
            return Err(io::Error::other("the recovery folder has too many entries"));
        }
        let entry = entry?;
        let path = entry.path();
        if entry.file_type()?.is_dir() && name_is_slot(&path) {
            paths.push(path);
        }
    }
    Ok(paths)
}

fn stale_slot(path: &Path) -> io::Result<Option<File>> {
    let lock = path.join(LOCK);
    if !fs::symlink_metadata(&lock).is_ok_and(|meta| meta.is_file()) {
        return Ok(None);
    }
    let file = OpenOptions::new().read(true).write(true).open(lock)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(error)) => Err(error),
    }
}

fn info(path: &Path) -> Option<Snapshot> {
    if !fs::symlink_metadata(&path).is_ok_and(|meta| meta.is_file() && meta.len() <= MAX_INFO_BYTES as u64) {
        return None;
    }
    let mut file = File::open(path).ok()?.take(MAX_INFO_BYTES as u64 + 1);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).ok()?;
    if bytes.len() > MAX_INFO_BYTES {
        return None;
    }
    let mut snapshot: Snapshot = serde_json::from_slice(&bytes).ok()?;
    snapshot.title = diacraft_engine::shown(&snapshot.title, 128);
    snapshot.original = snapshot.original.as_deref().map(|name| diacraft_engine::shown(name, 2048));
    snapshot.saved = snapshot.saved.parse::<jiff::Timestamp>().ok()?.to_string();
    Some(snapshot)
}

fn records(root: &Path, excluding: Option<&Path>, live: bool) -> io::Result<Vec<Record>> {
    let mut found = Vec::new();
    for path in slot_paths(root)? {
        if excluding == Some(path.as_path()) {
            continue;
        }
        let unlocked = match stale_slot(&path) {
            Ok(unlocked) => unlocked,
            Err(error) => {
                log::warn!("a recovery slot is unreadable: {error}");
                continue;
            }
        };
        if path.join(RETIRED).exists() {
            if let Some(lock) = unlocked {
                drop(lock);
                let record = Record { info: None, drawing: path.join(DRAWING), bytes: 0, live: false };
                // A previous process may have exited before it finished deleting the obsolete slot.
                let _ = discard_locked(root, &record);
            }
            continue;
        }
        if unlocked.is_none() && !live {
            continue;
        }
        let checkpoint = complete(&path);
        let (drawing, metadata) = checkpoint.unwrap_or(Checkpoint::First).names();
        let drawing = path.join(drawing);
        if checkpoint.is_some()
            && let Ok(meta) = fs::symlink_metadata(&drawing)
            && meta.is_file()
        {
            if let Some(checkpoint) = checkpoint.filter(|_| unlocked.is_some()) {
                let (stale_drawing, stale_info) = checkpoint.alternate().names();
                for name in [stale_drawing, stale_info, PENDING_DRAWING, PENDING_INFO, PENDING_ACTIVE] {
                    // This slot is not in use. A failed cleanup is retried when it is scanned again.
                    let _ = remove_file(&path.join(name));
                }
            }
            let info = if meta.len() <= MAX_DRAWING_BYTES { info(&path.join(metadata)) } else { None };
            found.push(Record { info, drawing, bytes: meta.len(), live: unlocked.is_none() });
        } else if let Some(lock) = unlocked {
            drop(lock);
            let record = Record { info: None, drawing, bytes: 0, live: false };
            // An unclean shutdown before publication must not leave unbounded staging files.
            let _ = discard_locked(root, &record);
        } else if !path.join(LOCK).exists() {
            // Slot creation also holds the root lock, so this cannot be a newly live slot.
            let _ = fs::remove_dir(&path);
        }
    }
    // IDs have timestamp prefixes and remain a stable fallback when metadata is damaged.
    found.sort_by(|a, b| {
        let time = |record: &Record| record.info.as_ref().and_then(|info| info.saved.parse::<jiff::Timestamp>().ok());
        time(b).cmp(&time(a)).then_with(|| b.drawing.cmp(&a.drawing))
    });
    Ok(found)
}

pub(super) fn list(root: &Path) -> io::Result<Vec<Record>> {
    match fs::symlink_metadata(root) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        other => other?,
    };
    let _guard = root_lock(root)?;
    records(root, None, false)
}

/// Keep an old snapshot live until the recovered drawing is saved or intentionally replaced.
pub(super) fn lease(root: &Path, record: &Record) -> io::Result<File> {
    let _guard = root_lock(root)?;
    let path = validated_path(root, record)?;
    let lock = stale_slot(path)?.ok_or_else(|| io::Error::other("the recovery belongs to a running window"))?;
    let selected = complete(path).map(|selection| path.join(selection.names().0));
    if path.join(RETIRED).exists()
        || selected.as_ref() != Some(&record.drawing)
        || !fs::symlink_metadata(&record.drawing).is_ok_and(|meta| meta.is_file())
    {
        return Err(io::Error::other("the recovery copy no longer exists"));
    }
    Ok(lock)
}

/// Only a recovery slot known to the private root can be discarded. Other files are left untouched.
pub(super) fn discard(root: &Path, record: &Record) -> io::Result<()> {
    let _guard = root_lock(root)?;
    discard_locked(root, record)
}

fn discard_locked(root: &Path, record: &Record) -> io::Result<()> {
    let path = validated_path(root, record)?;
    let lock = stale_slot(path)?.ok_or_else(|| io::Error::other("the recovery belongs to a running window"))?;
    for name in FILES {
        remove_file(&path.join(name))?;
    }
    drop(lock);
    remove_file(&path.join(LOCK))?;
    fs::remove_dir(path)
}

fn validated_path<'a>(root: &Path, record: &'a Record) -> io::Result<&'a Path> {
    let path = record.drawing.parent().ok_or_else(|| io::Error::other("an invalid recovery slot"))?;
    if !matches!(record.drawing.file_name().and_then(|name| name.to_str()), Some(DRAWING | OTHER_DRAWING))
        || path.parent() != Some(root)
        || !name_is_slot(path)
        || !fs::symlink_metadata(path).is_ok_and(|meta| meta.is_dir())
    {
        return Err(io::Error::other("an invalid recovery slot"));
    }
    Ok(path)
}

fn prune(root: &Path, writing: &Path, bytes: u64) -> io::Result<()> {
    let mut copies = records(root, Some(writing), true)?;
    let mut total = copies.iter().fold(bytes, |total, record| total.saturating_add(record.bytes));
    while copies.len() >= MAX_SLOTS || total > MAX_TOTAL_BYTES {
        let Some(index) = copies.iter().rposition(|record| !record.live) else {
            return Err(io::Error::other("other windows are using the recovery storage limit"));
        };
        let old = copies.remove(index);
        // Another process may have opened a slot since collecting the list. Never remove a live copy.
        if discard_locked(root, &old).is_ok() {
            total = total.saturating_sub(old.bytes);
        } else {
            return Err(io::Error::other("other windows are using the recovery storage limit"));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "store_tests.rs"]
#[allow(clippy::unwrap_used)]
mod tests;
