//! The copy itself: which shapes a copy, a cut or a move to another page takes, and all that a paste of them needs.

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::{Connect, Document, Master, Page, ShapeRef, SheetRef};

use super::{Clipboard, Contents, Entry, MAX_COPY_SHAPES, clean, each_shape, groups_above, held_objects, page_ties, picture};
use crate::draw::arrange::{Rect, Target, page_points};
use crate::draw::lift::Affine;
use crate::draw::read::Reader;
use crate::draw::{Problem, callouts, connect, container, data_graphic, data_linking, scan};
use crate::solutions::process::simulation::carry;

/// What a copy found, for `edit.copy` and `edit.cut`.
pub(super) struct Copied {
    pub(super) clipboard: Clipboard,
    /// The paths of the shapes copied, and the `ID`s of them and of everything inside them: what a cut takes out when its locks keep nothing.
    pub(super) paths: Vec<Vec<u32>>,
    pub(super) gone: BTreeSet<u32>,
}

/// Which copy [`copy_inner`] makes: what it takes, and the picture of it that goes on the system clipboard.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum CopyScope {
    /// The shapes named.
    Selection,
    /// Every shape of the page but its guides, and the picture of their box with the backgrounds'.
    Page,
    /// The shapes named, for a move or copy to another page of the drawing (`transfer.rs`): the clipboard is not touched, and no picture is taken.
    Transfer,
    /// The shapes a cut takes off the page when the locks keep some (`cut_copy`): the shapes named and what follows them, as [`super::going_shapes`] says, and no member of a
    /// container that is not named. The picture is of them.
    Going,
    /// As [`CopyScope::Transfer`], of the shapes named and of no other: what a container among them holds, and the callouts and the data graphics tied to them, stay behind.
    Parts,
}

/// The copy of `ids` of page `page`, with all that `scope` says goes with them.
pub(super) fn copy_inner(doc: &Document, page: u32, ids: &[u32], scope: CopyScope) -> Result<Copied, Problem> {
    let mut named: Vec<u32> = ids.to_vec();
    named.sort_unstable();
    named.dedup();
    let shapes = taken_with(doc, page, ids, scope)?;
    let reader = Reader::new(doc);
    let mut entries: Vec<Entry> = Vec::with_capacity(shapes.len());
    let mut copied_ids: HashSet<u32> = HashSet::new();
    let mut master_ids: BTreeSet<u32> = BTreeSet::new();
    // `walked` bounds what is looked at, markers with the shapes; `count` is the shapes, of which a deleted-member marker is none.
    let (mut walked, mut count, mut pictures) = (0_usize, 0_usize, false);
    for (id, at) in &shapes {
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let member = at.path.len() > 1;
        if member && shape.master.is_none() && shape.master_shape.is_some() {
            return Err(Problem::failed(format!(
                "shape {id} is a member of a group made from a master and takes its cells from it: it is copied with its group"
            )));
        }
        let lifted_by = if member { Some(Affine::to_page(&reader, at)) } else { None };
        if lifted_by.is_some_and(|map| map.reflects()) && reader.is_one_d(&SheetRef::Shape(at.clone())) {
            return Err(Problem::failed(format!("shape {id} is a connector in a flipped group: it is copied with its group")));
        }
        each_shape(shape, |s| {
            walked = walked.saturating_add(1);
            if walked > MAX_COPY_SHAPES {
                return Err(Problem::failed(format!("a copy holds at most {MAX_COPY_SHAPES} shapes")));
            }
            if s.del {
                return Ok(());
            }
            count = count.saturating_add(1);
            copied_ids.insert(s.id);
            master_ids.extend(s.master);
            pictures |= page_ties::Tie::of(s).is_some();
            Ok(())
        })?;
        entries.push(Entry { shape: Arc::clone(shape), lifted_by, leaves: groups_above(doc, at) });
    }
    let bounds = {
        let boxes = shapes.iter().flat_map(|(id, at)| {
            let sheet = SheetRef::Shape(at.clone());
            page_points(&reader, &Target { id: *id, at: at.clone(), one_d: reader.is_one_d(&sheet), sheet })
        });
        Rect::of(boxes)?
    };
    let mut connects: Vec<Connect> =
        doc.page(page).map(|p| p.connects.iter().filter(|c| copied_ids.contains(&c.from_sheet)).cloned().collect()).unwrap_or_default();
    // An event copied without its activity is attached to nothing.
    let taken_shapes = shapes.iter().map(|(_, at)| at).zip(entries.iter_mut().map(|entry| &mut entry.shape));
    connect::attached::free_copied(doc, taken_shapes, &mut connects, &copied_ids);
    let masters: Vec<Arc<Master>> = master_ids.iter().filter_map(|id| doc.master(*id).cloned()).collect();
    let paths = shapes.iter().map(|(_, at)| at.path.clone()).collect();
    let gone: BTreeSet<u32> = copied_ids.iter().copied().collect();
    let from = Arc::new(clean::with_content_root(context_of(doc, page), doc));
    let taken = match scope {
        CopyScope::Page => picture::Taken::of_page_shapes(doc, page),
        CopyScope::Selection | CopyScope::Going => picture::Taken::of_shapes(doc, page, &entries, &connects, bounds),
        CopyScope::Transfer | CopyScope::Parts => None,
    };
    let taken = taken.map(Arc::new);
    let links = data_linking::links_of(doc, page, &copied_ids);
    let objects = held_objects::HeldObjects::of(doc, page, &entries);
    let holds = if pictures { page_ties::that_hold(&objects, &entries)? } else { Vec::new() };
    let contents = Contents {
        entries,
        connects,
        masters,
        page,
        bounds,
        shapes: count,
        pictures,
        named,
        from,
        foreign: None,
        taken,
        links,
        objects,
        holds,
        in_master_window: false,
    };
    Ok(Copied { clipboard: Clipboard { contents: Arc::new(contents), pastes: 0, last: None, source: None }, paths, gone })
}

/// The shapes a copy of `ids` takes, in drawing order: the shapes named, and but for [`CopyScope::Parts`] and [`CopyScope::Going`] a container's members, the events attached to an activity, and the callouts and data graphics tied to them.
fn taken_with(doc: &Document, page: u32, ids: &[u32], scope: CopyScope) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    if scope == CopyScope::Parts {
        let (_, shapes) = scan::named(doc, page, ids)?;
        return Ok(scan::outermost(shapes));
    }
    if scope == CopyScope::Going {
        return super::going_shapes(doc, page, ids);
    }
    // A container is copied with what it holds.
    let ids = container::with_contents(doc, page, ids)?;
    // And an activity with the events attached to it.
    let ids = &connect::attached::with_events(doc, page, &ids)?;
    let (_, shapes) = scan::named(doc, page, ids)?;
    let shapes = scan::outermost(shapes);
    // The labels of its connectors, the callouts tied to the shapes and their data graphics are copied with them.
    let shapes = connect::path_label::with_labels(doc, page, shapes, true)?;
    let shapes = callouts::with_callouts(doc, page, shapes)?;
    data_graphic::with_graphics(doc, page, shapes)
}

/// What the shapes of page `page` refer to outside themselves, held as it is now: the lists are shared with the drawing and copied by nothing.
fn context_of(doc: &Document, page: u32) -> Document {
    let mut from = Document::empty();
    from.masters = doc.masters.clone();
    from.styles = doc.styles.clone();
    from.colors = Arc::clone(&doc.colors);
    from.fonts = Arc::clone(&doc.fonts);
    from.diacraft = doc.diacraft.clone();
    from.stand_ins = doc.stand_ins.clone();
    // The values of a simulation name resources of the document's sheet, so a copy of a drawing with one holds their rows.
    if let Some(rows) = carry::resource_sheet(doc) {
        from.sheet = rows;
    }
    if let Some(page) = doc.page(page) {
        let mut held = Page::new(page.id, "Clipboard");
        held.sheet = Arc::clone(&page.sheet);
        from.pages.push(Arc::new(held));
    }
    from
}

/// Every shape that a copy, a cut or a move of `ids` of page `page` takes, in drawing order, the order in which a paste makes their copies: what goes along with the shapes named among them. A
/// caller that pairs shapes with their copies asks here, and keeps no list of its own of what goes along.
pub(crate) fn taken_by_copy(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef)>, Problem> {
    taken_with(doc, page, ids, CopyScope::Transfer)
}
