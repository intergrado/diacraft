//! Saving a flat drawing, `.fodg`: one XML document with no package, so a save has no entries to copy,
//! no manifest and no thumbnail.
//!
//! An unedited save writes the bytes it was given, whatever they are. An edited save splices the document as the package writer splices
//! `content.xml` and then `styles.xml` ([`edited()`], [`super::super::super::splice_part`]), and a last pass writes what is no shape's or style's
//! ([`housekeeping`]). `office:version` is never written; a UTF-16 document is read, and an edit of it is refused in words.
//!
//! A pass scans the document once and copies it once, in the package writer's units ([`super::super::super::WriteWork`]): an edit of one shape of a
//! document of `n` bytes scans it about three times (the passes and the check of the bytes made) and copies it twice. A document past the bytes a
//! save may scan is refused as `write_limit`, with nothing written.

mod edited;
mod own_elements;
mod save;
mod text;
mod whole;

use std::borrow::Cow;

use diacraft_container::xml::is_name;
use diacraft_doc::{Document, RawElement, RawNode};

use super::super::super::bookkeeping::meta::{self, FlatMeta, FlatPlan};
use super::super::super::bookkeeping::{angle_units, older_lines};
use super::super::super::markup::scan::PartKind;
use super::super::super::{Saving, WriteError, WriteOptions, WriteWork, Written, new_index};
use super::super::{escape_value, has_bad_char};
use crate::ext::flat_document;
use crate::index::{Fingerprint, OriginalPackage};
use crate::limits::Limits;
use crate::package::flat::{self as shape, Claim, Head};
use crate::write::save::scanned_made::ScannedMade;
use crate::write::save::written::Saved;
use crate::{Form, Variant};
use own_elements::{Change, Places, Wrote};

/// The most bytes of DiaCraft's extension a save writes: it is cells in attribute values, and the reader's cap on one attribute is 1 MiB.
const MOST_EXTENSION_BYTES: usize = 16 * 1024 * 1024;

/// The deepest an element of the extension is written: the container's depth cap, which the reader refuses past.
const MOST_EXTENSION_DEPTH: usize = 200;

/// What the words of a refusal call the one part a flat document is.
const THE_DOCUMENT: &str = "the document";

/// The words of a refusal of a change of the master pages of a flat drawing's background pages.
const WORDS_FLAT_BACKGROUND: &str = "a change of a background page, or of a page that names one, that changes the master pages of a flat drawing (a package is saved with such a change)";

/// What the last pass writes: what goes into `office:meta`, the root's media type and DiaCraft's two elements.
#[derive(Default)]
struct Housekeeping<'a> {
    /// The generator, the time of the save, and the title and the properties when they changed.
    meta: FlatMeta<'a>,
    /// The kind asked for, when the root does not say it.
    media: Option<Variant>,
    /// What the root says now, which [`Head`] found in the document as it was given: where its start tag and its `office:mimetype` value lie, and the
    /// namespaces it declares.
    head: Option<&'a Head>,
    /// DiaCraft's extension as the model has it, written when `write_extension` says it differs from the document's.
    extension: Option<&'a RawElement>,
    write_extension: bool,
    /// The drawing whose data goes into the element of what a package keeps in DiaCraft's document file, when that data is not the document's.
    document: Option<&'a Document>,
}

/// The document the last pass made, and what it wrote of that element.
struct Made {
    bytes: Vec<u8>,
    wrote: Wrote,
}

/// The fingerprint of a flat document for the index of a read or of a save: the whole document is the one part, so it takes the content's place.
pub(crate) fn flat_fingerprint(bytes: &[u8]) -> Fingerprint {
    Fingerprint { content: shape::fingerprint(bytes), ..Fingerprint::default() }
}

/// The element `root` as XML text, written as it is held: its name, each attribute in order (the `xmlns` declarations among them), and each child in order
/// (elements, text, comments and instructions). Nothing is added: what a read of the text gives is `root` again. An element past
/// [`MOST_EXTENSION_DEPTH`] levels deep, a name that is no name, a character XML does not allow, or text past [`MOST_EXTENSION_BYTES`] is refused in words.
fn element_text(root: &RawElement, work: &mut WriteWork, limits: &Limits) -> Result<String, WriteError> {
    let mut walk = text::Walk { out: String::new(), stack: vec![text::Step::Open(root)], depth: 0 };
    while let Some(step) = walk.stack.pop() {
        match step {
            text::Step::Open(el) => text::open(&mut walk, el)?,
            text::Step::Close(name) => text::close(&mut walk, name),
            text::Step::Node(node) => text::node(&mut walk, node)?,
        }
        // Held to its bytes as it grows, and at the end: the last step is checked like the others.
        if walk.out.len() > MOST_EXTENSION_BYTES {
            return Err(WriteError::Limit { what: "bytes of DiaCraft's extension", max: MOST_EXTENSION_BYTES as u64 });
        }
    }
    let out = walk.out;
    if has_bad_char(&out) {
        return Err(WriteError::Unsupported(super::super::WORDS_XML_CHAR));
    }
    work.charge_copy(out.len(), limits)?;
    Ok(out)
}

/// The document with the last pass made: `None` when nothing is to be written. One scan and one sweep write DiaCraft's generator in `office:meta`
/// (made as the first child, holding only `meta:generator`, when the document has none, with the meta namespace declared on it when the root does not
/// declare it), or the whole element when the title or a property changed, the media type on the root when a kind is asked for (the
/// rule for a template), and DiaCraft's two elements ([`own_elements::put`]).
fn housekeeping(bytes: &[u8], wants: &Housekeeping<'_>, limits: &Limits, work: &mut WriteWork) -> Result<Option<Made>, WriteError> {
    let own = wants.write_extension || wants.document.is_some();
    if !wants.meta.generator && wants.meta.modified.is_none() && wants.media.is_none() && !own {
        return Ok(None);
    }
    let words = "a change to a flat document that cannot be scanned (it is written in UTF-16, or its XML is not well-formed)";
    let mut plan = meta::plan_flat(bytes, wants.meta, limits, work)?.ok_or(WriteError::Unsupported(words))?;
    // The kind asked for, on the root's `office:mimetype`: its value replaced where it lies, or the attribute added to the root's start tag.
    if let Some(variant) = wants.media {
        let media = escape_value(variant.media_type(), b'"');
        let head =
            wants.head.ok_or(WriteError::MediaType("the document's root cannot be read within its first 64 KiB, so the kind cannot be stated"))?;
        work.charge_attribute(limits)?;
        match head.mimetype {
            Some((from, to)) => plan.splicer.replace(from, to, media),
            None => {
                let prefix = match head.prefix() {
                    "" => head.attr_prefix.clone(),
                    own => Some(own.to_owned()),
                }
                .ok_or(WriteError::MediaType("the document's root binds no prefix to the office namespace to write office:mimetype under"))?;
                plan.splicer.insert(head.tag.1.saturating_sub(1), format!(" {prefix}:mimetype=\"{media}\""));
            }
        }
    }
    let wrote = if own { put_own(bytes, wants, &mut plan, limits, work)? } else { Wrote::Nothing };
    let bytes = plan.splicer.apply(work, limits)?;
    // The drawing is one part, and the reader takes none of more bytes.
    let most = limits.container.max_part_bytes.min(limits.max_xml_bytes);
    if own && bytes.len() as u64 > most {
        return Err(WriteError::Limit { what: "bytes in a flat drawing with DiaCraft's data in it", max: most });
    }
    Ok(Some(Made { bytes, wrote }))
}

/// Puts DiaCraft's two elements in the document: its extension as the model has it, and what a package keeps in DiaCraft's document file, each when the save writes it.
fn put_own(bytes: &[u8], wants: &Housekeeping<'_>, plan: &mut FlatPlan<'_>, limits: &Limits, work: &mut WriteWork) -> Result<Wrote, WriteError> {
    let data = match wants.extension {
        _ if !wants.write_extension => Change::Stays,
        Some(el) => Change::Is(element_text(el, work, limits)?),
        None => Change::Goes,
    };
    let document = match wants.document {
        Some(doc) => {
            let old = plan.document.and_then(|at| bytes.get(at.start..at.end));
            // With the first taken out, one that repeats it would be read in its place: an empty one keeps it.
            Change::of(flat_document::text(doc, old, limits, work)?.or_else(|| plan.document_repeats.then(flat_document::empty)))
        }
        None => Change::Stays,
    };
    let wrote = document.wrote();
    own_elements::put(
        &mut plan.splicer,
        bytes,
        &Places { data: plan.extension, document: plan.document, close: plan.root_close_start },
        (data, document),
    );
    if wants.write_extension
        && let Some(el) = wants.extension
    {
        declare_prefix(el, wants.head, plan, limits, work)?;
    }
    Ok(wrote)
}

/// The prefix of the extension `el` must be bound where it is written: on itself, or on the root, which gets the declaration when it has none.
fn declare_prefix(el: &RawElement, head: Option<&Head>, plan: &mut FlatPlan<'_>, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let Some((prefix, _)) = el.name.split_once(':') else { return Ok(()) };
    if el.attrs.get(&format!("xmlns:{prefix}")).is_some() {
        return Ok(());
    }
    // (The title and the properties may have been given the prefix on the root by the same pass.)
    let just_made = plan.declared.iter().find(|(name, _)| name.strip_prefix("xmlns:") == Some(prefix)).map(|(_, uri)| uri.as_str());
    let on_root = just_made.or_else(|| head.and_then(|h| h.declarations.iter().find(|(p, _)| p == prefix)).map(|(_, uri)| uri.as_str()));
    let known = just_made.is_some() || plan.root_bound.contains(prefix);
    if !known {
        work.charge_attribute(limits)?;
        plan.splicer.insert(plan.root_open_end.saturating_sub(1), format!(" xmlns:{prefix}=\"{}\"", diacraft_doc::DIACRAFT_URN));
    } else if on_root.is_some_and(|uri| uri != diacraft_doc::DIACRAFT_URN) {
        return Err(WriteError::Unsupported("DiaCraft's extension in a prefix that the document's root binds to another namespace"));
    }
    Ok(())
}

/// The kind a save writes, and why: what the root says, and what [`WriteOptions::variant`] asks for. `None` when nothing is written of the kind (nothing was
/// asked, or the root already says what was asked).
fn media_to_write(head: Option<&Head>, asked: Option<Variant>) -> Result<Option<Variant>, WriteError> {
    let Some(variant) = asked else { return Ok(None) };
    let Some(head) = head else {
        return Err(WriteError::MediaType("the document's root cannot be read within its first 64 KiB, so the kind cannot be stated"));
    };
    let says = match &head.claim {
        Claim::Drawing => Some(Variant::Drawing),
        Claim::Template => Some(Variant::Template),
        _ => None,
    };
    Ok((says != Some(variant)).then_some(variant))
}

/// Checks the document a save made: it says the kind that was asked for on its root (so that a program that tells it by its first bytes tells the same kind).
fn check_media(bytes: &[u8], asked: Variant) -> Result<(), WriteError> {
    match shape::head(bytes).map(|h| h.claim) {
        Some(Claim::Drawing) if asked == Variant::Drawing => Ok(()),
        Some(Claim::Template) if asked == Variant::Template => Ok(()),
        _ => Err(WriteError::SelfCheck("the document made does not state the media type that was asked for, on its root".to_owned())),
    }
}

/// A copy of the document's bytes: the memory for it is asked for first, an error and not an abort when it is not had.
fn copy_of(bytes: &[u8]) -> Result<Vec<u8>, WriteError> {
    let mut copy = Vec::new();
    copy.try_reserve_exact(bytes.len()).map_err(|_| WriteError::Limit { what: "memory for the document", max: bytes.len() as u64 })?;
    copy.extend_from_slice(bytes);
    Ok(copy)
}

/// Saves `doc`, read from `original`, with `options`, as a flat document: the original is one, or a package, whose parts become the
/// document's children and whose pictures go inline first ([`super::super::package::convert`]). See the module documentation.
pub(in crate::write) fn write(doc: &Document, original: &OriginalPackage<'_>, options: &WriteOptions, work: &mut WriteWork) -> Saved {
    if Form::of(original.bytes) == Form::Package {
        let limits = &options.limits;
        let mut opened = crate::package::open(original.bytes, limits, &mut work.package).map_err(WriteError::Original)?;
        if original.index.fingerprint().is_some_and(|f| *f != super::super::super::fingerprint_of(&opened)) {
            return Err(WriteError::Mismatch(super::super::super::save::splice_into_phases::WORDS_OTHER_BYTES));
        }
        let (converted, notes) = super::super::package::convert::flatten(&mut opened, limits, work)?;
        drop(opened);
        // The document the parts were put together as: each prefix of the root's declarations once, which a flat document is.
        super::super::unique::check_part(THE_DOCUMENT, &converted, limits, work)?;
        // The package's index is the flat document's: the elements are the same, in the same order. It goes with the bytes made, which no page was read from.
        let mut index = original.index.clone().with_fingerprint(flat_fingerprint(&converted));
        index.let_go_of_pages_as_read();
        let mut done = write_flat(doc, &OriginalPackage { bytes: &converted, index: &index }, true, options, work)?;
        done.notes.splice(0..0, notes);
        return Ok(done);
    }
    write_flat(doc, original, false, options, work)
}

/// [`write()`] of a flat original, which this save put together from the parts of a package (`converted`) or was given.
fn write_flat(doc: &Document, original: &OriginalPackage<'_>, converted: bool, options: &WriteOptions, work: &mut WriteWork) -> Saved {
    let limits = &options.limits;
    if options.form == Some(Form::Package) {
        return Err(WriteError::Unsupported(
            "a flat drawing saved as a package (the pictures would move to Pictures/ and the automatic styles split by the part that uses them: no rule says which)",
        ));
    }
    let head = shape::head(original.bytes);
    let save::Begun { media, figures, grown, old } = save::begin(doc, original, options, work, head.as_ref())?;
    let whole = whole::Whole::of(original, &old.report)?;
    let declared = whole.as_ref().map(whole::Whole::original);
    let spliced = declared.as_ref().unwrap_or(original);
    let diff = save::compare_flat(doc, spliced, options, &old, work)?;
    crate::test_support::edits::note(&diff);
    save::check_background(&diff)?;
    save::check_group_data(doc, original.index, &old.report.index, &old.doc, &diff, work)?;
    let mut copies = save::copy_notes(&old.report);
    let (own, lost) = save::own_data(doc, &old.doc, old.report.carry.other_version, options.drop_macros);
    copies.extend(lost);
    // A document that was given and that nothing edited is written as it is, also where it lacks the declaration of DiaCraft's prefix.
    let original = if converted || diff.any() || own.any() { spliced } else { original };
    let bytes = original.bytes;
    let head = if whole.is_some() { shape::head(bytes) } else { head };
    if !diff.any() && !own.any() {
        // The document as given, and only the root's media type changed when a kind was asked for: the model is not edited either way.
        // An unedited Save As writes the save's time all the same.
        let modified = options.modified.as_deref().filter(|_| options.save_as);
        let meta = FlatMeta { modified, ..FlatMeta::default() };
        let wants = Housekeeping { media, meta, head: head.as_ref(), ..Housekeeping::default() };
        let (out, index) = match housekeeping(bytes, &wants, limits, work)? {
            Some(Made { bytes: made, .. }) => {
                if let Some(variant) = media {
                    check_media(&made, variant)?;
                }
                super::super::unique::check_part(THE_DOCUMENT, &made, limits, work)?;
                let index = if original.index.fingerprint().is_some() {
                    original.index.clone().with_fingerprint(flat_fingerprint(&made))
                } else {
                    original.index.clone()
                };
                (made, index)
            }
            None => (copy_of(bytes)?, original.index.clone()),
        };
        return Ok(Written::boxed(out, index, copies, false, work));
    }
    let version = old.report.office_version.clone();
    let cost = old.cost.of_drawing_saved(grown, figures);
    let saving = Saving { doc, diff: &diff, options, version: version.as_deref(), cost, retype: None, copies };
    edited(original, saving, media, head.as_ref(), own, work)
}

/// An edited save of a flat document, in two passes, as the package writer splices `content.xml` and then `styles.xml`: the document is scanned as
/// the one part and then as the other, each pass makes its edits in one sweep, and the second scans what the first made, so the names a pass gives
/// new styles are numbered over the one container of automatic styles R32 reads. What the package writer adds to a part goes into the matching child:
/// new automatic styles and page layouts into `office:automatic-styles` (made before `office:master-styles`, or before `office:body`, when the
/// document has none), new common styles and markers into `office:styles`, split master pages into `office:master-styles`, font faces into
/// `office:font-face-decls` (made before the first child R30 puts after it).
fn edited(
    original: &OriginalPackage<'_>,
    saving: Saving<'_>,
    media: Option<Variant>,
    head: Option<&Head>,
    own: save::OwnChanges,
    work: &mut WriteWork,
) -> Saved {
    let Saving { doc, diff, options, cost, copies, .. } = saving;
    let limits = &options.limits;
    let mut notes = copies;
    let pages_plan = &diff.pages_plan;
    let mut passes = edited::PassState {
        outs: Vec::new(),
        taken: Vec::new(),
        needs: std::collections::BTreeSet::new(),
        orphans: std::collections::BTreeSet::new(),
    };
    let spliced = edited::run_passes(doc, original, diff, limits, work, &mut notes, &mut passes)?;
    let mut outs = std::mem::take(&mut passes.outs);
    let mut current = say_what_the_generator_said(spliced, limits, work)?;
    let meta = FlatMeta { generator: true, modified: options.modified.as_deref(), fields: diff.metadata.then_some(doc) };
    let extension = doc.diacraft.as_deref();
    let wants = Housekeeping { meta, media, head, extension, write_extension: own.extension, document: own.document.then_some(doc) };
    let mut wrote = Wrote::Nothing;
    if let Some(made) = housekeeping(&current, &wants, limits, work)? {
        current = Cow::Owned(made.bytes);
        wrote = made.wrote;
    }
    let bytes: Vec<u8> = current.into_owned();
    if let Some(variant) = media {
        check_media(&bytes, variant)?;
    }
    let fingerprint = flat_fingerprint(&bytes);
    let mut index = new_index(
        original.index,
        &outs,
        cost,
        (doc, diff),
        (fingerprint, &super::super::super::GroupGlues::default(), &Default::default(), &Default::default()),
    );
    // (The pictures of a flat drawing are written in it, four letters for three bytes, and nothing is planned for them.)
    let pictures = cost.figures.media_bytes.saturating_add(cost.figures.media_bytes / 3);
    work.let_go_of_the_edit((bytes.len() as u64).saturating_sub(pictures), super::super::super::save::edited_phases::planned_shapes(diff));
    let stamped = super::super::shapes::member_places::stamp(&bytes, true, doc, &index, &outs, limits, work)?;
    if stamped.left_out {
        notes.insert(0, crate::SaveNote::MemberPlacesNotRecorded);
    }
    let bytes = if let Some(stamped) = stamped.bytes {
        index = index.with_fingerprint(flat_fingerprint(&stamped));
        stamped
    } else {
        bytes
    };
    let mut scanned = ScannedMade::of(&bytes, true, &outs, pages_plan, limits, work)?;
    super::super::super::check_pages(&mut scanned, pages_plan, limits, work)?;
    let mut tags: Vec<super::super::super::EditedTag> = Vec::new();
    let held: usize = outs.iter().map(|(_, out)| out.edited.len()).sum();
    tags.try_reserve_exact(held).map_err(|_| WriteError::Limit { what: "memory for the attributes written", max: held as u64 })?;
    for (_, out) in outs.iter_mut() {
        tags.append(&mut out.edited);
    }
    tags.sort_unstable_by_key(super::super::super::EditedTag::key);
    super::super::super::self_check(&mut scanned, &index, &tags, limits, work)?;
    super::super::super::check_made_styles(&mut scanned, &outs, limits, work)?;
    super::super::super::check_made_texts(&mut scanned, &outs, work)?;
    super::super::super::check_made_kids(&mut scanned, &outs, limits, work)?;
    drop(scanned);
    let mut made = super::super::super::save::made_file::MadeFile::of(&bytes);
    super::super::super::check_read_back(&mut made, &outs, limits, work)?;
    super::super::super::check_tier2(&mut made, &outs, limits, work)?;
    super::super::super::check_glue(&mut made, &outs, limits, work)?;
    made.leave_formats(doc, work);
    drop(made);
    super::super::super::check_made_markers(&bytes, true, &outs, limits, work)?;
    work.end_the_reads();
    if own.extension {
        check_extension(&bytes, extension, limits, work)?;
    }
    own_elements::check(&bytes, wrote, limits, work)?;
    edited::check_unique_document(&bytes, limits, work)?;
    work.said_once.put(&mut notes, doc);
    notes.extend(super::super::shapes::comments::notes(work));
    Ok(Written::boxed(bytes, index, notes, true, work))
}

/// States the defaults and units that the file's generator supplied before the save replaces it.
fn say_what_the_generator_said<'a>(mut current: Cow<'a, [u8]>, limits: &Limits, work: &mut WriteWork) -> Result<Cow<'a, [u8]>, WriteError> {
    if work.of_older_program
        && let Some(stated) = older_lines::state_no_wrap(&current, limits, work)?
    {
        current = Cow::Owned(stated);
    }
    if work.fixed_unstated_letters
        && let Some(stated) = older_lines::state_black_letters(&current, limits, work)?
    {
        current = Cow::Owned(stated);
    }
    if work.generator_writes_tenths
        && let Some(spelled) = angle_units::spell_angles(&current, limits, work)?
    {
        current = Cow::Owned(spelled);
    }
    Ok(current)
}

/// The document with an empty `office:styles` where R30 puts it (before `office:automatic-styles`, else `office:master-styles`, else `office:body`) when it has
/// none: the place the second pass puts the markers of line ends in (a child the save needs and the file lacks is inserted at its place). A document that has
/// the element is given back as it is.
fn ensure_styles<'a>(bytes: Cow<'a, [u8]>, limits: &Limits, work: &mut WriteWork) -> Result<Cow<'a, [u8]>, WriteError> {
    let ask = super::super::super::markup::scan::Ask { styles: true, ..super::super::super::markup::scan::Ask::default() };
    let scan = super::super::super::markup::scan::scan_part_asking(&bytes, PartKind::Styles, &ask, limits, work)?;
    if scan.common.is_some() {
        return Ok(bytes);
    }
    let anchor = [shape::Child::AutomaticStyles, shape::Child::MasterStyles, shape::Child::Body]
        .iter()
        .filter_map(|c| scan.children.get(c.rank()).and_then(Option::as_ref))
        .min_by_key(|c| c.start)
        .ok_or(WriteError::Unsupported("a flat document with no office:styles and no place to put one"))?;
    if anchor.declares {
        return Err(WriteError::Unsupported("a flat document with no office:styles whose next child declares a namespace of its own"));
    }
    let name = match anchor.qname.split_once(':') {
        Some((prefix, _)) => format!("{prefix}:styles"),
        None => "styles".to_owned(),
    };
    let mut splicer = super::super::Splicer::new(&bytes);
    splicer.insert(anchor.start, format!("<{name}/>"));
    Ok(Cow::Owned(splicer.apply(work, limits)?))
}

/// Checks that the document made holds DiaCraft's extension as the model has it: the element the scan finds first in DiaCraft's namespace is the one text the
/// model writes as, or there is none when the model has none.
fn check_extension(bytes: &[u8], wanted: Option<&RawElement>, limits: &Limits, work: &mut WriteWork) -> Result<(), WriteError> {
    let failed = |words: &str| WriteError::SelfCheck(words.to_owned());
    let plan = meta::plan_flat(bytes, FlatMeta::default(), limits, work)?.ok_or_else(|| failed("the document made does not scan"))?;
    match (plan.extension, wanted) {
        (None, None) => Ok(()),
        (Some(at), Some(el)) => {
            let text = element_text(el, work, limits)?;
            if bytes.get(at.start..at.end) == Some(text.as_bytes()) {
                Ok(())
            } else {
                Err(failed("DiaCraft's extension is not in the document made as the model has it"))
            }
        }
        (None, Some(_)) => Err(failed("DiaCraft's extension was not written")),
        (Some(_), None) => Err(failed("DiaCraft's extension was not taken out")),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/package/flat/tests.rs"]
mod tests;
