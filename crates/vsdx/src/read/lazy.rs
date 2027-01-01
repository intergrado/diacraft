//! A stencil whose masters are read when they are asked for.
//!
//! [`LazyStencil::open`] reads the archive's directory, the content types, the document part, the masters index, the themes, the properties
//! and DiaCraft's own settings, and keeps the file's compressed bytes. **No master part is inflated until [`LazyStencil::master`] asks for
//! it**; the functions of a whole read ([`read`](super::read())) then read it, so the master, what is said of it and its refusal are that
//! read's. The masters most recently used are kept, at most [`CACHED_MASTERS`] of them and [`CACHED_BYTES`]. [`LazyStencil::open_checked`]
//! also reads every master once, one at a time, and every other part, so that a damaged file is refused at the open. **The counts of all
//! masters are summed against the limits as a whole read sums them; memory is charged for what is held at once.** A master alone is held
//! to the limits by itself, so it may show a picture that a whole read leaves out because all pictures together pass their limit.

mod cache;
mod carried;
mod checked_rows;
mod master_read;
mod noted_rows;
mod skeleton;

pub use cache::{CACHED_BYTES, CACHED_MASTERS, CacheUse};
pub use master_read::MasterRead;

pub(crate) use carried::Apart;
use std::borrow::Cow;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use diacraft_container::Work;
use diacraft_doc::{Document, Master};
use diacraft_opc::PackageOnDemand;

use cache::Cache;
use checked_rows::CheckedRows;
use master_read::master_bytes;
use skeleton::Skeleton;

use super::held::Derived;
use super::reader::{LivePictures, Reader};
use crate::error::VsdxError;
use crate::limits::Limits;
use crate::report::{ReadReport, Variant};

/// What of a stencil changes as it is read.
#[derive(Default)]
struct Live {
    cache: Cache,
    /// The master parts read so far.
    inflated: u64,
}

/// A stencil opened without its masters' shapes: see the module's documentation.
pub struct LazyStencil {
    parts: PackageOnDemand,
    limits: Limits,
    opened: Skeleton,
    /// What a checked open said, which is what a whole read says.
    checked: Option<ReadReport>,
    /// The bytes of each master a checked open read, by its position; empty after an open that read none.
    sizes: Vec<u64>,
    live: Mutex<Live>,
    /// The pictures of the masters read, for as long as somebody holds them: one of each part.
    pictures: LivePictures,
}

/// What a checked open hands each master to: the document without its masters' shapes, where the master is in the document's list, and the master. It is let go when the call returns, unless
/// the caller keeps it.
pub type Visit<'v> = dyn FnMut(&Document, usize, &Arc<Master>) + 'v;

impl LazyStencil {
    /// Reads what [`LazyStencil::skeleton`] holds of the package in `bytes` within `limits`. No master part, page part or picture is inflated, so damage in one is not found here.
    ///
    /// # Errors
    /// What [`read`](super::read()) refuses the parts for that it reads: a file that is no package, a package with no document, damage and the limits.
    pub fn open(bytes: impl Into<Cow<'static, [u8]>>, limits: &Limits) -> Result<LazyStencil, VsdxError> {
        let parts = PackageOnDemand::open(bytes, &limits.opc)?;
        let opened = Skeleton::read(&parts, limits)?;
        Ok(LazyStencil::of(parts, limits, opened))
    }

    /// [`LazyStencil::open`], and then every part read once more, in the order [`read`](super::read()) reads them: each master is given to `visit` in the document's order and let go of before the
    /// next is read; the pages, the comments, the data sets and the validation are read and let go of; and a part no reader knows is inflated, to find it whole. A picture that several masters
    /// show is inflated twice at the most. [`LazyStencil::notes`] then says what the whole read says.
    ///
    /// **`visit` is called before the file is known to be whole**, and not again after damage was met: a caller drops what it made of the masters when this is an error.
    ///
    /// # Errors
    /// What [`read`](super::read()) refuses, in its words.
    pub fn open_checked(bytes: impl Into<Cow<'static, [u8]>>, limits: &Limits, visit: &mut Visit<'_>) -> Result<LazyStencil, VsdxError> {
        let parts = PackageOnDemand::open(bytes, &limits.opc)?;
        let checked = match Skeleton::read(&parts, limits) {
            Ok(opened) => check(&parts, limits, &opened, visit).map(|(report, sizes)| (opened, report, sizes)),
            // An open reads the parts in another order than a whole read, which may meet something else first.
            Err(refusal) => Err(check(&parts, limits, &Skeleton::none(), &mut |_, _, _| {}).err().unwrap_or(refusal)),
        };
        // A whole read inflates every entry before it looks at one: a damaged one is its answer, whatever else is wrong with the file.
        parts.check_rest()?;
        let (opened, report, sizes) = checked?;
        let mut stencil = LazyStencil::of(parts, limits, opened);
        stencil.live.get_mut().unwrap_or_else(PoisonError::into_inner).inflated = sizes.1;
        stencil.checked = Some(report);
        stencil.sizes = sizes.0;
        Ok(stencil)
    }

    fn of(parts: PackageOnDemand, limits: &Limits, opened: Skeleton) -> LazyStencil {
        LazyStencil {
            parts,
            limits: limits.clone(),
            opened,
            checked: None,
            sizes: Vec::new(),
            live: Mutex::default(),
            pictures: LivePictures::default(),
        }
    }

    fn live(&self) -> MutexGuard<'_, Live> {
        self.live.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// What the package is, by the content type of its document part: a drawing and a template open here too, and it is the caller's to say whether one is a stencil.
    #[must_use]
    pub fn variant(&self) -> Option<Variant> {
        self.opened.report.variant
    }

    /// The document without its masters' shapes and connects, and without its pages, comments, data sets, validation and the parts and rows it holds beside the model: the tables, the styles, the
    /// themes, the properties, DiaCraft's own settings, and each master's names, sheet, icon and relationship. `Master::part_name` is the part the row leads to, where the package has it.
    #[must_use]
    pub fn skeleton(&self) -> &Document {
        &self.opened.doc
    }

    /// How many masters the index lists.
    #[must_use]
    pub fn master_count(&self) -> usize {
        self.opened.parts.len()
    }

    /// The `ID` of each master the index lists, in its order.
    pub fn master_ids(&self) -> impl Iterator<Item = u32> + '_ {
        self.opened.doc.masters.iter().map(|master| master.id)
    }

    /// The master at `position` of the document's list: the kept one, or its part inflated and parsed now. A formula of it that names another master (`USE()`) names it by a name the skeleton has,
    /// and the caller asks for that one by its position. A picture that a master somebody holds shows too is that master's: it is not inflated again.
    ///
    /// # Errors
    /// A position past the list, a damaged part, or a part past a limit, in the words of [`read`](super::read()).
    pub fn master(&self, position: usize) -> Result<Arc<Master>, VsdxError> {
        self.master_read(position).map(|read| Arc::clone(&read.master))
    }

    /// [`LazyStencil::master`], with what a whole read puts beside the master in the document and what it says of it.
    ///
    /// # Errors
    /// Those of [`LazyStencil::master`].
    pub fn master_read(&self, position: usize) -> Result<Arc<MasterRead>, VsdxError> {
        if let Some(read) = self.live().cache.get(position) {
            return Ok(read);
        }
        let (read, inflated) = self.read_master(position)?;
        let read = Arc::new(read);
        let bytes = master_bytes(&read.master, &read.stand_ins, &read.rels);
        let mut live = self.live();
        live.inflated = live.inflated.saturating_add(inflated);
        live.cache.put(position, bytes, &read);
        Ok(read)
    }

    /// Reads the master at `position`, and says how many master parts that inflated.
    fn read_master(&self, position: usize) -> Result<(MasterRead, u64), VsdxError> {
        let (Some(row), Some(part)) = (self.opened.doc.masters.get(position), self.opened.parts.get(position)) else {
            return Err(VsdxError::NoMaster(position));
        };
        let mut reader = Reader::on_demand(&self.parts, &self.limits);
        reader.style_ids = Arc::clone(&self.opened.style_ids);
        reader.media.live = Some(self.pictures.clone());
        let mut master = Master::clone(row);
        master.part_name = None;
        let mut derived = Derived::default();
        let read = reader.fill_master(&mut master, part.as_ref(), &mut derived);
        reader.answer(read)?;
        let (master, stand_ins) = reader.carry_master(master, &self.opened.carried);
        reader.answer(Ok(()))?;
        let mut one = Document::empty();
        one.masters.push(master);
        one.check_limits().map_err(VsdxError::Model)?;
        // (The rows of its texts, as a whole read leaves them: they are looked up under the styles of the file.)
        (one.styles, one.fonts) = (self.opened.doc.styles.clone(), Arc::clone(&self.opened.doc.fonts));
        diacraft_doc::root_face::taken_out_of_the_rows(&mut one, self.opened.states_the_face);
        let apart = reader.set_apart_silent_rows(&mut one);
        reader.answer(apart)?;
        let Some(master) = one.masters.get(0).map(Arc::clone) else { return Err(VsdxError::NoMaster(position)) };
        reader.masters_read = 1;
        let rels = std::mem::take(&mut reader.held.rels);
        let report = reader.finish(None, self.parts.file_bytes());
        Ok((MasterRead { master, rels, stand_ins, report }, reader.master_parts))
    }

    /// The bytes that the master at `position` was when a checked open read it, of model, of the pictures it shows and of the PNGs that stand for them: what a caller that reads one too large to be kept ([`CACHED_BYTES`]) makes
    /// room for. 0 where no checked open read it.
    #[must_use]
    pub fn master_bytes(&self, position: usize) -> u64 {
        self.sizes.get(position).copied().unwrap_or(0)
    }

    /// What an open that checked everything said of the file, as [`read`](super::read()) says it but for the memory it held (`Stats::memory_bytes`, `Stats::memory_peak`); of an open that read no
    /// master, what it said of the parts it read.
    #[must_use]
    pub fn notes(&self) -> &ReadReport {
        self.checked.as_ref().unwrap_or(&self.opened.report)
    }

    /// How many parts the file holds that no field of the model says, which a whole read keeps as bytes (`Document::parts`): counted by a checked open, and 0 after another.
    #[must_use]
    pub fn kept_parts(&self) -> usize {
        self.checked.as_ref().map_or(0, |report| report.held_parts)
    }

    /// What the reads have cost so far, in the container's units.
    #[must_use]
    pub fn work(&self) -> Work {
        self.parts.work()
    }

    /// How many master parts have been inflated, the ones a checked open read counted.
    #[must_use]
    pub fn masters_inflated(&self) -> u64 {
        self.live().inflated
    }

    /// What the cache holds now.
    #[must_use]
    pub fn cached(&self) -> CacheUse {
        self.live().cache.holds()
    }
}

impl fmt::Debug for LazyStencil {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LazyStencil").field("variant", &self.variant()).field("masters", &self.master_count()).finish_non_exhaustive()
    }
}

/// The whole read of `parts`, with each master shown to `visit` and let go of: what it said, the bytes of each master, and how many master parts it inflated.
fn check(parts: &PackageOnDemand, limits: &Limits, opened: &Skeleton, visit: &mut Visit<'_>) -> Result<(ReadReport, (Vec<u64>, u64)), VsdxError> {
    let mut reader = Reader::on_demand(parts, limits);
    reader.apart = Apart::Check;
    reader.package_warnings(parts.names().warnings());
    let mut rows = CheckedRows::new(opened, visit);
    let read = reader.read_document(&mut rows);
    let sizes = std::mem::take(&mut rows.sizes);
    drop(rows);
    let doc = reader.answer(read)?;
    doc.check_limits().map_err(VsdxError::Model)?;
    let report = reader.finish(Some(&doc), parts.file_bytes());
    Ok((report, (sizes, reader.master_parts)))
}
