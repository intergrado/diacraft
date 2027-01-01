//! The document-level phases of a comparison: its indexes, page layers and comments, and the pages.

pub(super) mod in_file;
mod layer_changes;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Page};

use self::in_file::InFile;
use super::args::ComparePage;
use super::masters_changed::{self, ChangedMasters};
use super::shadow_defaults::ShadowDefaults;
use super::{Diff, Fills, PageDiff, compare_page, page_edit, page_fields_carried, read_layers};
use crate::index::{NEW_MASTER, PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::write::elements::layers::{LayerEdits, NewLayer, OwnSet, has_own_set};
use crate::write::save::thin_read::WORDS_OTHER_ELEMENTS;
use crate::write::splice::shapes::comments::{ByPage, Ties, WORDS_BACK_COMMENT};
use crate::write::{WriteError, WriteWork, elements, splice};

/// The words of the refusal of a flat drawing's group that something names when the save cannot leave its number as it is: a flat document has no document file, which is where a group's `ID` is kept.
const WORDS_FLAT_GROUP_ID: &str = "a formula, a connection, a data link or an issue names a group of a flat drawing whose number the save would move (a flat document has no document file to keep a group's ID in; a package keeps it)";

/// What comparing the pages needs of the document-level pass.
pub(super) struct PagePass<'a, 'd> {
    pub(super) doc: &'d Document,
    pub(super) base: &'d Document,
    pub(super) held: &'d ShapeIndex,
    pub(super) fresh: &'d ShapeIndex,
    pub(super) flat: bool,
    pub(super) fills: &'a Fills<'d>,
    pub(super) doc_comments: &'a ByPage,
    pub(super) base_comments: &'a ByPage,
    pub(super) limits: &'a Limits,
}

/// Whether both indexes hold as many pages as the file has.
pub(super) fn check_page_indexes(held: &ShapeIndex, fresh: &ShapeIndex, base: &Document) -> Result<(), WriteError> {
    // The two indexes are of the file: as many entries as the file has pages.
    if held.pages() != base.pages.len() || fresh.pages() != base.pages.len() {
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    }
    Ok(())
}

/// The layers the model's pages have that no page of the file reads, and the flags the model changed on the document's layer set.
pub(super) fn declare_layers(
    (doc, base): (&Document, &Document),
    (held, fresh): (&ShapeIndex, &ShapeIndex),
    flat: bool,
    diff: &mut Diff,
    work: &mut WriteWork,
) -> Result<(), WriteError> {
    // The layers the model's pages have that no page of the file reads (a layer added in DiaCraft): the save declares them in the document's layer set, so that another
    // program sees them. A flat drawing carries no page's layers, and is given none.
    // Only a page whose rows are not the very rows its markup gives it can hold such a layer: a save that changed no page's layers looks at none of
    // them.
    if flat {
        return Ok(());
    }
    // The layers that were renamed or removed: their elements are renamed or taken out.
    diff.layer_edits = layer_changes::plan((doc, base), (held, fresh), &diff.structure.matched, work)?;
    let key = diacraft_doc::SectionKey::new("Layer", None);
    let mut changed: Vec<&diacraft_doc::Section> = Vec::new();
    // The sections of the pages that read the document's layer set (a page of the file with no set of its own, and a page the save adds), in the model's order, each with
    // the section the page had when the drawing was read (a row is changed when it is not what the page had).
    let mut reading: Vec<(&diacraft_doc::Section, Option<&diacraft_doc::Section>)> = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some(section) = page.sheet.section(&key) else { continue };
        let matched = diff.structure.matched.get(at).copied().flatten();
        // (A page that is written with a layer set of its own declares its layers there.)
        if matched.is_none() && has_own_set(page) {
            continue;
        }
        let markup = match matched {
            Some(h) => work.file_layers.get(h).cloned().flatten(),
            None => work.new_page_layers.clone(),
        };
        if matched.is_none_or(|h| !fresh.page(h).is_some_and(|p| p.own_layers())) {
            reading.push((section, matched.and_then(|h| read_layers(base, held, h))));
        }
        // One step for each row compared; no copy is made.
        work.charge_steps(section.rows.len())?;
        if !markup.is_some_and(|m| std::sync::Arc::ptr_eq(&m, section) || *m == **section) {
            changed.push(section);
        }
    }
    // From here the markup the pages read is the markup the save leaves.
    layer_changes::after_edits(&diff.layer_edits, work)?;
    if !changed.is_empty() {
        let mut declared: HashSet<String> = HashSet::new();
        elements::layers::names_of(work.new_page_layers.clone().as_deref(), &mut declared, work)?;
        for section in work.file_layers.clone().iter().flatten() {
            elements::layers::names_of(Some(section), &mut declared, work)?;
        }
        diff.new_layers = elements::layers::new_layers(&changed, &declared, work)?;
        // The layers the document's set declares whose flags the model changed: their `draw:display` and `draw:protected` are written, the row that changed
        // deciding. The model writer's package was made with the layer set the model asks for (`model/layer_set.rs` decided it, and no row of a drawing with no
        // file is a changed one): its splice writes none again.
        if !work.model_path {
            diff.layer_flags = elements::layers::reflagged(&reading, work.new_page_layers.clone().as_deref(), work)?;
        }
    }
    Ok(())
}

/// The comments of the model and of the file, by the page each is on, once.
pub(super) fn comments_by_page(doc: &Document, base: &Document, work: &mut WriteWork) -> Result<(ByPage, ByPage), WriteError> {
    Ok((ByPage::of(&doc.comments, work)?, ByPage::of(&base.comments, work)?))
}

/// Compares each page of the model with its page of the baseline, or as a new page.
pub(super) fn compare_pages(pass: &PagePass<'_, '_>, diff: &Diff, work: &mut WriteWork) -> Result<Vec<PageDiff>, WriteError> {
    let (matched, elements, new_layers) = (&diff.structure.matched, diff.structure.elements, &diff.new_layers);
    let shadows = ShadowDefaults::new(pass.doc, pass.base);
    // (A flat drawing holds no masters.)
    let masters = if pass.flat { ChangedMasters::new() } else { masters_changed::of(pass.doc, pass.base, work)? };
    let mut pages = Vec::new();
    let mut added = 0usize;
    for (at, d) in pass.doc.pages.iter().enumerate() {
        let Some(h) = matched.get(at).copied().flatten() else {
            let comments = (pass.doc_comments, pass.base_comments);
            let page = new_page_diff((pass.fills, &shadows), at, d, (elements, new_layers), comments, (pass.limits, work), &mut added)?;
            pages.push(page);
            continue;
        };
        let Some(b) = pass.base.pages.get(h) else { return Err(WriteError::Mismatch("the index does not hold the pages of the drawing")) };
        pages.push(matched_page_diff((pass, &shadows, &masters), at, h, (d, b), (new_layers, &diff.layer_edits), work)?);
    }
    Ok(pages)
}

/// The layers that the reader gives a shape on `page`, which the save writes as a whole: those of the set of its own that it is written with, else the document's, with those the save adds to it.
pub(super) fn layers_of_a_new_page<'l>(
    page: &Page,
    new_layers: &'l [NewLayer],
    work: &mut WriteWork,
) -> Result<(Option<std::sync::Arc<diacraft_doc::Section>>, &'l [NewLayer]), WriteError> {
    Ok(match OwnSet::of(page, work)? {
        Some(set) => (set.rows, &[]),
        None => (work.new_page_layers.clone(), new_layers),
    })
}

/// A page the file lacks: compared with a page of its own with no shapes, so that every shape of it is a new shape, written with the page. A background page is a master page,
/// which has no element among the pages.
fn new_page_diff(
    (fills, shadows): (&Fills<'_>, &ShadowDefaults<'_>),
    at: usize,
    d: &Page,
    (elements, new_layers): (usize, &[NewLayer]),
    (doc_comments, base_comments): (&ByPage, &ByPage),
    (limits, work): (&Limits, &mut WriteWork),
    added: &mut usize,
) -> Result<PageDiff, WriteError> {
    let blank = Page { sheet: std::sync::Arc::clone(&d.sheet), ..Page::new(d.id, &d.name) };
    let source = if d.background {
        NEW_MASTER
    } else {
        *added += 1;
        PageSource::Page(elements.saturating_add(*added - 1))
    };
    let none = PageShapes::new(source);
    let layers = layers_of_a_new_page(d, new_layers, work)?;
    let mut page = compare_page(ComparePage::of_new((fills, shadows), (at, d, &blank), &none, layers, limits), work)?;
    page.held_at = None;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    let nothing = HashSet::new();
    let ties = Ties { held: &none, fresh: &none, new: &new_ids, deleted: &[], restructured: true, stamped: &nothing, unnameable: &nothing };
    (page.comments, page.tied) = splice::shapes::comments::edit_for(doc_comments, d.id, base_comments, None, &ties, work)?;
    name_new_shapes(&mut page, d, false, work);
    Ok(page)
}

/// Adds to the new shapes of page `d` that keep their `ID`s those a connection of DiaCraft's data, a data link or an issue names,
/// and puts the `ID` of each new group a comment, link or issue names into its entry of DiaCraft's document file, where the group has a name of its own. (A flat drawing has no entry.) A new group
/// is told to the save, which writes its entry.
fn name_new_shapes(page: &mut PageDiff, d: &Page, flat: bool, work: &mut WriteWork) {
    let outside = std::sync::Arc::clone(&work.named_outside);
    page.tied.extend(outside.data(d.id));
    if !flat {
        work.wrote_a_group |= page.new.iter().any(|n| elements::own::is_drawn_group(&n.shape));
        stamp_new_groups(page, d, work);
    }
    page.tied.extend(work.kept_glue.named(d.id));
}

/// Whether a data link or an issue names a group of page `d` that the file, whose shapes `held` lists, does not have yet: the file would read it under a number of its own.
fn names_a_new_group(d: &Page, held: &PageShapes, work: &mut WriteWork) -> Result<bool, WriteError> {
    let outside = std::sync::Arc::clone(&work.named_outside);
    let named: HashSet<u32> = outside.data(d.id).iter().copied().collect();
    if named.is_empty() {
        return Ok(false);
    }
    for shape in splice::shapes::named::shapes_of(d) {
        work.charge_steps(1)?;
        if elements::own::is_drawn_group(shape) && named.contains(&shape.id) && held.ordinal(shape.id).is_none() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The entry of a group with no name, or one another group of the page has, is found by its place, and the file takes none that it did not hold: such a group is left as it is.
fn stamp_new_groups(page: &PageDiff, d: &Page, work: &mut WriteWork) {
    let named: HashSet<u32> = page.tied.iter().copied().collect();
    let mut groups = page.new.iter().filter(|n| elements::own::is_drawn_group(&n.shape) && named.contains(&n.shape.id)).peekable();
    if groups.peek().is_none() {
        return;
    }
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for shape in splice::shapes::named::shapes_of(d).filter(|s| elements::own::is_drawn_group(s)) {
        work.order_steps = work.order_steps.saturating_add(1);
        let count = counts.entry(shape.name_u.as_deref().unwrap_or_default()).or_insert(0);
        *count = count.saturating_add(1);
    }
    let keyed = |shape: &diacraft_doc::Shape| shape.name_u.as_deref().is_some_and(|name| !name.is_empty() && counts.get(name) == Some(&1));
    work.stamped_groups.extend(groups.filter(|n| keyed(&n.shape)).map(|n| (d.id, n.shape.id)));
}

/// What a refusal of a change of a page's own fields says: a flat drawing, which writes no rename and no field of a page, has a sentence of its own, so that
/// a person is told of the flat file.
fn page_fields_refusal(flat: bool) -> &'static str {
    if flat { "a change of a page's own fields, size or layers in a flat drawing" } else { "a change of a page's own fields, size or layers" }
}

/// A page the file has, compared with the page of the baseline as the index gives it.
fn matched_page_diff(
    (pass, shadows, masters): (&PagePass<'_, '_>, &ShadowDefaults<'_>, &ChangedMasters),
    at: usize,
    h: usize,
    (d, b): (&Page, &Page),
    (new_layers, layer_edits): (&[NewLayer], &LayerEdits),
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    // The page's `ID` in the file as it was read: its comments in the baseline are on it.
    let base_page_id = b.id;
    let (Some(held_page), Some(fresh_page)) = (pass.held.page(h), pass.fresh.page(h)) else {
        return Err(WriteError::Mismatch("the index does not hold the pages of the drawing"));
    };
    // A page a save made or changed is compared with the model as that save had it, not with the file read again, which gives
    // back more than the save wrote of a new shape and the master page a resized page was moved to.
    let saved = held_page.saved();
    let file = saved.map(|_| b);
    let b: &Page = saved.map_or(b, |p| &**p);
    if !page_fields_carried(d, b, pass.flat, &mut work.cells_compared) {
        return Err(WriteError::Unsupported(page_fields_refusal(pass.flat)));
    }
    let size = page_edit(d, b, &mut work.cells_compared)?;
    if held_page.source != fresh_page.source {
        return Err(WriteError::Mismatch("the index does not say where the pages came from"));
    }
    // The index of a file holds as many shape elements, and kept ones, as reading the file again finds.
    if held_page.elements() != fresh_page.elements()
        || held_page.kept().len() != fresh_page.kept().len()
        || held_page.faces().len() != fresh_page.faces().len()
    {
        return Err(WriteError::Mismatch(WORDS_OTHER_ELEMENTS));
    }
    // A background page's size is its layout's, which the page that names its master page shares: the plan of the pages refuses an edit of it that
    // the page does not make with it (`pages::plan`).
    // The shapes of the saved page are the model's, by the `ID`s the held index knows; the file's own numbering is the same elements.
    let indexes = if saved.is_some() { (held_page, held_page) } else { (held_page, fresh_page) };
    // The layers the markup of the page gives it (its own layer set, else the document's, with those the save adds to it), which a shape's `draw:layer` is resolved against.
    let markup = work.file_layers.get(h).cloned().flatten();
    let added: &[NewLayer] = if fresh_page.own_layers() { &[] } else { new_layers };
    // A page with a layer set of its own has the flags the model changed written in that set, as the document's set has: its own rows against what it had.
    let own_flags = match (fresh_page.own_layers() && !pass.flat, d.sheet.section(&diacraft_doc::SectionKey::new("Layer", None))) {
        (true, Some(section)) if !markup.as_ref().is_some_and(|m| std::sync::Arc::ptr_eq(m, section) || **m == **section) => {
            elements::layers::reflagged(&[(&**section, read_layers(pass.base, pass.held, h))], markup.as_deref(), work)?
        }
        _ => Vec::new(),
    };
    let writes = layer_changes::writes(layer_edits, (at, h), (d, b), indexes, added, work)?;
    let mut page = compare_page(
        ComparePage {
            fills: pass.fills,
            shadows,
            at,
            doc: d,
            base: b,
            file,
            indexes,
            in_file: if saved.is_some() { InFile::of_saved(fresh_page, held_page, work) } else { InFile::as_read(fresh_page) },
            size,
            markup,
            added,
            writes: Some(&writes),
            masters: Some(masters),
            limits: pass.limits,
        },
        work,
    )?;
    // A flat drawing has no document file to keep a group's `ID` in.
    if pass.flat && (!page.stamped_groups.is_empty() || names_a_new_group(d, held_page, work)?) {
        return Err(WriteError::Unsupported(WORDS_FLAT_GROUP_ID));
    }
    page.held_at = Some(h);
    page.layer_flags = own_flags;
    page.layers.writes = writes;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    let restructured = !page.new.is_empty() || !page.deleted.is_empty() || !page.levels.is_empty() || page.regroup.is_some();
    // A flat drawing cannot name a group, so a page that moves places writes the comment of each of its groups as one of the page.
    let unnameable: HashSet<u32> = if pass.flat && restructured {
        splice::shapes::named::shapes_of(d).filter(|s| elements::own::is_drawn_group(s)).map(|s| s.id).collect()
    } else {
        HashSet::new()
    };
    let ties = Ties {
        held: held_page,
        fresh: fresh_page,
        new: &new_ids,
        deleted: &page.deleted,
        restructured,
        stamped: &page.stamped,
        unnameable: &unnameable,
    };
    (page.comments, page.tied) = splice::shapes::comments::edit_for(pass.doc_comments, d.id, pass.base_comments, Some(base_page_id), &ties, work)?;
    if page.comments.is_some() && matches!(held_page.source, PageSource::MasterPage(_)) {
        return Err(WriteError::Unsupported(WORDS_BACK_COMMENT));
    }
    name_new_shapes(&mut page, d, pass.flat, work);
    Ok(page)
}
