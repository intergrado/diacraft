//! Stamp the position the native ODF markup actually emitted, after groups, retained transforms and length units have been written.
//! **The formatting of the words of a drawing written from the model alone is stamped by the same read and the same edit** (`diacraft:fp-format`): it too can be told only from the file made, and the
//! model writer's second pass for it alone would double what the save takes. The file is the one that the second pass writes, byte for byte: where one text cannot be stamped so, none is, and that pass is
//! made.
//! An original package saved without an edit never reaches this pass.
//!
//! **The positions are read from the file just made, where the memory left holds that read.** Where it does not, the save goes on without it: the members it would have measured have no record, not
//! even the one an earlier save wrote ([`forget`]), and the save says so ([`crate::SaveNote::MemberPlacesNotRecorded`]).
mod forget;
mod mark;
mod stamped;

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::Document;

use super::super::super::elements::tables::Room;
use super::super::super::markup::scan::{Ask, Fam, PartKind, Scan, Scopes, StyleDef, scan_part_asking};
use super::super::super::{
    Changes, Limits, PartOut, ShapeIndex, Source, WriteError, WriteWork, shapes_by_id, splice::package::archive, styling::styles,
};
use super::super::Splicer;
use super::super::attrs::TagEdit;
use crate::ext::member_positions::{AXES, Positions, any_formula, controlled};
use crate::index::{ITEM_BYTES, PageSource, TREE_ALONE_BYTES};
use crate::package::Opened;
use crate::read::values::names::Ns;
use crate::read::{Outputs, WordsOutput};
use crate::write::save::budget;
use crate::write::save::counted_read::count_made;
use crate::{LimitKind, OdgError};
use forget::forget;
use mark::Mark;
use stamped::Stamped;

/// A writer request names the emitted element as well as the style. A style carrying an ID can have one legitimate owner on each of several pages.
struct Owner {
    source: PageSource,
    ordinal: u32,
    mark: Mark,
}

#[derive(Default)]
struct Copies {
    names: Vec<String>,
    held: u64,
    /// The shapes whose words were stamped as a second pass stamps them.
    words: usize,
}

type Styles = HashMap<Arc<str>, Vec<Owner>>;

type Members = HashSet<(PageSource, u32)>;

/// What a refusal of the read of the member positions says of the save. `None` for a cap that the memory left lowered: the read does not fit it, which is no fault of the file. The reader's own cap of
/// items refuses as a limit of the save: the file made is one no read takes, and the save is written again with fewer outlines ([`crate::write::save::budget`]).
fn refusal(e: OdgError, lowered: &Limits, limits: &Limits) -> Option<WriteError> {
    match e {
        e if budget::is_a_lowered_cap(&e, lowered, limits) => None,
        OdgError::Limit { kind: LimitKind::Items, max } => Some(WriteError::Limit { what: LimitKind::Items.what(), max }),
        other => Some(WriteError::Original(other)),
    }
}

/// The members whose positions the save writes: those with a formula carried, and those of an edited group, by part and ordinal.
fn selected_members(outs: &[(PartKind, PartOut)], index: &ShapeIndex, work: &mut WriteWork) -> Result<(Members, Members), WriteError> {
    let mut fresh = HashSet::new();
    for (_, out) in outs {
        work.charge_steps(out.tier2.len())?;
        for (page, ord, carried) in &out.tier2 {
            if any_formula(&carried.cells)
                && let Some(info) = index.page(*page)
            {
                fresh.insert((info.source, *ord));
            }
        }
    }
    let mut selected = fresh.clone();
    work.charge_steps(work.member_group_edits.len())?;
    for (page, group) in std::mem::take(&mut work.member_group_edits) {
        if let Some(info) = index.page(page)
            && let Some(ord) = info.ordinal(group)
        {
            selected.insert((info.source, ord));
        }
    }
    Ok((fresh, selected))
}

/// The shapes whose data has no fingerprint of the formatting of their words, where the model writer's second pass would write one ([`WriteWork::texts_unstamped`]). None in that pass, and none in a save
/// into a file, whose second pass may write another style than the first.
fn unstamped_words(doc: &Document, index: &ShapeIndex, work: &mut WriteWork) -> Result<Members, WriteError> {
    let mut words = Members::new();
    if !work.formats.is_empty() || crate::fault::words_have_a_pass() {
        return Ok(words);
    }
    work.charge_steps(work.texts_unstamped.len().saturating_add(doc.pages.len()))?;
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(info) = index.page(at) else { continue };
        let ids = work.texts_unstamped.range((page.id, 0)..=(page.id, u32::MAX)).map(|(_, id)| *id);
        words.extend(ids.filter_map(|id| info.ordinal(id)).map(|ordinal| (info.source, ordinal)));
    }
    Ok(words)
}

/// The bytes a read of the file holds beside the nodes of its tree and its model, at the sizes the package states: every file and every part whole, since a read inflates every picture the drawing
/// names, and every file it keeps, before it looks at its media budget; the text of the parts again, which the tree holds; and the pictures written in the parts themselves, decoded (three bytes
/// for four characters), but in the `without` bytes of parts that this save wrote with none ([`WriteWork::without_pictures`]). A flat drawing is one part.
fn inflated(bytes: &[u8], package: Option<&Opened<'_>>, without: u64) -> u64 {
    let (parts, files) = package.map_or((bytes.len() as u64, 0), |opened| {
        let all = opened.archive.entries().iter().filter(|e| !e.folder).fold(0u64, |sum, e| sum.saturating_add(e.size));
        let files = opened.media_inflated();
        (all.saturating_sub(files), files)
    });
    files.saturating_add(parts.saturating_mul(2)).saturating_add(parts.saturating_sub(without) / 4 * 3)
}

/// The member positions, and the formatting of the words of the shapes `worded`, read back from `bytes` within what is left of the save's memory, shared by what the read holds
/// ([`budget::read_limits`]); `None` where that does not hold the read. Of the memory held for the stamping, `buffers` are for the parts it copies: the read has ended when they are made, and what it
/// inflates takes their place until then.
fn measure_members(
    bytes: &[u8],
    package: Option<&Opened<'_>>,
    buffers: u64,
    (selected, worded): (Members, &Members),
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Option<Outputs>, WriteError> {
    // The file itself is held beside the read of it.
    let (held, room) = (inflated(bytes, package, work.without_pictures), work.memory_room.saturating_add(buffers).saturating_sub(bytes.len() as u64));
    // Memory that does not hold what the read inflates refuses it before it starts.
    let Some(read_limits) = budget::read_limits(held, room, limits) else { return Ok(None) };
    // The read lets go of the shapes, so it may take more than it may hold at once: as much as an open of the file takes.
    let read_limits = Limits { max_items: limits.max_items, ..read_limits };
    work.charge_scan(bytes.len(), limits)?;
    work.read_back_bytes = work.read_back_bytes.saturating_add(bytes.len() as u64);
    work.member_reads = work.member_reads.saturating_add(1);
    let (measured, read) = crate::read::member_outputs(bytes, &read_limits, selected, worded);
    count_made(&read, measured.is_ok(), work);
    let cost = read.cost();
    let beside_the_shapes = cost.items.saturating_sub(cost.shape_items).saturating_add(cost.largest_shape_items).saturating_mul(ITEM_BYTES);
    work.note_held(room, held.saturating_add(cost.tree_nodes.saturating_mul(TREE_ALONE_BYTES)).saturating_add(beside_the_shapes).min(room));
    work.note_check(&cost);
    work.reread_inflated = work.reread_inflated.saturating_add(read.package.inflated);
    measured.map_or_else(|e| refusal(e, &read_limits, limits).map_or(Ok(None), Err), |outputs| Ok(Some(outputs)))
}

/// Whether the file of `bytes` surely reads again though the read that measures the members' positions, the last that could tell, was not made. The file a save goes into is the one it was, whose
/// read was counted, with what the drawing has grown by: no check of the file made tells more, since one that the memory does not hold is left out. Of any other file the items are counted from the
/// drawing ([`budget::surely_fits`]), its rectangles left out; one whose rectangles were measured has only the outlines that fit beside what a read took of the rest of it
/// ([`budget::past_the_room`]).
fn reads_again(bytes: &[u8], doc: &Document, index: &ShapeIndex, outs: &[(PartKind, PartOut)], limits: &Limits, work: &WriteWork) -> bool {
    let carried = outs.iter().any(|(_, out)| !out.tier2.is_empty());
    if work.model_path || (carried && bytes.len() > super::super::super::MOST_READ_BACK) {
        if work.outline_reads > 0 {
            return true;
        }
        let outlines: Vec<_> =
            budget::polylines_to_read(doc, crate::Form::of(bytes)).into_iter().filter(|s| !work.outline_over.contains(&(s.0, s.1))).collect();
        return budget::surely_fits(doc, &outlines, limits);
    }
    index.read_cost().items <= limits.max_items.saturating_sub(limits.max_items / 64) as u64
}

/// Puts `owner` among those of the style `style` of the part in the place `slot`.
fn own(styles: &mut [Styles; 2], (slot, style): (usize, &Arc<str>), owner: Owner, limits: &Limits) -> Result<(), WriteError> {
    let Some(part) = styles.get_mut(slot) else { return Ok(()) };
    let owners = part.entry(Arc::clone(style)).or_default();
    // Most styles have one owner. Only a shared style needs a growing list.
    let room = if owners.is_empty() { owners.try_reserve_exact(1) } else { owners.try_reserve(1) };
    room.map_err(|_| super::super::super::too_much_memory(limits))?;
    owners.push(owner);
    Ok(())
}

/// The records of what was read of the file, `read`, by the part and the style that names them: of a package's two parts, or of the one of a `flat` document. The members in `fresh` carry data this save
/// wrote. A member whose words are stamped too has one mark for both.
fn patches(
    read: &Outputs,
    fresh: &Members,
    flat: bool,
    (doc, index): (&Document, &ShapeIndex),
    work: &mut WriteWork,
    limits: &Limits,
) -> Result<[Styles; 2], WriteError> {
    let mut styles = [Styles::new(), Styles::new()];
    let mut by_page = HashMap::new();
    let mut formats: HashMap<(PageSource, u32), &WordsOutput> = read.words.iter().map(|words| ((words.source, words.ordinal), words)).collect();
    work.charge_steps(read.places.len().saturating_add(read.words.len().saturating_mul(2)))?;
    for member in &read.places {
        by_page.entry(member.source).or_insert_with(Vec::new).push(member);
    }
    for (at, page) in doc.pages.iter().enumerate() {
        work.charge_steps(1)?;
        let Some(info) = index.page(at) else { continue };
        let Some(members) = by_page.remove(&info.source) else { continue };
        let ordinals = info.ordinal_map();
        work.charge_steps(ordinals.len().saturating_add(members.len().saturating_mul(AXES.len())))?;
        let ids: HashMap<_, _> = ordinals.iter().map(|(id, ord)| (*ord, *id)).collect();
        let owners = shapes_by_id(page, ids.len(), work, limits)?;
        for m in members {
            let Some(owner) = ids.get(&m.ordinal).and_then(|id| owners.get(id)) else { continue };
            let rewritten = fresh.contains(&(m.source, m.ordinal));
            let mut pos = if rewritten { Positions::default() } else { m.written.unwrap_or_default() };
            for ((axis, old), now) in AXES.into_iter().zip(&mut pos.0).zip(m.actual.0) {
                if (rewritten || old.is_some()) && controlled(&owner.sheet.cells, axis) {
                    *old = now;
                }
            }
            let places = Some(pos).filter(|pos| pos.any() && Some(*pos) != m.written);
            let words = formats.remove(&(m.source, m.ordinal)).map(|words| words.format);
            if places.is_some() || words.is_some() {
                let owner = Owner { source: m.source, ordinal: m.ordinal, mark: Mark { places, words } };
                own(&mut styles, (usize::from(!flat && m.styles_part), &m.style), owner, limits)?;
            }
        }
    }
    // The shapes that are no members, in the order of the file. (The style that a save writes the data of a shape on is in the part that the shape is in.)
    for words in read.words.iter().filter(|words| formats.contains_key(&(words.source, words.ordinal))) {
        let slot = usize::from(!flat && matches!(words.source, PageSource::MasterPage(_)));
        let mark = Mark { places: None, words: Some(words.format) };
        own(&mut styles, (slot, &words.style), Owner { source: words.source, ordinal: words.ordinal, mark }, limits)?;
    }
    Ok(styles)
}

/// A byte-preserving copy of this automatic style, changing only its name and its records. It will be inserted beside its original, in the same namespace scope.
fn marked_copy(
    bytes: &[u8],
    def: &StyleDef,
    scopes: &mut Scopes,
    (name, mark): (&str, &Mark),
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<String, WriteError> {
    let source = bytes.get(def.lead..def.end).ok_or(WriteError::Mismatch("a member style outside its part"))?;
    let props = def.props.first().copied().flatten().ok_or(WriteError::Mismatch("a member style without graphic properties"))?;
    let local = |(a, b): (usize, usize)| (a.saturating_sub(def.lead), b.saturating_sub(def.lead));
    let mut copy = Splicer::new(source);
    let (a, b) = local(def.name_value);
    let quote = a.checked_sub(1).and_then(|at| source.get(at)).copied().ok_or(WriteError::Mismatch("a member style name without a quote"))?;
    work.charge_attribute(limits)?;
    copy.replace(a, b, super::super::escape_value(name, quote));
    mark.put((source, local(props.open), props.scope), scopes, &mut copy, limits, work)?;
    String::from_utf8(copy.apply(work, limits)?).map_err(|_| WriteError::Mismatch("a member style that is not text"))
}

/// Point exactly this owner at its private copy. Other pages can use the same ID and the same original style.
fn redirect(
    bytes: &[u8],
    scan: &mut Scan,
    owner: &Owner,
    original: &str,
    name: &str,
    splice: &mut Splicer<'_>,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    let (PageSource::Page(page) | PageSource::MasterPage(page)) = owner.source;
    let shape = scan.pages.get(page).and_then(|p| p.shape(owner.ordinal)).ok_or(WriteError::Mismatch("a member missing from its output page"))?;
    let tag = TagEdit::new(bytes, shape.open, shape.scope, work)?;
    let at = tag
        .find(&mut scan.scopes, Ns::Draw, "style-name", work)
        .filter(|at| tag.read_text(*at) == original)
        .ok_or(WriteError::Mismatch("a member no longer names the style being copied"))?;
    tag.set(splice, at, name)
}

/// The names of the graphic styles this part defines more than once and the save changes.
fn duplicate_styles(defs: &[StyleDef], styles: &Styles, work: &mut WriteWork) -> Result<HashSet<String>, WriteError> {
    let mut duplicates = HashSet::new();
    let mut seen = HashSet::new();
    work.charge_steps(defs.len().saturating_mul(2))?;
    for def in defs {
        if def.family == Fam::Graphic && styles.contains_key(def.name.as_str()) && !seen.insert(def.name.as_str()) {
            duplicates.insert(def.name.clone());
        }
    }
    Ok(duplicates)
}

/// Stamps the styles of `book` with the records of their owners, copying a style whose references want different ones.
fn stamp_definitions(
    (bytes, flat): (&[u8], bool),
    styles: &Styles,
    book: &mut styles::StyleBook,
    duplicates: &HashSet<String>,
    (scan, splice): (&mut Scan, &mut Splicer<'_>),
    added: &mut Copies,
    (work, limits): (&mut WriteWork, &Limits),
) -> Result<(), WriteError> {
    let mut masters = None;
    // The copies of this part's styles are counted against the most one part holds.
    let mut room = Room::of(limits);
    for (i, def) in book.defs.iter().enumerate() {
        let Some(owners) = styles.get(def.name.as_str()) else { continue };
        let Some(first) = owners.first() else { continue };
        if def.family != Fam::Graphic || duplicates.contains(def.name.as_str()) {
            continue;
        }
        let Some(props) = def.props.first().copied().flatten() else { continue };
        work.charge_steps(owners.len())?;
        // The original stays in use. If all references are being rewritten it serves the first cohort; otherwise it keeps its previous data.
        let all = usize::try_from(book.live_refs(i)).ok() == Some(owners.len());
        if all {
            first.mark.put((bytes, props.open, props.scope), &mut scan.scopes, splice, limits, work)?;
        }
        // (A second pass gives shapes of one style and another formatting two styles, and so does it a shape beside one with no words to stamp.)
        if all && owners.iter().all(|owner| owner.mark.words.is_some() && owner.mark.words == first.mark.words) {
            added.words = added.words.saturating_add(owners.len());
        }
        let mut copies = HashMap::new();
        let mut items = None;
        for owner in owners {
            if all && owner.mark == first.mark {
                continue;
            }
            let new = match copies.entry(owner.mark.key()) {
                std::collections::hash_map::Entry::Occupied(old) => old.into_mut(),
                std::collections::hash_map::Entry::Vacant(slot) => {
                    let count = match items {
                        Some(n) => n,
                        None => {
                            let n = styles::items_in_style(bytes, def, limits, work)?;
                            items = Some(n);
                            n
                        }
                    };
                    // The new attributes may also need a namespace declaration.
                    work.charge_tree_items(count.saturating_add(owner.mark.len()).saturating_add(1), limits)?;
                    let name = book.names.next(Fam::Graphic);
                    let source_len = def.end.saturating_sub(def.lead) as u64;
                    let what = "memory for copies of shared member styles";
                    work.hold(source_len, what)?;
                    let copy = marked_copy(bytes, def, &mut scan.scopes, (&name, &owner.mark), limits, work)?;
                    // The retained style, the growing part and the assembled package live beside the ordinary scratch for one part.
                    let held = source_len.max(copy.capacity() as u64).saturating_add((copy.len() as u64).saturating_mul(4));
                    work.hold(held - source_len, what)?;
                    added.held = added.held.saturating_add(held);
                    room.take_style_copy(copy.len(), work, limits)?;
                    splice.insert(def.end, copy);
                    added.names.push(name.clone());
                    slot.insert(name)
                }
            };
            let owner_scan = if flat && matches!(owner.source, PageSource::MasterPage(_)) {
                if masters.is_none() {
                    masters = Some(scan_part_asking(bytes, PartKind::Styles, &Ask::default(), limits, work)?);
                }
                masters.as_mut().ok_or(WriteError::Mismatch("a flat master page was not scanned"))?
            } else {
                &mut *scan
            };
            work.charge_attribute(limits)?;
            redirect(bytes, owner_scan, owner, &def.name, new, splice, work)?;
        }
    }
    Ok(())
}

/// Only a style whose every reference wants the same change can be updated in place. Otherwise keep the original for its other owners and point the
/// changed members at copies. Each distinct record reuses one copy. The style book counts references and allocates names by the same rules as a restyle.
fn stamp_part(
    source: &mut Source<'_, '_>,
    kind: PartKind,
    styles: &Styles,
    added: &mut Copies,
    work: &mut WriteWork,
    limits: &Limits,
) -> Result<Option<Vec<u8>>, WriteError> {
    let flat = source.is_flat();
    let (others, mut commons) = crate::write::save::splice_part_phases::other_part::other_names(source, kind, limits, work)?;
    let name = if kind == PartKind::Content { "content.xml" } else { "styles.xml" };
    let bytes = source.part(name, work)?.ok_or(WriteError::Mismatch("a member style's part is absent"))?;
    let mut scan = scan_part_asking(&bytes, kind, &Ask { styles: true, ..Ask::default() }, limits, work)?;
    commons.extend(scan.common_styles.iter().map(|d| d.name.clone()));
    let defs = std::mem::take(&mut scan.defs);
    let mut book = styles::StyleBook::build(&bytes, defs, None, (&others, &commons), limits, work)?;
    book.names.avoid(&added.names);
    let duplicates = duplicate_styles(&book.defs, styles, work)?;
    let mut splice = Splicer::new(&bytes);
    stamp_definitions((bytes.as_ref(), flat), styles, &mut book, &duplicates, (&mut scan, &mut splice), added, (work, limits))?;
    splice.apply_if_changed(work, limits)
}

/// The parts of the file of `bytes`, a package or a flat drawing of one part, that change by the records of what was `read`, each with its name.
fn stamped_parts(
    bytes: &[u8],
    package: Option<&mut Opened<'_>>,
    (read, fresh): (&Outputs, &Members),
    model: (&Document, &ShapeIndex),
    added: &mut Copies,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Vec<(&'static str, Vec<u8>)>, WriteError> {
    let [content, styles] = patches(read, fresh, package.is_none(), model, work, limits)?;
    let mut source = package.map_or(Source::Flat(bytes), Source::Package);
    let mut parts = Vec::new();
    for (kind, name, marks) in [(PartKind::Content, "content.xml", content), (PartKind::Styles, "styles.xml", styles)] {
        if !marks.is_empty()
            && let Some(stamped) = stamp_part(&mut source, kind, &marks, added, work, limits)?
        {
            parts.push((name, stamped));
        }
    }
    Ok(parts)
}

/// Stamps the file of `bytes`, a package or a `flat` drawing, which the save of `doc` made: see the module.
pub(in crate::write) fn stamp(
    bytes: &[u8],
    flat: bool,
    doc: &Document,
    index: &ShapeIndex,
    outs: &[(PartKind, PartOut)],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Stamped, WriteError> {
    work.words_stamped = false;
    if !work.member_positions {
        return Ok(Stamped::default());
    }
    let (fresh, selected) = selected_members(outs, index, work)?;
    if selected.is_empty() {
        return Ok(Stamped::default());
    }
    let worded = unstamped_words(doc, index, work)?;
    let mut package = if flat { None } else { Some(crate::package::open(bytes, limits, &mut work.package).map_err(WriteError::Original)?) };
    let beside = package
        .as_ref()
        .map_or_else(|| super::super::super::Beside::flat(bytes, index, 0), |opened| super::super::super::Beside::of(bytes, opened, index, 0));
    // Parts, the second archive, and transient lookup tables live beside the output being measured.
    // Each shape can have a measured output, an owner entry, a private style list and the two ID lookups.
    let per_shape = crate::read::cost::slot(
        size_of::<crate::read::MemberOutput>() + size_of::<WordsOutput>() + size_of::<Owner>() + size_of::<(Arc<str>, Vec<Owner>)>() + 128,
    );
    let buffers = beside.file.saturating_mul(2).saturating_add(beside.part.saturating_mul(5));
    let extra = buffers.saturating_add(beside.shapes.saturating_mul(per_shape as u64));
    let measured = if work.hold(extra, "memory for measuring group member positions").is_ok() {
        work.note_held(work.memory_room, 0);
        let measured = measure_members(bytes, package.as_ref(), buffers, (selected.clone(), &worded), limits, work)?;
        if measured.is_none() {
            work.release(extra);
        }
        measured
    } else {
        None
    };
    let Some(mut measured) = measured else {
        // **A second pass keeps the first file, which has the records**, and is refused as any that does not fit the memory left beside that file. So is a file that may not read again.
        if !work.formats.is_empty() || !reads_again(bytes, doc, index, outs, limits, work) {
            return Err(super::super::super::too_much_memory(limits));
        }
        return Ok(Stamped { bytes: forget(bytes, package.as_mut(), &selected, limits, work)?, left_out: true });
    };
    if measured.words.len() != worded.len() {
        measured.words.clear();
    }
    let mut added = Copies::default();
    let mut parts = stamped_parts(bytes, package.as_mut(), (&measured, &fresh), (doc, index), &mut added, limits, work)?;
    if added.words != measured.words.len() {
        // One of the words has a style that a second pass writes otherwise: none of them is stamped, and the file is the one that pass starts from.
        measured.words.clear();
        parts.clear();
        work.release(added.held);
        added = Copies::default();
        parts = stamped_parts(bytes, package.as_mut(), (&measured, &fresh), (doc, index), &mut added, limits, work)?;
    }
    let result = match package.as_mut() {
        None => parts.pop().map(|(_, part)| part),
        Some(_) if parts.is_empty() => None,
        Some(opened) => {
            let mut changes = Changes::default();
            changes.replace.extend(parts.into_iter().map(|(name, part)| (name.to_owned(), part)));
            Some(archive::assemble(opened, &changes, limits, work)?)
        }
    };
    work.release(extra.saturating_add(added.held));
    work.words_stamped = !measured.words.is_empty();
    Ok(Stamped { bytes: result, left_out: false })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/member_places/tests.rs"]
mod tests;
