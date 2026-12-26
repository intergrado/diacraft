//! A package whose parts are inflated when they are asked for.
//!
//! [`PackageOnDemand::open`] judges the archive's directory by the rules of [`Package::read`], reads the content types stream and keeps
//! the file's compressed bytes, once. **No part is inflated until [`PackageOnDemand::part`] asks for it, and none is kept**: a part asked
//! for twice is inflated twice. A part that is damaged is therefore found when it is asked for, where [`Package::read`] refuses the file;
//! [`PackageOnDemand::check_rest`] reads the entries that nothing has read yet, for a caller that must refuse what a whole read refuses.

use std::borrow::Cow;
use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};

use diacraft_container::zip::{Bytes, Detached};
use diacraft_container::{ContainerError, Work};

use crate::archive::{self, Raw};
use crate::error::OpcError;
use crate::limits::Limits;
use crate::package::Package;

/// What of a package read on demand changes as it is read.
struct Live {
    /// The archive without the file's bytes; out only while an entry is read.
    archive: Option<Detached>,
    /// The entries that were read and found whole, by their place in the directory.
    whole: Vec<bool>,
    work: Work,
}

/// A package opened without its parts: see the module's documentation.
pub struct PackageOnDemand {
    bytes: Cow<'static, [u8]>,
    /// The names of the parts, their content types and the warnings: every part is there by name, and is empty.
    names: Package,
    /// The place in the directory of each part, and the size its row states, in the order of [`Package::parts`].
    entries: Vec<(usize, u64)>,
    live: Mutex<Live>,
}

impl PackageOnDemand {
    /// Reads the directory and the content types stream of the package in `bytes` within `limits`. No part is inflated.
    ///
    /// # Errors
    /// What [`Package::read`] refuses the directory and the stream for. A damaged part is not found here, unless the content types stream is refused: the answer is then the one
    /// [`Package::read`] gives, which reads every entry before it.
    pub fn open(bytes: impl Into<Cow<'static, [u8]>>, limits: &Limits) -> Result<PackageOnDemand, OpcError> {
        let bytes = bytes.into();
        let mut work = Work::default();
        let archive::Directory { mut archive, warnings } = archive::read_directory(&bytes, limits, &mut work)?;
        let mut parts = Vec::with_capacity(archive.entries().len());
        let mut entries = Vec::with_capacity(archive.entries().len());
        let mut stream = None;
        for (index, entry) in archive.entries().iter().enumerate() {
            if entry.counted {
                parts.push((entry.name.clone(), Bytes::Owned(Vec::new())));
                entries.push((index, entry.size));
            } else {
                stream = Some(index);
            }
        }
        let (rows, mut whole) = (archive.rows(), vec![false; archive.entries().len()]);
        let stream = stream.ok_or(OpcError::MissingContentTypes)?;
        let read = archive.inflate(stream, &mut work).map_err(OpcError::from);
        let names = read.and_then(|content_types| Package::of_raw(Raw { parts, content_types, warnings, rows }, limits));
        let names = match names {
            Ok(names) => names,
            Err(refusal) => {
                for index in 0..archive.entries().len() {
                    archive.inflate(index, &mut work)?;
                }
                return Err(refusal);
            }
        };
        if let Some(read) = whole.get_mut(stream) {
            *read = true;
        }
        let live = Live { archive: Some(archive.detach()), whole, work };
        Ok(PackageOnDemand { bytes, names, entries, live: Mutex::new(live) })
    }

    /// The package's names, content types and warnings, as [`Package::read`] gives them. **Every part of it is empty**: the bytes are [`PackageOnDemand::part`]'s.
    #[must_use]
    pub fn names(&self) -> &Package {
        &self.names
    }

    /// The bytes of the part named `name`, inflated now, or `None` if there is no such part. Names are looked up as [`Package::part`] looks them up.
    ///
    /// # Errors
    /// What [`Package::read`] refuses the entry for: damage, or a limit.
    pub fn part(&self, name: &str) -> Result<Option<Vec<u8>>, OpcError> {
        let Some(&(index, _)) = self.names.place_of(name).and_then(|place| self.entries.get(place)) else { return Ok(None) };
        self.inflate(&mut self.live(), index).map(Some)
    }

    /// The size the archive states for the part named `name`: what [`PackageOnDemand::part`] gives is as long, or is an error.
    #[must_use]
    pub fn size_of(&self, name: &str) -> Option<u64> {
        self.names.place_of(name).and_then(|place| self.entries.get(place)).map(|&(_, size)| size)
    }

    /// The bytes of the file, compressed: what the package holds beside its names.
    #[must_use]
    pub fn file_bytes(&self) -> usize {
        self.bytes.len()
    }

    /// Inflates every entry that has not been read and found whole, one at a time in the order of the directory, and lets go of it.
    ///
    /// # Errors
    /// That of the first entry that is damaged or past a limit: the one [`Package::read`] refuses the file for.
    pub fn check_rest(&self) -> Result<(), OpcError> {
        let mut live = self.live();
        for index in 0..live.whole.len() {
            if !live.whole.get(index).copied().unwrap_or(true) {
                self.inflate(&mut live, index)?;
            }
        }
        Ok(())
    }

    /// What the reads have cost so far, in the container's units.
    #[must_use]
    pub fn work(&self) -> Work {
        self.live().work
    }

    fn live(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn inflate(&self, live: &mut Live, index: usize) -> Result<Vec<u8>, OpcError> {
        // The archive is put back whatever the read gave. It is not there only after a read that ended in a panic.
        let lost = || ContainerError::ZipCorrupt { detail: "the archive was let go of while it was read".to_owned() };
        let mut archive = live.archive.take().ok_or_else(lost)?.attach(&self.bytes)?;
        let read = archive.inflate(index, &mut live.work);
        live.archive = Some(archive.detach());
        let bytes = read?;
        if let Some(whole) = live.whole.get_mut(index) {
            *whole = true;
        }
        Ok(bytes)
    }
}

impl fmt::Debug for PackageOnDemand {
    /// The names of the parts, not their bytes.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PackageOnDemand").field("file_bytes", &self.bytes.len()).field("names", &self.names).finish_non_exhaustive()
    }
}
