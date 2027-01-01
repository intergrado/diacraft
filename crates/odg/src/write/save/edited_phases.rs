//! The phases of an edited save: setting up the picture book, splicing the two parts, gathering the entries and metadata, assembling the package and checking the bytes.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_container::zip::Method;

use crate::index::{OriginalPackage, PageSource, ReadCost};
use crate::limits::Limits;
use crate::package::Opened;
use crate::write::bookkeeping::{angle_units, older_lines};
use crate::write::changes::compare::{Diff, PageDiff};
use crate::write::elements::shapes::picture_text::other_images::holds_another;
use crate::write::markup::scan::{Fam, PartKind};
use crate::write::save::made_file::MadeFile;
use crate::write::save::scanned_made::ScannedMade;
use crate::write::save::written::Saved;
use crate::write::splice::package::PackageChanges;
use crate::write::splice::package::archive::Changes;
use crate::write::splice::package::media::Retype;
use crate::write::splice::package::parts::Source;
use crate::write::{
    EditedTag, PartCtx, PartOut, SaveNote, Saving, WriteError, WriteOptions, WriteWork, Written, carry_entries, check_glue, check_made_kids,
    check_made_markers, check_made_styles, check_made_texts, check_pages, check_read_back, check_tier2, doomed_entries, elements::picture,
    fingerprint_of_made, new_index, orphaned_markers, package_changes, self_check,
};
use crate::write::{elements, model, splice, splice::styles::newstyles, splice::styles::tiles::put_tile_pictures};

/// The state of one edited save as its phases run.
struct Edited<'a, 'o, 'p> {
    opened: &'a mut Opened<'o>,
    original: &'a OriginalPackage<'p>,
    doc: &'a diacraft_doc::Document,
    diff: &'a Diff,
    options: &'a WriteOptions,
    version: Option<&'a str>,
    cost: ReadCost,
    retype: Option<Retype>,
    work: &'a mut WriteWork,
    notes: Vec<SaveNote>,
    changes: Changes,
    added: Vec<&'a PageDiff>,
    outs: Vec<(PartKind, PartOut)>,
    taken: Vec<(Fam, String)>,
    needs: BTreeSet<splice::styles::markers::Def>,
    orphans: BTreeSet<splice::styles::markers::Def>,
    book: Option<picture::PictureBook>,
    rows_gone: HashSet<String>,
    rows_new: Vec<(String, String)>,
    new_pictures: Vec<picture::NewPicture>,
    bytes: Vec<u8>,
}

/// A restatement of `styles.xml`: the part with what is added to it, or `None` where nothing is.
type Restate = fn(&[u8], &Limits, &mut WriteWork) -> Result<Option<Vec<u8>>, WriteError>;

impl<'a, 'o, 'p> Edited<'a, 'o, 'p> {
    /// Sets up the state of the save and builds the picture book when a new picture is written.
    fn setup(opened: &'a mut Opened<'o>, original: &'a OriginalPackage<'p>, saving: Saving<'a>, work: &'a mut WriteWork) -> Result<Self, WriteError> {
        let Saving { doc, diff, options, version, cost, retype, copies } = saving;
        let limits = &options.limits;
        let notes = copies;
        let changes = Changes { retype, ..Changes::default() };
        // (A background page the model added has no element among the pages: its master page is the plan's.)
        let added: Vec<&PageDiff> = diff.pages.iter().filter(|p| p.held_at.is_none() && matches!(p.source, PageSource::Page(_))).collect();
        // The new pictures of the save, named once over both parts (`picture.rs`); a save that makes none never builds the book.
        let of_masters = || diff.pages_plan.back.masters.iter().filter_map(|master| master.contents.as_ref());
        let new_shapes = || diff.pages.iter().chain(of_masters()).flat_map(|p| p.new.iter()).map(|n| &*n.shape);
        let mut wants_pictures = new_shapes().any(|shape| elements::shapes::is_new_picture(shape) || holds_another(shape));
        for page in &diff.pages {
            wants_pictures = wants_pictures || elements::tables::pictures::come_back(doc, page, work)?;
        }
        // A picture that is only linked to is no entry: its address is held against the names of the entries, and the parts are not looked through.
        let wants_names = wants_pictures || new_shapes().any(elements::shapes::picture_text::linked::shows_picture);
        let mut book = if wants_names { Some(picture::PictureBook::of(opened, limits, work)?) } else { None };
        // Every name either XML part already uses is reserved before any picture is named, whichever part the save changes (found in review).
        if let Some(book) = book.as_mut().filter(|_| wants_pictures) {
            let pictures = new_shapes().filter_map(|shape| shape.foreign.as_ref()?.picture.as_ref());
            book.reserve_for((doc, &mut *opened), pictures, limits, work)?;
            for (name, ..) in &diff.followed.add {
                book.reserve(name, work)?;
            }
        }
        Ok(Edited {
            opened,
            original,
            doc,
            diff,
            options,
            version,
            cost,
            retype,
            work,
            notes,
            changes,
            added,
            outs: Vec::new(),
            taken: Vec::new(),
            needs: BTreeSet::new(),
            orphans: BTreeSet::new(),
            book,
            rows_gone: HashSet::new(),
            rows_new: Vec::new(),
            new_pictures: Vec::new(),
            bytes: Vec::new(),
        })
    }

    /// Splices `content.xml` and `styles.xml`, recording the pages, styles and parts each part's splice changed.
    ///
    /// The pages of the file that changed go by part: a page the save adds has no element in the file, and is the splice of `content.xml`'s own (`structure::apply`).
    /// The pages whose size was edited, and the pages the model added, go into their master page and layout (the layout is in `styles.xml`, the page in
    /// `content.xml`). A page the model adds is a page of the structure: `any` holds for it. The markers of DiaCraft's name that a style of `content.xml` named before
    /// the save and none names after it are what `styles.xml` is asked to take them out of.
    fn splice_parts(&mut self) -> Result<(), WriteError> {
        let limits = &self.options.limits;
        let by_part = |kind: PartKind| -> Vec<&PageDiff> {
            self.diff
                .pages
                .iter()
                .filter(|p| {
                    p.any()
                        && p.held_at.is_some()
                        && matches!((kind, p.source), (PartKind::Content, PageSource::Page(_)) | (PartKind::Styles, PageSource::MasterPage(_)))
                })
                .collect()
        };
        let pages_plan = &self.diff.pages_plan;
        let plans = &pages_plan.plans;
        for (kind, name) in [(PartKind::Content, "content.xml"), (PartKind::Styles, "styles.xml")] {
            let pages = by_part(kind);
            let structural = kind == PartKind::Content && self.diff.structure.any();
            let masters_wanted = kind == PartKind::Content && !pages_plan.back.pages.is_empty();
            let styles_wanted = kind == PartKind::Styles
                && (!plans.is_empty()
                    || pages_plan.back.any()
                    || !self.needs.is_empty()
                    || !self.orphans.is_empty()
                    || !self.diff.styles.new.is_empty()
                    || !self.diff.styles.gone.is_empty()
                    || !self.diff.new_layers.is_empty()
                    || !self.diff.layer_flags.is_empty()
                    || self.diff.layer_edits.set_changes()
                    || !self.diff.followed.fills_gone.is_empty()
                    || !self.diff.followed.fills_new.is_empty());
            if pages.is_empty() && !structural && !styles_wanted && !masters_wanted {
                continue;
            }
            if kind == PartKind::Styles && !self.needs.is_empty() && self.opened.archive.position(name).is_none() {
                return Err(WriteError::Unsupported("a line end in a package with no styles.xml to put its marker in"));
            }
            if kind == PartKind::Styles
                && !(self.diff.styles.new.is_empty() && self.diff.styles.gone.is_empty())
                && self.opened.archive.position(name).is_none()
            {
                return Err(WriteError::Unsupported("a style sheet added or taken out in a package with no styles.xml to do it in"));
            }
            if kind == PartKind::Styles && !self.diff.new_layers.is_empty() && self.opened.archive.position(name).is_none() {
                return Err(WriteError::Unsupported("a new layer in a package with no styles.xml to declare it in"));
            }
            let ctx = PartCtx {
                followed: &self.diff.followed,
                plans: pages_plan,
                structure: &self.diff.structure,
                added: &self.added,
                doc: self.doc,
                taken: &self.taken,
                markers: &self.needs,
                orphans: &self.orphans,
                styles: &self.diff.styles,
                layers: &self.diff.new_layers,
                layer_flags: &self.diff.layer_flags,
                layer_set: &self.diff.layer_edits.set,
            };
            let (part, out) = crate::write::splice_part(crate::write::PartSplice {
                source: &mut Source::Package(&mut *self.opened),
                name,
                kind,
                pages: &pages,
                held: self.original.index,
                part_ctx: &ctx,
                pictures: self.book.as_mut(),
                limits,
                work: &mut *self.work,
                notes: &mut self.notes,
            })?;
            self.taken.extend(out.styles.iter().map(|s| (s.family, s.name.clone())));
            if kind == PartKind::Content {
                self.needs.clone_from(&out.markers);
                self.orphans = orphaned_markers(&part, &out.marker_refs, limits, &mut *self.work)?;
            }
            self.changes.replace.insert(name.to_owned(), part);
            self.outs.push((kind, out));
        }
        Ok(())
    }

    /// Gives each part that lacks the declaration of DiaCraft's prefix and that no splice reached the declaration: the first save that writes the file does, whatever that save is of.
    fn declare_own_prefix(&mut self) -> Result<(), WriteError> {
        for name in self.work.undeclared.clone() {
            if !self.changes.replace.contains_key(&name)
                && let Some(part) = Source::Package(&mut *self.opened).part(&name, &mut *self.work)?
            {
                self.changes.replace.insert(name, part.into_owned());
            }
        }
        Ok(())
    }

    /// States the defaults and units that the file's generator supplied before the save replaces it.
    fn keep_what_the_generator_said(&mut self) -> Result<(), WriteError> {
        if self.work.of_older_program {
            self.restate_styles(older_lines::state_no_wrap)?;
        }
        if self.work.fixed_unstated_letters {
            self.restate_default_text_colour()?;
        }
        if self.work.generator_writes_tenths {
            self.restate_styles(angle_units::spell_angles)?;
        }
        Ok(())
    }

    /// States the fixed default text colour, adding the styles part and its manifest row when missing.
    fn restate_default_text_colour(&mut self) -> Result<(), WriteError> {
        let name = "styles.xml";
        if self.opened.archive.position(name).is_some() {
            return self.restate_styles(older_lines::state_black_letters);
        }
        let bytes = older_lines::black_styles_part(self.version, &self.options.limits, &mut *self.work)?;
        self.changes.add.push((name.to_owned(), bytes, Method::Deflated));
        if self.opened.manifest.entry(name).is_none() {
            self.rows_new.push((name.to_owned(), "text/xml".to_owned()));
        }
        Ok(())
    }

    /// Puts `restate`'s answer for `styles.xml`, as the save has it so far, in the place of the part.
    fn restate_styles(&mut self, restate: Restate) -> Result<(), WriteError> {
        let (name, limits) = ("styles.xml", &self.options.limits);
        let stated = match self.changes.replace.get(name) {
            Some(part) => restate(part, limits, &mut *self.work)?,
            None => match Source::Package(&mut *self.opened).part(name, &mut *self.work)? {
                Some(part) => restate(&part, limits, &mut *self.work)?,
                None => None,
            },
        };
        if let Some(part) = stated {
            self.changes.replace.insert(name.to_owned(), part);
        }
        Ok(())
    }

    /// Gathers the entries and rows of the package the save changes, including pictures, the document file and carried entries.
    fn entries(&mut self) -> Result<(), WriteError> {
        let limits = &self.options.limits;
        let doomed = doomed_entries(&mut *self.opened, self.diff, (&self.outs, &self.changes.replace), limits, &mut *self.work)?;
        self.changes.remove.clone_from(&doomed.entries);
        self.rows_gone = doomed.rows.clone();
        let followed = &self.diff.followed;
        self.changes.remove.extend(followed.remove.iter().cloned());
        self.rows_gone.extend(followed.rows_gone.iter().cloned());
        // The entries of the new pictures and their rows come first among the new ones (the order: the pictures, then the thumbnail).
        self.new_pictures = self.book.take().map(picture::PictureBook::finish).unwrap_or_default();
        self.rows_new = picture::put_in(&self.new_pictures, &mut self.changes);
        for (name, bytes, media) in &self.diff.followed.add {
            self.changes.back.push((name.clone(), Arc::clone(bytes)));
            if self.opened.manifest.entry(name).is_none() {
                self.rows_new.push((name.clone(), media.clone()));
            }
        }
        self.rows_new.extend(self.diff.followed.rows_new.iter().cloned());
        // The pictures of the tiles the styles name: each one the package lacks, with its row (`tiles.rs`).
        put_tile_pictures(&*self.opened, &self.outs, &mut self.changes, &mut self.rows_new, &mut *self.work)?;
        match &self.diff.docfile {
            Some(crate::ext::docfile::Change::Write(bytes)) => {
                if self.opened.archive.position(crate::ext::docfile::PATH).is_some() {
                    self.changes.replace.insert(crate::ext::docfile::PATH.to_owned(), bytes.clone());
                } else {
                    self.changes.add.push((crate::ext::docfile::PATH.to_owned(), bytes.clone(), Method::Deflated));
                    self.rows_new.push((crate::ext::docfile::PATH.to_owned(), crate::ext::docfile::MEDIA_TYPE.to_owned()));
                }
            }
            Some(crate::ext::docfile::Change::Remove) => {
                self.changes.remove.insert(crate::ext::docfile::PATH.to_owned());
                self.rows_gone.insert(crate::ext::docfile::PATH.to_owned());
            }
            None => {}
        }
        // The entries of DiaCraft's own that the document file's items name, shared with the model and added before every other, and the manifest's row of their folder, which keeps them through a
        // save by another program.
        let carried = std::mem::take(&mut self.work.carried);
        let docfile_written = matches!(&self.diff.docfile, Some(crate::ext::docfile::Change::Write(_)));
        carry_entries(&mut *self.opened, &carried, docfile_written, &mut self.changes, &mut self.rows_new, &mut self.rows_gone, &mut *self.work)?;
        // **The folder's row is there whenever an entry of DiaCraft's is**: the document file alone is such an entry, and LibreOffice 26.8.2.2 dropped it on a save of a file whose manifest
        // listed it and not its folder (measured: a VSDX drawing of three texts saved as an `.odg`, whose data is the document file and no part), so the items on the document, its pages and its faces were
        // lost; with the folder's row every entry came through (probe rule R66).
        // (A save that leaves the document file as the file has it leaves the manifest as it is too.) **A save that takes the last of them out takes the folder's row out with it**: a row for a folder the
        // package does not have is one a reader warns of.
        let folder = crate::ext::items::FOLDER;
        if (docfile_written || !carried.is_empty())
            && self.opened.manifest.entry(folder).is_none()
            && !self.rows_new.iter().any(|(name, _)| name == folder)
        {
            self.rows_new.push((folder.to_owned(), crate::ext::items::FOLDER_MEDIA_TYPE.to_owned()));
        }
        let docfile_removed = matches!(&self.diff.docfile, Some(crate::ext::docfile::Change::Remove));
        if docfile_removed && carried.is_empty() && self.opened.manifest.entry(folder).is_some() {
            let left = self
                .opened
                .archive
                .entries()
                .iter()
                .any(|e| e.name.starts_with(folder) && e.name != folder && !self.changes.remove.contains(&e.name));
            if !left {
                self.rows_gone.insert(folder.to_owned());
            }
        }
        Ok(())
    }

    /// Writes the model's metadata into the package changes when the save changed it.
    fn metadata(&mut self) -> Result<(), WriteError> {
        if !self.diff.metadata {
            return Ok(());
        }
        let limits = &self.options.limits;
        if self.doc.parts.iter().any(|part| part.format == diacraft_doc::Format::Odf && part.name.trim_start_matches('/') == "meta.xml") {
            return Err(WriteError::Unsupported("opaque metadata cannot be replaced"));
        }
        let metadata = model::meta::write(self.doc, false, limits, &mut *self.work)?;
        if self.opened.archive.position("meta.xml").is_some() {
            self.changes.replace.insert("meta.xml".to_owned(), metadata);
        } else {
            self.changes.add.push(("meta.xml".to_owned(), metadata, Method::Deflated));
            if self.opened.manifest.entry("meta.xml").is_none() {
                self.rows_new.push(("meta.xml".to_owned(), "text/xml".to_owned()));
            }
        }
        Ok(())
    }

    /// Applies the package-level changes and assembles the package's bytes.
    fn package_changes(&mut self) -> Result<(), WriteError> {
        let limits = &self.options.limits;
        package_changes(PackageChanges {
            opened: &mut *self.opened,
            options: self.options,
            version: self.version,
            gone: &self.rows_gone,
            rows: std::mem::take(&mut self.rows_new),
            changes: &mut self.changes,
            notes: &mut self.notes,
            work: &mut *self.work,
        })?;
        if self.opened.signed {
            self.notes.push(SaveNote::SignatureStale);
        }
        self.bytes = splice::package::archive::assemble(&*self.opened, &self.changes, limits, &mut *self.work)?;
        Ok(())
    }

    /// Drops the parts that were written, which the package made has, and gives the memory of the edit back.
    fn let_go_of_the_edit(&mut self) {
        let changes = std::mem::take(&mut self.changes);
        let added = changes.add.iter().map(|(name, bytes, _)| (name, bytes.len()));
        let parts = changes.replace.iter().map(|(name, bytes)| (name, bytes.len())).chain(added);
        let written = parts.filter(|(name, _)| name.ends_with(".xml")).fold(0u64, |sum, (_, len)| sum.saturating_add(len as u64));
        self.work.let_go_of_the_edit(written, planned_shapes(self.diff));
    }

    /// Makes the new index, reads back the bytes made and holds every check of them, returning the save's bytes, index and notes.
    fn checks(&mut self) -> Saved {
        let limits = &self.options.limits;
        let bytes = std::mem::take(&mut self.bytes);
        // The pictures are looked at first: the package made is opened here for the first time, and a cap it passes because of them is told in their words (a save that asks
        // for a kind opens it again below, and would say any refusal as a fault of its own).
        picture::check_made(&bytes, &self.new_pictures, limits, &mut *self.work)?;
        if let Some(retype) = self.retype {
            splice::package::media::check_made(&bytes, retype, limits, &mut *self.work)?;
        }
        let made_fingerprint = fingerprint_of_made(&bytes, limits, &mut *self.work)?;
        let mut index = new_index(
            self.original.index,
            &self.outs,
            self.cost,
            (self.doc, self.diff),
            (made_fingerprint, &self.work.group_glue, &self.work.given, &self.work.from_master),
        )
        .with_kept_glue(Arc::clone(&self.work.kept_glue));
        self.let_go_of_the_edit();
        let pages_plan = &self.diff.pages_plan;
        let stamped = splice::shapes::member_places::stamp(&bytes, false, self.doc, &index, &self.outs, limits, &mut *self.work)?;
        // First among the notes, but for the one on the outlines, which goes before it.
        if stamped.left_out {
            self.notes.insert(0, SaveNote::MemberPlacesNotRecorded);
        }
        // A drawing saved from the model alone has no memory of a file's model for a read of what it made: where none was left for the members' positions, none is for this.
        let unread = stamped.left_out && self.work.model_path;
        let bytes = if let Some(stamped) = stamped.bytes {
            let fingerprint = fingerprint_of_made(&stamped, limits, &mut *self.work)?;
            index = index.with_fingerprint(fingerprint);
            stamped
        } else {
            bytes
        };
        let mut scanned = ScannedMade::of(&bytes, false, &self.outs, pages_plan, limits, &mut *self.work)?;
        check_pages(&mut scanned, pages_plan, limits, &mut *self.work)?;

        let mut tags: Vec<EditedTag> = Vec::new();
        let held: usize = self.outs.iter().map(|(_, out)| out.edited.len()).sum();
        tags.try_reserve_exact(held).map_err(|_| WriteError::Limit { what: "memory for the attributes written", max: held as u64 })?;
        for (_, out) in self.outs.iter_mut() {
            tags.append(&mut out.edited);
        }
        tags.sort_unstable_by_key(EditedTag::key);
        self_check(&mut scanned, &index, &tags, limits, &mut *self.work)?;
        check_made_styles(&mut scanned, &self.outs, limits, &mut *self.work)?;
        check_made_texts(&mut scanned, &self.outs, &mut *self.work)?;
        check_made_kids(&mut scanned, &self.outs, limits, &mut *self.work)?;
        // The checks that read the file have the memory that the scans took.
        drop(scanned);
        let mut made = MadeFile::of(&bytes);
        check_read_back(&mut made, &self.outs, limits, &mut *self.work)?;
        check_tier2(&mut made, if unread { &[] } else { &self.outs }, limits, &mut *self.work)?;
        check_glue(&mut made, &self.outs, limits, &mut *self.work)?;
        newstyles::check(
            &mut made,
            self.doc,
            &newstyles::Expect { plan: Some(&self.diff.styles), links: newstyles::links_written(self.diff) },
            &index,
            limits,
            &mut *self.work,
        )?;
        made.leave_formats(self.doc, &mut *self.work);
        drop(made);
        check_made_markers(&bytes, false, &self.outs, limits, &mut *self.work)?;
        self.work.end_the_reads();
        self.work.said_once.put(&mut self.notes, self.doc);
        Ok(Written::boxed(bytes, index, std::mem::take(&mut self.notes), true, self.work))
    }
}

/// How many shapes a save writes something of: those that changed and those that are new, the members of a new group among them.
pub(in crate::write) fn planned_shapes(diff: &Diff) -> u64 {
    diff.pages.iter().fold(0u64, |sum, page| sum.saturating_add((page.shapes.len() as u64).saturating_add(page.new.len() as u64)))
}

/// An edited save: the phases run in order, from the picture book to the checks of the bytes made.
pub(in crate::write) fn run<'a, 'o, 'p>(
    opened: &'a mut Opened<'o>,
    original: &'a OriginalPackage<'p>,
    saving: Saving<'a>,
    work: &'a mut WriteWork,
) -> Saved {
    let mut edited = Edited::setup(opened, original, saving, work)?;
    edited.splice_parts()?;
    edited.declare_own_prefix()?;
    edited.entries()?;
    edited.keep_what_the_generator_said()?;
    edited.metadata()?;
    edited.package_changes()?;
    edited.checks()
}
