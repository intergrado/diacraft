//! The new pictures of a package: a new picture shape is a `draw:frame` whose `draw:image` names a new entry under `Pictures/`, which the save puts
//! in the package with a row of the manifest.
//!
//! Each rule here is a rule of the save and tested as such. **The type is told by the bytes** ([`picture_type`], as the reader judges a picture):
//! PNG, JPEG, GIF, BMP, EMF and WMF, and SVG, WebP and TIFF, which are two entries, the original and the PNG that stands for it (`diacraft_doc::standin`).
//! **A picture of any other format is written with the bytes it has**, under the type its own file gave it ([`written_type`]): writing needs no drawing. **The same bytes are one entry**, and **the name
//! is the writer's own** ([`PictureBook::add`]). **The package made must be one DiaCraft reads**: each cap the reader holds a package to is checked
//! before a byte is copied, and a picture that deflates past the ratio the container reads is refused in words ([`WORDS_RATIO`], [`made_error`]).
//! **A picture that came from the file goes back into it whatever the file is like** ([`PictureBook::add_media`]).

mod of_the_file;

use std::collections::{HashMap, HashSet};
use std::hash::Hasher;
use std::sync::Arc;

use diacraft_container::zip::Method;
use diacraft_doc::{Cell, CellAddr, Document, Media, Shape, Sheet};
use diacraft_sheetxml::model::BUCKET_MAX;
use of_the_file::{OfTheFile, Place};

use super::own::{PageTurn, wrap_turn};
use crate::limits::Limits;
use crate::package::Opened;
use crate::package::picturetype::KINDS;
use crate::read::values::cells;
use crate::read::values::names::Ns;
use crate::write::changes::compare::NewShape;
use crate::write::markup::scan::{Holder, PartKind, scan_part};
use crate::write::splice::has_bad_char;
use crate::write::splice::package::archive::Changes;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};
use crate::write::{WriteError, WriteWork};

/// The most characters of a media type that a file gives a picture and a save writes.
const MOST_OF_A_TYPE: usize = 255;

/// The media type of a file that says no type.
const UNKNOWN_TYPE: &str = "application/octet-stream";

/// The words of a refusal of an SVG or WebP picture the drawing holds no PNG stand-in for: the engine makes one before every save.
pub(crate) const WORDS_NO_STANDIN: &str = "a new SVG, WebP or TIFF picture with no PNG replacement (DiaCraft draws one before it saves)";

/// The words of a refusal of a picture that deflates past the ratio the package layer reads.
pub(crate) const WORDS_RATIO: &str =
    "a new picture that deflates past the compression ratio the package layer reads (the entry is deflated, and a package with it would not open)";

/// The words of a limit passed by the hashes of the pictures (bytes charged to the save's scan).
const HASH_WORDS: &str = "bytes of pictures looked at to tell the same picture twice";

/// The words of a limit passed by the comparisons of equal pictures (bytes charged to the save's copies: a picture found equal is a copy not made).
const COMPARE_WORDS: &str = "bytes of pictures compared with an equal one (the copy each of them saves)";

/// The words of a refusal of a new picture in a file that holds a broken picture link: LibreOffice does not open a drawing that holds an image whose href
/// names no file of the package beside a picture the package holds (measured on 26.8.1.1), so a save that adds the picture would make of a file that opens one that does not.
pub(crate) const WORDS_BROKEN_LINK: &str = "a new picture in a file that holds a broken picture link (an image, fill or background whose href names no file of the package, in content.xml or styles.xml): LibreOffice would not open the result; remove or repair the broken frame first, save, and then add the picture";

/// The words of a refusal of a new picture in a package one of whose XML parts cannot be looked through for the names it already holds.
pub(crate) const WORDS_UNREADABLE_PART: &str = "a new picture in a package whose content.xml or styles.xml is in an encoding the save cannot look through for the names the part already uses (a new picture would take one of them)";

/// What a name in the set of names a part uses costs besides its bytes: the string's own header and the table's slot, rounded up.
const NAME_BYTES: u64 = 96;

/// The namespace of `xlink:href`, which a picture's `draw:image` names its entry by.
pub(crate) const XLINK_URI: &str = "http://www.w3.org/1999/xlink";

/// What a picture is written as: its media type, as the manifest gives it, and the extension of its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct PictureType<'m> {
    pub media: &'m str,
    pub ext: &'m str,
}

/// An entry a save adds to the package for a new picture.
#[derive(Clone, Debug)]
pub(crate) struct NewPicture {
    /// The entry's name, which the frames' hrefs and the manifest's row say.
    pub name: String,
    pub bytes: Arc<[u8]>,
    pub media: Arc<str>,
    /// Whether the picture came from the file: its entry is written as those of an object that comes back are, and stored where deflate would pass the ratio the package layer reads.
    pub back: bool,
}

/// The new pictures of one save: the entries to add, and what is needed to name each and tell one from another. **The bytes are not copied by the
/// book**: it holds the model's `Arc` of them, and the archive is made from it. What the save then holds beside the model (the deflated copy and the
/// archive being put together) is taken from the save's memory room when a picture is put in the book, before either is made.
#[derive(Debug, Default)]
pub(crate) struct PictureBook {
    /// The names no new picture may take, lower-cased: the package's entries, its manifest's rows and the hrefs of the parts written.
    taken: HashSet<String>,
    /// The number the next name tries first.
    cursor: u64,
    entries: Vec<NewPicture>,
    /// The `Arc`s of pictures that were told equal to an entry's by their bytes: kept so that the address each is known by stays its own.
    aliases: Vec<Arc<[u8]>>,
    /// The entry of a picture by where its bytes are in memory and how long they are: the model's own `Arc`, shared by every frame that shows it.
    by_address: HashMap<(usize, usize), usize>,
    /// The own size of each picture a crop was measured on, by the same key; its `Arc` is kept so that the address stays its own.
    pub(in crate::write) sizes: HashMap<(usize, usize), Measured>,
    /// The entries by the length and the hash of their bytes: at most [`BUCKET_MAX`] of them are the candidates a picture of the same length and hash is compared with, the first made, so that a file whose pictures share one key cannot make each new picture cost a comparison with every earlier one.
    by_content: HashMap<(usize, u64), Vec<usize>>,
    /// What the package has room for yet: entries, bytes (uncompressed, over the package), manifest rows, and the bytes of one entry.
    parts_left: usize,
    bytes_left: u64,
    rows_left: usize,
    part_cap: u64,
    /// Why the file takes no picture under a new name; `None` for a file that does.
    no_new: Option<&'static str>,
    of_the_file: OfTheFile,
}

/// A picture that a crop was measured on: its bytes, kept so that their address stays theirs, and its own size if they tell one.
type Measured = (Arc<[u8]>, Option<[u32; 2]>);

impl PictureBook {
    /// The book of a save of `opened`: the names it holds and the room it has left.
    pub(crate) fn of(opened: &Opened<'_>, limits: &Limits, work: &mut WriteWork) -> Result<PictureBook, WriteError> {
        let entries = opened.archive.entries();
        let rows = &opened.manifest.entries;
        let mut taken: HashSet<String> = HashSet::new();
        let wanted = entries.len().saturating_add(rows.len());
        taken.try_reserve(wanted).map_err(|_| WriteError::Limit { what: "memory for the names of a package's entries", max: wanted as u64 })?;
        let mut used = 0u64;
        for entry in entries {
            used = used.saturating_add(entry.size);
            taken.insert(entry.name.to_ascii_lowercase());
        }
        for row in rows {
            taken.insert(row.full_path.to_ascii_lowercase());
        }
        work.manifest_probes = work.manifest_probes.saturating_add(wanted as u64);
        Ok(PictureBook {
            taken,
            cursor: 1,
            parts_left: limits.container.max_parts.saturating_sub(entries.len()),
            bytes_left: limits.container.max_package_bytes.saturating_sub(used),
            rows_left: limits.max_manifest_entries.saturating_sub(rows.len()),
            part_cap: limits.container.max_part_bytes,
            ..PictureBook::default()
        })
    }

    /// Whether the package this save makes holds an entry the picture link `href` names, as the reader resolves it ([`is_broken_link`]), by the names the book knows: the package's entries and
    /// rows, the pictures this save added so far, and the names the parts already use. A link that is no path in the package names none and is not asked about: it counts as held. (The names
    /// are in lower case, so a link that differs from an entry's name by case is held, as the book keeps new names clear of both.)
    pub(crate) fn holds_name(&self, href: &str) -> bool {
        if !is_path_in_the_package(href) {
            return true;
        }
        let decoded = crate::package::percent_decode(href);
        let normalised = decoded.strip_prefix("./").unwrap_or(&decoded);
        let as_written = href.strip_prefix("./").unwrap_or(href);
        [normalised, as_written].into_iter().any(|name| self.taken.contains(&name.to_ascii_lowercase()))
    }

    /// A name no new picture may take: what a part already names by an `href`, in **both** spellings the reader tries: the href percent-decoded and then
    /// stripped of a leading `./` (so `%2E/Pictures/a.png` and `.%2FPictures/a.png` are `Pictures/a.png`), and the href as written with a leading `./` stripped. The names are kept
    /// in lower case, as every name is, and each new one is taken from the save's memory room.
    pub(crate) fn reserve(&mut self, href: &str, work: &mut WriteWork) -> Result<(), WriteError> {
        let decoded = crate::package::percent_decode(href);
        let normalised = decoded.strip_prefix("./").unwrap_or(&decoded);
        let as_written = href.strip_prefix("./").unwrap_or(href);
        for name in [normalised, as_written] {
            let name = name.to_ascii_lowercase();
            if self.taken.contains(&name) {
                continue;
            }
            // What the set holds for the name: its bytes, and the entry of the table that points at them.
            work.hold(name.len() as u64 + NAME_BYTES, "memory for the names a package's parts already use")?;
            self.taken
                .try_reserve(1)
                .map_err(|_| WriteError::Limit { what: "memory for the names a package's parts already use", max: self.taken.len() as u64 })?;
            self.taken.insert(name);
        }
        Ok(())
    }

    /// Looks through **both** XML parts of the package for the names they already use, before any picture is named: `content.xml` and `styles.xml`, whether or not the save changes
    /// them (a frame of a master page in `styles.xml` that names a name no entry holds shows the picture a new entry of that name holds, as a frame of a page does), and each
    /// reserved in both spellings. A part the scan cannot look through is a refusal in words.
    ///
    /// **A broken picture link is a refusal**: an image, a fill, a stroke, a background or a bullet whose href is a path in the package that names no entry of it, in
    /// either part and in any spelling the reader resolves. LibreOffice does not open the file the save would make, though it opens the file as it is.
    pub(crate) fn reserve_parts(&mut self, opened: &mut Opened<'_>, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
        // The entries by name, as the reader resolves a href against them (folders with their slash).
        let entries = opened.archive.entries();
        let index_bytes = index_cost(entries.iter().map(|e| e.name.as_str()));
        work.hold(index_bytes, "memory for the names of a package's entries")?;
        let index: std::collections::HashMap<String, usize> = entries.iter().enumerate().map(|(at, e)| (e.name.clone(), at)).collect();
        let result = self.reserve_parts_in(opened, &index, limits, work);
        work.release(index_bytes);
        result
    }

    /// [`PictureBook::reserve_parts`] for a save of `doc` with the new pictures `pictures`. **A file that takes no new name is no refusal of a picture of its own**: the words are kept for the first picture
    /// that asks for one ([`PictureBook::add_media`]).
    pub(crate) fn reserve_for<'d>(
        &mut self,
        (doc, opened): (&Document, &mut Opened<'_>),
        pictures: impl Iterator<Item = &'d Arc<Media>>,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<(), WriteError> {
        match self.reserve_parts(opened, limits, work) {
            Err(WriteError::Unsupported(words)) => self.no_new = Some(words),
            other => other?,
        }
        self.of_the_file = OfTheFile::of((doc, opened), pictures, self.no_new.is_some(), work)?;
        Ok(())
    }

    fn reserve_parts_in(
        &mut self,
        opened: &mut Opened<'_>,
        index: &std::collections::HashMap<String, usize>,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<(), WriteError> {
        let mut broken = false;
        for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
            let Some(at) = opened.archive.position(name) else { continue };
            let bytes = opened.archive.inflate(at, &mut work.package).map_err(WriteError::Package)?;
            if diacraft_container::xml_scan::is_utf16(&bytes) {
                return Err(WriteError::Unsupported(WORDS_UNREADABLE_PART));
            }
            let found = scan_part(&bytes, kind, limits, work)?;
            drop(bytes);
            for h in &found.hrefs {
                work.manifest_probes = work.manifest_probes.saturating_add(1);
                broken |= matches!(h.holder, Holder::Image | Holder::StyleImage) && is_broken_link(&h.href, index);
                self.reserve(&h.href, work)?;
            }
        }
        if broken { Err(WriteError::Unsupported(WORDS_BROKEN_LINK)) } else { Ok(()) }
    }

    /// The entry a picture of `bytes`, of type `ty`, is written as: the name an earlier picture of the same bytes has, else a new entry, after each
    /// cap is checked and the memory the save will hold for it is taken from its room.
    ///
    /// **The same bytes are one entry**: a picture two new frames show is written once and named by both frames, as the reader reads a part that many
    /// frames name as one copy (the media budget). Bytes are told equal by their length and a hash, then by a comparison of the
    /// bytes, each pass charged: a hash alone would let two pictures be one. **An entry the package already holds is never reused**: telling it holds
    /// the same bytes would take the entry inflated (or its checksum on trust), and a save reads no entry it is not told to; a picture copied from a
    /// frame of the file is written again. **The caps**: one picture past the container's cap for a part, more entries than it reads, more bytes than
    /// it reads over the package, or more rows than the manifest may hold is refused in words.
    pub(crate) fn add(&mut self, bytes: &Arc<[u8]>, ty: PictureType<'_>, limits: &Limits, work: &mut WriteWork) -> Result<&str, WriteError> {
        self.add_as(bytes, ty, None, limits, work)
    }

    /// [`PictureBook::add`] for the picture `media` of a frame. One that came from the file, a copy or one that an undo brought back, is written where the file takes no new name: its frame names the entry
    /// that the file has of it, or the entry goes back under the name it had. Any other is refused there in words.
    pub(crate) fn add_media(&mut self, media: &Media, ty: PictureType<'_>, limits: &Limits, work: &mut WriteWork) -> Result<&str, WriteError> {
        let place = self.of_the_file.place_of(media);
        let wanted = match (self.no_new, place) {
            (None, _) => None,
            // (The name is the model's own, and the entry is the file's: nothing is added.)
            (Some(_), Some(Place::There)) => return self.name_of_the_file(media),
            (Some(_), Some(Place::Gone)) => Some(&*media.part),
            (Some(words), None) => return Err(WriteError::Unsupported(words)),
        };
        let before = self.entries.len();
        self.add_as(&media.bytes, ty, wanted, limits, work)?;
        if place.is_some()
            && let Some(added) = self.entries.get_mut(before)
        {
            added.back = true;
        }
        let address = (media.bytes.as_ptr() as usize, media.bytes.len());
        let at = self.by_address.get(&address).copied().ok_or(WriteError::Mismatch("a picture the book was given is not in it"))?;
        self.name_at(at)
    }

    /// [`PictureBook::add`] for the PNG `media` that stands for a picture the book took. It has a new name, which a file whose parts cannot be looked through has none for.
    pub(crate) fn add_stand_in(&mut self, media: &Media, ty: PictureType<'_>, limits: &Limits, work: &mut WriteWork) -> Result<&str, WriteError> {
        match self.no_new.filter(|words| *words == WORDS_UNREADABLE_PART) {
            Some(words) => Err(WriteError::Unsupported(words)),
            None => self.add(&media.bytes, ty, limits, work),
        }
    }

    fn name_of_the_file(&self, media: &Media) -> Result<&str, WriteError> {
        self.of_the_file.name_of(media).ok_or(WriteError::Mismatch("a picture of the file that the book does not name"))
    }

    /// [`PictureBook::add`] with the name the picture is asked to be written under (the entry a picture of a file was read from): taken when no entry or row of the
    /// package has it, and a name of the writer's own otherwise.
    pub(crate) fn add_as(
        &mut self,
        bytes: &Arc<[u8]>,
        ty: PictureType<'_>,
        wanted: Option<&str>,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<&str, WriteError> {
        self.add_under(bytes, ty, (wanted, false), limits, work)
    }

    /// [`PictureBook::add_as`] for the picture that stands for an object, read from the entry `wanted`: **an entry of its own under that name**, though another entry has the same bytes, because the
    /// picture goes by the number of its object. Where another picture has the name, it is written as any picture is.
    pub(crate) fn add_for_object(
        &mut self,
        bytes: &Arc<[u8]>,
        ty: PictureType<'_>,
        wanted: &str,
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<&str, WriteError> {
        let own = !self.taken.contains(&wanted.to_ascii_lowercase());
        self.add_under(bytes, ty, (Some(wanted), own), limits, work)
    }

    /// Adds a picture under the name `wanted`; `own` says that it takes no part in an entry of the same bytes.
    fn add_under(
        &mut self,
        bytes: &Arc<[u8]>,
        ty: PictureType<'_>,
        (wanted, own): (Option<&str>, bool),
        limits: &Limits,
        work: &mut WriteWork,
    ) -> Result<&str, WriteError> {
        let len = bytes.len();
        let address = (bytes.as_ptr() as usize, len);
        if let Some(&at) = self.by_address.get(&address).filter(|_| !own) {
            return self.name_at(at);
        }
        // One picture past what a part of a package may hold is not a package the reader opens.
        if len as u64 > self.part_cap {
            return Err(WriteError::Limit { what: "bytes in one picture (the most a part of a package holds)", max: self.part_cap });
        }
        // The same bytes as an entry made earlier in the save: by the length and a hash, and then by the bytes.
        work.charge_scan(len, limits).map_err(|_| WriteError::Limit { what: HASH_WORDS, max: limits.max_write_bytes })?;
        let mut hasher = std::hash::DefaultHasher::new();
        hasher.write(bytes);
        let key = (len, hasher.finish());
        let mut candidates = [None; BUCKET_MAX];
        if let Some(list) = self.by_content.get(&key).filter(|_| !own) {
            for (slot, &at) in candidates.iter_mut().zip(list) {
                *slot = Some(at);
            }
        }
        for at in candidates.into_iter().flatten() {
            // The comparison is charged to the copies, and not to the scan the hash was: a picture found equal is an entry not made, which would have cost its length in copies,
            // so a picture shown by many frames costs a hash for each and a copy it saves for each, and is saved where different pictures of the same total are.
            work.charge_copy(len, limits).map_err(|_| WriteError::Limit { what: COMPARE_WORDS, max: limits.max_write_bytes })?;
            if self.entries.get(at).is_some_and(|e| e.bytes == *bytes) {
                // This `Arc` is held from now on, so that its address is no other picture's (an `Arc` that is dropped may have its place given to another).
                self.aliases.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the pictures a save adds", max: at as u64 })?;
                self.aliases.push(Arc::clone(bytes));
                self.by_address.insert(address, at);
                return self.name_at(at);
            }
        }
        // A new entry: what the package can hold, and what the save will hold of it.
        if self.parts_left == 0 {
            return Err(WriteError::Limit { what: "entries a package may hold", max: limits.container.max_parts as u64 });
        }
        if self.rows_left == 0 {
            return Err(WriteError::Limit { what: "rows of a manifest", max: limits.max_manifest_entries as u64 });
        }
        self.bytes_left = self
            .bytes_left
            .checked_sub(len as u64)
            .ok_or(WriteError::Limit { what: "bytes in a package (uncompressed)", max: limits.container.max_package_bytes })?;
        // The deflated copy and the archive put together beside the model's own bytes: held before either is made.
        work.hold((len as u64).saturating_mul(2), "bytes of memory a save holds for the pictures it adds to a package")?;
        let name = match wanted {
            Some(wanted) if self.taken.insert(wanted.to_ascii_lowercase()) => wanted.to_owned(),
            _ => self.fresh_name(ty, work),
        };
        self.parts_left -= 1;
        self.rows_left -= 1;
        let at = self.entries.len();
        self.entries.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the pictures a save adds", max: at as u64 })?;
        self.entries.push(NewPicture { name, bytes: Arc::clone(bytes), media: Arc::from(ty.media), back: false });
        self.by_address.entry(address).or_insert(at);
        let list = self.by_content.entry(key).or_default();
        if list.len() < BUCKET_MAX {
            list.push(at);
        }
        self.name_at(at)
    }

    fn name_at(&self, at: usize) -> Result<&str, WriteError> {
        self.entries.get(at).map(|e| e.name.as_str()).ok_or(WriteError::Mismatch("a picture the book names is not in it"))
    }

    /// The least name `Pictures/image<n>.<ext>` from the cursor up that nothing takes; the cursor moves past it. Each name tried is a look in a set
    /// and a step. **The name is the writer's own and never the model's**: no entry of the package, no row of its manifest and no `href` of the part
    /// being written has it, whatever the case (R7 matches exactly, but a file system that does not would write two entries as one). The cursor only
    /// moves on, so each name is tried once over the save. [`diacraft_doc::Media::part`] is never the name: it is the one the picture had in the file
    /// it was read from, and a VSDX package names its pictures under a folder of its own format.
    fn fresh_name(&mut self, ty: PictureType<'_>, work: &mut WriteWork) -> String {
        loop {
            let name = format!("Pictures/image{}.{}", self.cursor, ty.ext);
            self.cursor = self.cursor.saturating_add(1);
            work.manifest_probes = work.manifest_probes.saturating_add(1);
            if self.taken.insert(name.to_ascii_lowercase()) {
                return name;
            }
        }
    }

    /// The pictures to add, in the order they were first written.
    pub(crate) fn finish(self) -> Vec<NewPicture> {
        self.entries
    }
}

// ---- a flipped picture (the bullet on flips, item 3) ---------------------------------------------------------------
//
// **The one place of the choice of how a flipped picture is written** (the owner's choice, pending): its own style mirrors it horizontally, and a vertical flip is that mirror and a half turn more.
// LibreOffice draws only `style:mirror="horizontal"` (measured on 26.8.3.1).

/// How a picture with the page flips `flips` (`FlipX`, `FlipY`) is written: whether its own style says `style:mirror="horizontal"`, and whether its frame is turned a half turn more.
pub(crate) fn mirrored_and_half_turned((flip_x, flip_y): (bool, bool)) -> (bool, bool) {
    (flip_x != flip_y, flip_y)
}

/// The turn the frame of a picture is written with, `angle` being its turn on the page.
pub(crate) fn written_turn(angle: f64, flips: (bool, bool)) -> f64 {
    wrap_turn(if mirrored_and_half_turned(flips).1 { angle + std::f64::consts::PI } else { angle })
}

/// What a read of the file gives of such a picture, in the axes of the frame round it (`parent`, its pose on the page; the page's own for a shape at the top): its turn and its flips.
pub(crate) fn reading(angle: f64, flips: (bool, bool), parent: PageTurn) -> (f64, (bool, bool)) {
    let (mirror, _) = mirrored_and_half_turned(flips);
    let handed = parent.flips.0 * parent.flips.1;
    let (group_x, group_y) = parent.mirrors();
    (wrap_turn(handed * (written_turn(angle, flips) - parent.angle)), (mirror != group_x, group_y))
}

/// What a read of the file gives, in the axes of the frame round it (`parent`, its pose on the page), of a shape whose element says the turn `turn` of the page and no flips: the turn and the flips that
/// DiaCraft's data has to say otherwise.
pub(crate) fn reading_unflipped(turn: f64, parent: PageTurn) -> (f64, (bool, bool)) {
    (wrap_turn(parent.flips.0 * parent.flips.1 * (turn - parent.angle)), parent.mirrors())
}

/// **The turn and flips a read gives such a picture and the model lacks**, for a member of a turned or flipped group: each is carried at 0. DiaCraft's data says a member's turn and flips as the
/// page shows them, so a cell said to be gone would be the page's 0, which in a flipped group is a flip of the member's own.
pub(crate) fn unsaid_by_the_model(sheet: &Sheet, (turn, flips): (f64, (bool, bool))) -> Vec<(&'static str, Cell)> {
    [("Angle", turn != 0.0, cells::angle(0.0)), ("FlipX", flips.0, cells::plain(0.0)), ("FlipY", flips.1, cells::plain(0.0))]
        .into_iter()
        .filter(|(name, read, _)| *read && sheet.cell(name).is_none())
        .map(|(name, _, zero)| (name, zero))
        .collect()
}

/// The new shape `n` with those cells, from which the data of a member of a turned or flipped group is made: `None` for any other shape, and for one whose sheet lacks none.
pub(crate) fn with_unsaid_cells(n: &NewShape, read: (f64, (bool, bool))) -> Option<NewShape> {
    let shape = &n.shape;
    let unsaid = if n.outer_turn == PageTurn::NONE { Vec::new() } else { unsaid_by_the_model(&shape.sheet, read) };
    if unsaid.is_empty() {
        return None;
    }
    let mut copy = Shape::clone(shape);
    let sheet = Arc::make_mut(&mut copy.sheet);
    for (name, zero) in unsaid {
        sheet.set_cell(&CellAddr::direct(name), zero).ok()?;
    }
    Some(NewShape { shape: Arc::new(copy), ..n.clone() })
}

/// What the style says of the mirror of a picture whose page flips are `flips`: `style:mirror="horizontal"` or none; `None` when the style keeps what it holds, which is the case of a
/// picture with no flip whose style says none (`held` says whether the style the file had mirrors it).
pub(crate) fn mirror_op(flips: (bool, bool), held: bool) -> Option<Op> {
    let val = if mirrored_and_half_turned(flips).0 {
        Val::Text("horizontal".to_owned())
    } else if flips != (false, false) || held {
        Val::Remove
    } else {
        return None;
    };
    Some(Op { prop: GRAPHIC, ns: Ns::Style, local: "mirror", val })
}

/// What an index of the package's entries by name costs the save's memory: each name's bytes and the table's slot, rounded up.
pub(crate) fn index_cost<'a>(names: impl Iterator<Item = &'a str>) -> u64 {
    names.fold(0u64, |sum, name| sum.saturating_add(name.len() as u64 + NAME_BYTES))
}

/// The type of a picture by its first bytes, as the reader judges it: never by a name or a type a model says. `None` for a format the reader
/// does not hold. SVG and WebP are written with a PNG replacement.
pub(crate) fn picture_type(bytes: &[u8]) -> Option<PictureType<'static>> {
    crate::package::picturetype::held_kind(bytes).map(|kind| PictureType { media: kind.media, ext: kind.ext })
}

/// The type a new picture is written as: [`picture_type`], or an SVG by its given type when its bytes are XML text (an SVG whose root is not
/// `svg`, V116, which is carried with a placeholder replacement).
pub(crate) fn media_type_of(media: &Media) -> Option<PictureType<'static>> {
    crate::package::picturetype::media_kind(media).map(|kind| PictureType { media: kind.media, ext: kind.ext })
}

/// The type `media` is written as: [`media_type_of`], or, for bytes in no format DiaCraft draws (LibreOffice's own metafiles are such), the media type and the extension its own file gave it.
/// A StarView metafile to which no file gave a type, as one that came through a `.vsdx` file, has the type that its bytes say.
pub(crate) fn written_type(media: &Media) -> PictureType<'_> {
    media_type_of(media).unwrap_or_else(|| {
        let said = &*media.content_type;
        // (`application/octet-stream` says that no type is known.)
        let of_a_type =
            said != UNKNOWN_TYPE && said.contains('/') && said.len() <= MOST_OF_A_TYPE && !said.chars().any(char::is_control) && !has_bad_char(said);
        // (The name of a picture that a PNG stood for in another file is the PNG's.)
        let of_an_ending =
            |ext: &&str| (1..=8).contains(&ext.len()) && ext.bytes().all(|b| b.is_ascii_alphanumeric()) && !KINDS.iter().any(|kind| kind.ext == *ext);
        let ext = media.part.rsplit('/').next().and_then(|name| name.rsplit_once('.')).map(|(_, ext)| ext).filter(of_an_ending);
        // A StarView metafile of a flat drawing has no name to take the extension from.
        let is_svm = diacraft_metafile::sniff(&media.bytes) == Some(diacraft_metafile::Format::Svm);
        let (untyped, unnamed) = if is_svm { ("image/x-svm", "svm") } else { (UNKNOWN_TYPE, "bin") };
        PictureType { media: if of_a_type { said } else { untyped }, ext: ext.unwrap_or(unnamed) }
    })
}

/// Whether the picture link `href` is broken: a path in the package, and no entry of it is the one it names. What is not a path in the package is no broken link of the package's: an IRI
/// with a scheme (`http:`, `file:`, `mailto:`), a path from the root or out of the package (`/x`, `../x`), a place of the document (`#x`), and an empty href. A link to an object's
/// replacement picture (`ObjectReplacements/..`) is not counted either: LibreOffice opens a file whose replacement is missing (measured on 26.8.1.1, with the forms above). The href is
/// resolved as the reader resolves it (`package::href_entry`: percent-decoded and stripped of `./`, else as written), against the entries by name.
pub(crate) fn is_broken_link(href: &str, index: &std::collections::HashMap<String, usize>) -> bool {
    is_path_in_the_package(href) && crate::package::href_entry(href, index).is_none()
}

/// Whether the link `href` is a path in the package ([`is_broken_link`]'s first half): none of an IRI with a scheme, a path from the root or out of the package, a place of the document, an
/// empty href, or a link to an object's replacement picture.
fn is_path_in_the_package(href: &str) -> bool {
    let decoded = crate::package::percent_decode(href);
    let path = decoded.strip_prefix("./").unwrap_or(&decoded);
    let has_scheme = path.split_once(':').is_some_and(|(scheme, _)| {
        scheme.starts_with(|c: char| c.is_ascii_alphabetic()) && scheme.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'))
    });
    let out_of_the_package = path.is_empty()
        || path.starts_with(['/', '#'])
        || path == ".."
        || path.starts_with("../")
        || path.contains("/../")
        || href.is_empty()
        || has_scheme;
    !(out_of_the_package || path.starts_with("ObjectReplacements/"))
}

/// The link `href`, a path in the package that names no entry of it, as a link **out of the package**: `../` and the path, the way a program writes a link to a file beside the document in a
/// package. A flat drawing's relative link (`plan.svg`, `Pictures/p1.svg`) is a file beside the document; the same text in a package names an entry (ODF resolves an IRI with no `../` inside the
/// package), and one the package has not. `None` for a link that is no path in the package.
pub(crate) fn out_of_the_package(href: &str) -> Option<String> {
    is_path_in_the_package(href).then(|| format!("../{}", href.strip_prefix("./").unwrap_or(href)))
}

/// Adds the entries of `pictures` to the package's changes, before anything else that is new (the thumbnail follows them: the order), and gives the manifest's rows
/// for them. The bytes are the model's, shared: nothing is copied here.
pub(crate) fn put_in(pictures: &[NewPicture], changes: &mut Changes) -> Vec<(String, String)> {
    let mut rows = Vec::with_capacity(pictures.len());
    for p in pictures {
        if p.back {
            changes.back.push((p.name.clone(), Arc::clone(&p.bytes)));
        } else {
            changes.pictures.push((p.name.clone(), Arc::clone(&p.bytes), Method::Deflated));
        }
        rows.push((p.name.clone(), p.media.to_string()));
    }
    rows
}

/// Whether `bytes` are the package the save made, with each new picture in it: an entry of the name, as long as the bytes, and a row in the manifest that says
/// what it is. The directory and the manifest are read, nothing is inflated.
pub(crate) fn check_made(bytes: &[u8], pictures: &[NewPicture], limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    if pictures.is_empty() {
        return Ok(());
    }
    let made = crate::package::open(bytes, limits, &mut work.package).map_err(|e| made_error(&e, limits))?;
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let rows: HashMap<&str, Option<&str>> = made.manifest.entries.iter().map(|r| (r.full_path.as_str(), r.media_type.as_deref())).collect();
    let sizes: HashMap<&str, u64> = made.archive.entries().iter().filter(|e| !e.folder).map(|e| (e.name.as_str(), e.size)).collect();
    work.manifest_probes = work.manifest_probes.saturating_add((rows.len() + sizes.len()) as u64);
    for p in pictures {
        work.manifest_probes = work.manifest_probes.saturating_add(2);
        match sizes.get(p.name.as_str()) {
            Some(size) if *size == p.bytes.len() as u64 => {}
            Some(_) => return Err(failed("a new picture's entry holds another number of bytes than the picture")),
            None => return Err(failed("a new picture's entry is not in the package made")),
        }
        if rows.get(p.name.as_str()).copied().flatten() != Some(&*p.media) {
            return Err(failed("a new picture's entry has no manifest row that says what it is"));
        }
    }
    Ok(())
}

/// What the package a save made refused as, when it holds new pictures: the ratio is the picture's own fault and is said in words, a cap of the package that the book's count
/// could not see (the parts the save makes new beside the pictures: the grown `content.xml`, a thumbnail, a `meta.xml`) is a limit, and any other refusal is the save's.
pub(crate) fn made_error(e: &crate::OdgError, limits: &Limits) -> WriteError {
    match e.class() {
        "zip_ratio_exceeded" => WriteError::Unsupported(WORDS_RATIO),
        "package_too_large" => WriteError::Limit { what: "bytes in a package (uncompressed)", max: limits.container.max_package_bytes },
        "too_many_parts" => WriteError::Limit { what: "entries a package may hold", max: limits.container.max_parts as u64 },
        "too_many_manifest_entries" => WriteError::Limit { what: "rows of a manifest", max: limits.max_manifest_entries as u64 },
        _ => WriteError::unread(e, ""),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/elements/picture/tests.rs"]
mod tests;
