//! Copy, cut, paste and duplicate. The rules are in `docs/commands/clipboard.md` "The session's copy";
//! `remap.rs` gives the formulas of a copy their `ID`s, and a paste with no place steps by [`paste_step`].
//!
//! The clipboard is the session's (`Session::clipboard`), one for a document: the shapes copied, the masters they use and the embedded objects they show (`held_objects.rs`). A paste uses the
//! document's masters by `ID` and never copies one; the clipboard keeps them only so that a paste after an undo that took a master away puts it back, matched by `UniqueID`, or by `BaseID` for a
//! built-in master. The system clipboard is the window's business. At most [`MAX_COPY_SHAPES`] shapes in one copy, members counted. A shape's `Rel` is the page part's: a paste on another page, or
//! a move or copy there (`transfer.rs`), gives a picture, an embedded object and a link one there, and carries the shapes' layers. What cannot leave its page (`page_ties.rs`) is left out.

mod adopt;
mod arrival;
mod beside_cells;
mod brought;
mod carry;
mod clean;
mod copy_in;
mod cut_copy;
mod foreign;
mod held_objects;
mod master_names;
mod matched_masters;
mod page_ties;
mod paste_route;
mod paste_scale;
pub(crate) mod picture;
mod transfer;

pub use held_objects::BROUGHT_WHOLE_DOCUMENTS;
pub use page_ties::LEFT_OUT_OF_A_PASTE;
pub use paste_route::PasteRoute;
pub use picture::{ClipboardPicture, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE, PICTURE_PPI, PictureBudget, PictureError, Raster};

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Document, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Master, Owner, RawAttrs, Shape, ShapeList, ShapeRef, ShapeType, SheetRef,
};

use crate::draw::arrange::Rect;
use crate::draw::data_linking::CarriedLink;
use crate::draw::drop_scale::Scaling;
use crate::draw::group::new_id;
use crate::draw::lift::{Affine, Lift, POSE_CELLS, frame_cells, lift};
use crate::draw::names::Copies;
use crate::draw::read::Reader;
use crate::draw::remap::{freeze_refs, remap_copy};
use crate::draw::scan;
use crate::draw::settle::settle_carried;
use crate::draw::shapes::delete_paths_with_callouts;
use crate::draw::{Problem, checked, page_mut};
use crate::snap::DEFAULT_ZOOM;
pub(crate) use adopt::{FileTies, Pictures, carry_layers};
use arrival::arrive_copies;
pub(in crate::draw) use brought::bring_shapes;
pub(crate) use copy_in::taken_by_copy;
use copy_in::{Copied, CopyScope, copy_inner};
pub(crate) use cut_copy::cut_copy;
use cut_copy::{CutCopy, going_shapes};
use foreign::Foreign;
use held_objects::HeldObjects;
use master_names::{instance_stems, plain_names};
use matched_masters::ensure_masters;
pub(crate) use paste_scale::{back_on_page, paste_shift, says_a_scale};
pub(crate) use transfer::{copy_parts, drop_on_page, transfer_shapes};

/// The most shapes, members counted, one copy holds.
pub const MAX_COPY_SHAPES: usize = 50_000;

/// The attributes of a shape's own that a copy does not keep: `UniqueID`, which names one shape of a VSDX file, and `xml:id` and `draw:id`, which
/// name one element of an `.odg` (a copy that held the id of the shape it was copied from would be a second element with it,
/// and a connector glued to the one would name two).
const NOT_COPIED: [&str; 3] = ["UniqueID", "xml:id", "draw:id"];

/// The share of a page's width by which a paste or a duplicate with no place steps, right and down alike.
const STEP_SHARE: f64 = 0.03;
/// The width a page that holds no positive `PageWidth` is taken to have, in paper inches: US Letter landscape's, the page DiaCraft shows it as (ours).
const WIDTH_WITHOUT_ONE: f64 = 11.0;

/// A shape on the clipboard: the shape with everything inside it, and, for a member of a group copied alone, the map that carries its cells out of its groups and the `ID`s of the groups it leaves.
#[derive(Clone, Debug)]
struct Entry {
    shape: Arc<Shape>,
    lifted_by: Option<Affine>,
    /// The `ID`s of the groups the shape was in, outermost first: empty for a shape of the page. A formula in the copy that names one of them is
    /// made the constant of its cached value, as an ungroup makes it: the copy is not in that group, which may be
    /// taken apart or deleted, and a name of it would then be an error.
    leaves: Vec<u32>,
}

#[derive(Clone, Debug)]
struct Contents {
    /// The shapes copied, in the order of the drawing.
    entries: Vec<Entry>,
    /// The `Connect` rows from any shape copied (with the `ID`s the shapes had): a paste keeps the ones whose two shapes are copies.
    connects: Vec<Connect>,
    /// The masters the shapes use, as the document had them.
    masters: Vec<Arc<Master>>,
    /// The page the shapes were on, and the box that holds them on it (left, bottom, right, top).
    page: u32,
    bounds: Rect,
    /// How many shapes, members counted.
    shapes: usize,
    /// Whether a shape copied has a picture or an object, or keeps markup, that names a relationship of its page.
    pictures: bool,
    /// The `ID`s the copy was asked for, sorted and without repeats: the originals on their page, before a container's contents or a callout were added (`with_contents`). Empty for a copy read
    /// from another drawing. A paste with exactly these selected steps from them.
    named: Vec<u32>,
    /// What the shapes refer to outside themselves, as it was when they were copied: a document of the drawing's masters, styles, colour table, face names and DiaCraft data
    /// and of the one page they were on (its sheet), which the shapes format takes what the copy uses from; for a copy from another drawing, what its fragment held.
    from: Arc<Document>,
    /// Set for a copy read from another drawing (a fragment of the shapes format): what its paste brings with it.
    foreign: Option<Arc<Foreign>>,
    /// What the pictures of the copy are made of; `None` for a copy read from another drawing.
    taken: Option<Arc<picture::Taken>>,
    /// The links to data of the shapes copied, which their copies take; none for a copy read from another drawing.
    links: Vec<CarriedLink>,
    /// What the shapes copied need of the drawing's package, for a paste into a drawing that let go of it since; nothing for a copy read from another drawing.
    objects: HeldObjects,
    /// What keeps each of the entries on its page, in their order; empty for a copy that nothing ties to one.
    holds: Vec<Option<page_ties::Tie>>,
    /// Set for a paste into a master's window: what it puts there takes nothing of a simulation and no settings of other programs, and says nothing of them.
    in_master_window: bool,
}

/// What `edit.copy` puts on the session's clipboard. Cheap to clone.
#[derive(Debug, Clone)]
pub struct Clipboard {
    contents: Arc<Contents>,
    pastes: u32,
    /// How far its last paste moved the copies from where they were copied, in the drawing units of the page it pasted on: `None` before its first paste.
    last: Option<(f64, f64)>,
    /// The absolute path of the drawing's file the shapes were copied from: `None` for a drawing never saved, and for a copy read with
    /// none. It goes into the shapes format, which Paste as Hyperlink reads.
    source: Option<Arc<str>>,
}

// ---- paste -----------------------------------------------------------------------------------------------------------------------

/// Where a paste puts the copies.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Placement {
    /// Each moved by this distance (drawing units) from where it was.
    Offset(f64, f64),
    /// The middle of the box that holds them at this place on the page.
    CenterAt(f64, f64),
}

/// What a paste made.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pasted {
    /// The `ID`s of the shapes pasted, not counting their members, in the order of the drawing.
    pub ids: Vec<u32>,
    /// How many shapes were made, members counted.
    pub created: usize,
    /// The highest `ID` given.
    pub highest: u32,
    /// What the paste says beside what it made: the references a master it put back held to parts of its file, left out (`stencil::refs::leave_package_for_another`). Empty mostly.
    pub notes: Vec<String>,
}

/// What copying a shape needs to know.
struct Ctx {
    /// The `ID` each shape copied has in its copy (the first, for an `ID` the shapes hold twice).
    ids: HashMap<u32, u32>,
    masters: HashMap<u32, u32>,
    /// The connectors copied whose glue to a shape not copied is left out: whether the begin, and whether the end, is a plain point now.
    unglue: HashMap<u32, (bool, bool)>,
    /// The `ID` the next shape copied gets.
    next: u32,
    /// Whether the copies go to another page than the shapes were on: a reference by `ID` to a shape not copied then reaches another shape.
    other_page: bool,
    /// Give a carried picture a relationship of its own on the destination page.
    transfer: bool,
    /// The groups the entry being copied leaves ([`Entry::leaves`]): a formula that names one is made a constant.
    leaves: HashSet<u32>,
    /// The names of the copies (`names.rs`).
    names: Copies,
    /// The stem of the master of each shape copied that has no name of its own, by its `ID`: the formulas of the copies that read one by `<stem>.<id>` read its copy by `ID`.
    stems: HashMap<u32, Arc<str>>,
}

/// What the copies of a paste made, for the steps that settle them all at once.
#[derive(Default)]
struct Made {
    /// The `ID`s of the top shapes of every copy, in the order of the copies.
    top_ids: Vec<u32>,
    /// For each copy, the `ID` each shape copied has in it.
    ids: Vec<HashMap<u32, u32>>,
    /// The poses to carry, and for each whether it came out of a group.
    items: Vec<Lift>,
    from_a_group: Vec<bool>,
    /// The ends that stay glued between the shapes of the copies.
    glued: HashSet<(u32, bool)>,
    /// What the layers of the copies said.
    notes: Vec<String>,
}

/// What each copy of a paste is made from.
struct CopyOf<'a> {
    clip: &'a Clipboard,
    entries: &'a [Entry],
    route: PasteRoute,
    /// The drawing units of the page pasted on to one of the page copied from, for a transfer.
    scale: f64,
    /// What a paste makes of the scales of the two pages (`paste_scale.rs`).
    scaling: Scaling,
    /// Whether this drawing's copy is pasted on another page (`transfer::pastes_across`).
    across: bool,
    /// The screen's points to a paper inch at the gesture: how deep the band below a classifier list is for a duplicate.
    zoom: f64,
}

impl Clipboard {
    /// How many shapes were copied, not counting their members.
    pub fn len(&self) -> usize {
        self.contents.entries.len()
    }

    /// Whether nothing was copied.
    pub fn is_empty(&self) -> bool {
        self.contents.entries.is_empty()
    }

    /// How many shapes in all, members counted: how many a paste makes.
    pub fn shape_count(&self) -> usize {
        self.contents.shapes
    }

    /// The page the shapes were copied from.
    pub fn source_page(&self) -> u32 {
        self.contents.page
    }

    /// The box that holds the shapes on that page, in its drawing units: (left, bottom, right, top).
    pub fn bounds(&self) -> (f64, f64, f64, f64) {
        let r = self.contents.bounds;
        (r.x0, r.y0, r.x1, r.y1)
    }

    /// Whether the shapes came from another drawing, by the shapes format of the clipboard: they are pasted with what they use, and their page and `ID`s mean nothing here.
    pub fn is_foreign(&self) -> bool {
        self.contents.foreign.is_some()
    }

    /// The copy in the shapes format of the clipboard, each object as the picture it shows: the same copy gives the same bytes.
    pub fn to_fragment(&self) -> Result<Vec<u8>, Problem> {
        carry::write(&self.contents, self.source.as_deref())
    }

    /// [`Clipboard::to_fragment`] with the documents of the embedded objects and the addresses of the linked ones, for a paste in another drawing; and why they are pictures there, in words, when the
    /// format does not hold them.
    pub fn to_fragment_with_objects(&self) -> Result<(Vec<u8>, Option<String>), Problem> {
        carry::write_with_objects(&self.contents, self.source.as_deref())
    }

    /// The copy the bytes of the shapes format hold, read within `limits` (`diacraft_native::fragment`), with the source they name.
    pub fn from_fragment(bytes: &[u8], limits: &diacraft_native::Limits) -> Result<Clipboard, Problem> {
        let (contents, source) = carry::read(bytes, limits)?;
        Ok(Clipboard { contents: Arc::new(contents), pastes: 0, last: None, source: source.map(Arc::from) })
    }

    /// The absolute path of the drawing's file the shapes were copied from, if it has one.
    pub fn source(&self) -> Option<&str> {
        self.source.as_deref()
    }

    /// The same copy, from the drawing whose file is `source` (a path [`diacraft_native::fragment::is_recordable`] refuses is none).
    pub(crate) fn with_source(mut self, source: Option<Arc<str>>) -> Clipboard {
        self.source = source.filter(|path| diacraft_native::fragment::is_recordable(path));
        self
    }

    /// The pictures of the copy, as it was taken; `None` for a copy read from another drawing.
    pub fn picture(&self) -> Option<ClipboardPicture> {
        ClipboardPicture::of(self)
    }

    /// How many times this copy has been pasted.
    pub fn pastes(&self) -> u32 {
        self.pastes
    }

    /// How far its last paste moved the copies from where they were copied: `None` before its first paste.
    pub(crate) fn last_shift(&self) -> Option<(f64, f64)> {
        self.last
    }

    /// How far a paste at `at` moves the copies, in the drawing units of the page pasted on, from `by` times where they were: by the distance asked, or so that the middle of the box that
    /// holds them is at the place asked. `by` is the ratio a paste scales them by, and 1 for one that does not ([`paste_shift`]).
    fn shift_for(&self, at: Placement, by: f64) -> Result<(f64, f64), Problem> {
        Ok(match at {
            Placement::Offset(dx, dy) => (checked("dx", dx)?, checked("dy", dy)?),
            Placement::CenterAt(x, y) => {
                let middle = self.contents.bounds.middle();
                (checked("x", x)? - middle.0 * by, checked("y", y)? - middle.1 * by)
            }
        })
    }

    /// Whether `selected` names exactly the shapes this copy was made of, in any order and with repeats: a copy read from another
    /// drawing has no originals here.
    pub(crate) fn stands_on(&self, selected: &[u32]) -> bool {
        if self.contents.foreign.is_some() || selected.is_empty() {
            return false;
        }
        let named = &self.contents.named;
        // More ids than the copy holds cannot be exactly them, and are not sorted.
        if selected.len() < named.len() {
            return false;
        }
        let mut sorted = selected.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        sorted == *named
    }

    /// The same copy, pasted once more, `shift` from where it was copied.
    pub(crate) fn pasted_at(&self, shift: (f64, f64)) -> Clipboard {
        Clipboard { contents: Arc::clone(&self.contents), pastes: self.pastes.saturating_add(1), last: Some(shift), source: self.source.clone() }
    }
}

/// The `ID`s of the groups above the shape at `at`, outermost first: one walk down its path, no deeper than the model allows.
fn groups_above(doc: &Document, at: &ShapeRef) -> Vec<u32> {
    let mut found = Vec::new();
    let Owner::Page(page) = at.owner else { return found };
    let Some(page) = doc.page(page) else { return found };
    let mut list = &page.shapes;
    for step in at.path.iter().take(at.path.len().saturating_sub(1)).take(MAX_SHAPE_DEPTH) {
        let Some(group) = usize::try_from(*step).ok().and_then(|place| list.get(place)) else { break };
        found.push(group.id);
        list = &group.children;
    }
    found
}

/// Calls `f` with `shape` and each shape inside it, depth first in document order (the order a paste gives `ID`s in). Iterative, and no deeper than the model allows.
fn each_shape<'a>(shape: &'a Shape, mut f: impl FnMut(&'a Shape) -> Result<(), Problem>) -> Result<(), Problem> {
    f(shape)?;
    let mut stack: Vec<(&'a ShapeList, usize)> = vec![(&shape.children, 0)];
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(member) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        f(member)?;
        if stack.len() < MAX_SHAPE_DEPTH && !member.children.is_empty() {
            stack.push((&member.children, 0));
        }
    }
    Ok(())
}

/// Copies shapes. The document is not touched.
pub fn copy_shapes(doc: &Document, page: u32, ids: &[u32]) -> Result<Clipboard, Problem> {
    Ok(copy_inner(doc, page, ids, CopyScope::Selection)?.clipboard)
}

/// Copies every shape of page `page` but its guides, and the picture of their box (a copy with nothing selected); refused for a page
/// with no shape to copy. The document is not touched.
pub(crate) fn copy_page(doc: &Document, page: u32) -> Result<Clipboard, Problem> {
    let ids = page_shapes(doc, page)?;
    if ids.is_empty() {
        return Err(Problem::failed("the page has no shapes to copy"));
    }
    Ok(copy_inner(doc, page, &ids, CopyScope::Page)?.clipboard)
}

/// The `ID`s of the shapes of page `page` that a copy of the whole page takes: every shape of the page but its guides, in drawing order.
pub fn page_shapes(doc: &Document, page: u32) -> Result<Vec<u32>, Problem> {
    let held = doc.page(page).ok_or_else(|| Problem::failed("the page is not in the drawing"))?;
    Ok(held.shapes.iter().filter(|s| s.kind != ShapeType::Guide && !s.del).map(|s| s.id).collect())
}

/// What goes when the locks keep something: the paths of [`going_shapes`], and the `ID`s of them and of all inside them.
fn removal(doc: &Document, page: u32, going: &[u32]) -> Result<(Vec<Vec<u32>>, BTreeSet<u32>), Problem> {
    let shapes = going_shapes(doc, page, going)?;
    let mut gone: BTreeSet<u32> = BTreeSet::new();
    let mut count = 0_usize;
    for (_, at) in &shapes {
        let shape = doc.shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
        each_shape(shape, |s| {
            count = count.saturating_add(1);
            if count > MAX_COPY_SHAPES {
                return Err(Problem::failed(format!("a cut takes at most {MAX_COPY_SHAPES} shapes")));
            }
            gone.insert(s.id);
            Ok(())
        })?;
    }
    Ok((shapes.into_iter().map(|(_, at)| at.path).collect(), gone))
}

/// **Lock Container is asked of a cut as of a delete**: where `shape.delete` refuses what `split` would take off, the held shapes included, so does the cut, in
/// the same words with "cut". A cut takes no connector along, so none is asked about.
/// A cut that the locks leave nothing to remove asks nothing, as a delete asks nothing then. Every route of a cut asks here before it copies, so that a refusal leaves the clipboard
/// as it was: `edit.cut` and [`cut_takes`].
pub(crate) fn check_cut(doc: &Document, page: u32, split: &crate::draw::protect::Deletable) -> Result<(), Problem> {
    if split.taken().is_empty() {
        return Ok(());
    }
    crate::draw::container::check_delete(doc, page, split, &[], "cut")
}

/// Takes off page `page` what a cut of `named` removes: what `split` says a delete takes, with the callouts and the data graphics that follow it, and
/// nothing else. A cut leaves the connectors glued to what goes with a free end. When the locks keep nothing, that is the copy's own shapes. → how many shapes went, not counting
/// their members.
pub(crate) fn cut_remove(
    doc: &mut Document,
    page: u32,
    named: &[u32],
    copy: &CutCopy,
    split: &crate::draw::protect::Deletable,
) -> Result<usize, Problem> {
    let (paths, gone) = if split.passed.is_empty() {
        (copy.0.paths.clone(), copy.0.gone.clone())
    } else {
        let going = split.taken();
        if going.is_empty() {
            return Ok(0);
        }
        removal(doc, page, &going)?
    };
    take_off(doc, page, named, paths, &gone, "cut")
}

/// Takes the shapes at `paths` off page `page` (`gone` holds their `ID`s and those of all inside them) as a cut does, refused in words with `verb` ("cut", "moved") and the page as it
/// was when a lock keeps one that goes along: the callouts and the data graphics that follow them go too, and the containers and lists that held them are brought to their setting.
/// `named` are the shapes asked for. → how many shapes went, not counting their members.
fn take_off(doc: &mut Document, page: u32, named: &[u32], paths: Vec<Vec<u32>>, gone: &BTreeSet<u32>, verb: &str) -> Result<usize, Problem> {
    // What a container holds goes with it, and so does a callout tied to a shape cut: one on a locked layer is not cut. A locked member that stays
    // is no follower: its layer refuses nothing.
    let named: HashSet<u32> = named.iter().copied().collect();
    let followers = paths.iter().filter_map(|path| {
        let at = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        let shape = doc.shape(&at).filter(|s| !named.contains(&s.id))?;
        Some((shape.id, at, &**shape))
    });
    crate::draw::layers::refuse_locked_followers(doc, page, followers, verb)?;
    // A group that holds a shape on a locked layer is not cut.
    let taken: Vec<u32> =
        paths.iter().filter_map(|path| doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.clone() }).map(|s| s.id)).collect();
    crate::draw::layers::refuse_locked_in_group(doc, page, &taken, verb)?;
    // The containers and the lists that held what is cut are brought to their setting after it, as a delete does (the lanes after a lane cut close the gap).
    let gone_ids: Vec<u32> = gone.iter().copied().collect();
    let holders = crate::draw::container::holding(doc, page, &gone_ids)?;
    let count = paths.len();
    delete_paths_with_callouts(doc, page, paths, gone)?;
    crate::draw::container::fit_after(doc, page, &holders)?;
    Ok(count)
}

/// What a cut of `ids` on `page` concerns, as it is now: the shapes it copies (`cut_copy`), among them all that it takes off the page, each with all inside it; refused as the
/// cut would be. `doc` is not touched. A window that copies first asks this before and after the system clipboard takes the copy, to tell that nothing changed.
pub fn cut_takes(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<Arc<Shape>>, Problem> {
    // The cut itself, on a copy of the drawing that shares what it does not change, says what is refused.
    let split = crate::draw::protect::deletable_for(doc, page, ids, "cut")?;
    check_cut(doc, page, &split)?;
    let copy = cut_copy(doc, page, ids, &split)?;
    cut_remove(&mut doc.clone(), page, ids, &copy, &split)?;
    Ok(copy.0.paths.into_iter().filter_map(|path| doc.shape(&ShapeRef { owner: Owner::Page(page), path }).cloned()).collect())
}

/// The sheet with the cells of the ends in `ends` made constants of the values they hold.
fn unglued(sheet: &Arc<diacraft_doc::Sheet>, ends: (bool, bool)) -> Arc<diacraft_doc::Sheet> {
    let mut next = (**sheet).clone();
    for (end, x_cell, y_cell) in [(false, "BeginX", "BeginY"), (true, "EndX", "EndY")] {
        if !(if end { ends.1 } else { ends.0 }) {
            continue;
        }
        for name in [x_cell, y_cell] {
            let Some(held) = sheet.cell(name) else { continue };
            let value = held.value.clone().unwrap_or_else(|| diacraft_doc::Value::from_text("0"));
            let mut cell = Cell::constant(value);
            cell.unit = held.unit.clone().or_else(|| Some(Arc::from("IN")));
            // The cell is there, so the sheet has room for it.
            if next.set_cell(&CellAddr::direct(name), cell).is_err() {
                return Arc::clone(sheet);
            }
        }
    }
    Arc::new(next)
}

/// `raw` without the attribute `name`.
fn without(raw: &RawAttrs, name: &str) -> RawAttrs {
    if raw.get(name).is_none() { raw.clone() } else { RawAttrs::from_pairs(raw.iter().filter(|(n, _)| *n != name)) }
}

/// The attributes of `raw` a copy keeps.
fn copied_raw(raw: &RawAttrs) -> RawAttrs {
    NOT_COPIED.iter().fold(raw.clone(), |kept, name| without(&kept, name))
}

/// A copy of `shape` and everything inside it, with the `ID`s [`Ctx`] gives.
fn copy_shape(doc: &Document, shape: &Shape, ctx: &mut Ctx, depth: usize) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    // A deleted-member marker is no shape: the copy deletes the same member, with the marker as it is and no `ID` of its own.
    if shape.del {
        let mut copy = shape.clone();
        copy.raw = copied_raw(&shape.raw);
        return Ok(Arc::new(copy));
    }
    let id = ctx.next;
    ctx.next = ctx.next.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
    let mut copy = Shape { id, ..shape.clone() };
    if ctx.transfer {
        transfer::free_picture(&mut copy);
    }
    // A name of a group the copy has left is its number first, before the names of the shapes copied are changed.
    // On another page each tie to a shape that is not copied is taken out of the copy, and on every page one to a callout or a target that is not.
    let own = if ctx.other_page { crate::draw::container::among_copies(&shape.sheet, &ctx.ids) } else { Arc::clone(&shape.sheet) };
    let own = crate::draw::callouts::cut_uncopied(shape.id, &own, &ctx.ids)?;
    let source = if ctx.leaves.is_empty() { own } else { freeze_refs(&own, &ctx.leaves) };
    copy.sheet = remap_copy(&source, &ctx.stems, &ctx.ids, ctx.other_page);
    if let Some(ends) = ctx.unglue.get(&shape.id) {
        copy.sheet = unglued(&copy.sheet, *ends);
    }
    ctx.names.name(doc, &mut copy, shape.id);
    copy.raw = copied_raw(&shape.raw);
    // What an `.odg` shape keeps of its file goes with the copy, but for the names of its element and of the hyperlinks round it: a copy that held one would be a
    // second element with the same `xml:id`.
    copy.ext = diacraft_doc::ext_without_element_ids(&copy.ext);
    copy.master = shape.master.map(|m| ctx.masters.get(&m).copied().unwrap_or(m));
    if !shape.children.is_empty() {
        let members = shape.children.iter().map(|member| copy_shape(doc, member, ctx, depth + 1)).collect::<Result<Vec<_>, _>>()?;
        copy.children = ShapeList::from_vec(members);
    }
    Ok(Arc::new(copy))
}

/// `connect` for the copies `from` and `to`.
fn connect_between(connect: &Connect, from: u32, to: u32) -> Connect {
    Connect { from_sheet: from, to_sheet: to, ..connect.clone() }
}

/// Which end of a connector a `Connect` row's `FromCell` is at: `false` the begin, `true` the end.
fn end_of(from_cell: Option<&str>) -> Option<bool> {
    match from_cell {
        Some("BeginX" | "BeginY") => Some(false),
        Some("EndX" | "EndY") => Some(true),
        _ => None,
    }
}

/// The step of a paste or a duplicate with no place on page `page`, in drawing units: [`STEP_SHARE`] of the page's `PageWidth` as it is now, so an Auto Size page that
/// has grown steps wider. A page with no positive `PageWidth` steps as one [`WIDTH_WITHOUT_ONE`] wide on paper. A number too large to step by is refused where it is used.
pub(crate) fn paste_step(doc: &Document, page: u32) -> f64 {
    let width = Reader::new(doc).number(&SheetRef::Page(page), "PageWidth");
    let width = if width.is_finite() && width > 0.0 { width } else { WIDTH_WITHOUT_ONE * crate::draw::units_per_inch(doc, page) };
    STEP_SHARE * width
}

/// Pastes the clipboard on a page: new `ID`s above `above` and above every `ID` of the page. `route` is what brought them there.
pub fn paste_shapes(doc: &mut Document, page: u32, clip: &Clipboard, at: Placement, above: u32, route: PasteRoute) -> Result<Pasted, Problem> {
    paste_at_each(doc, page, clip, &[at], above, route)
}

/// [`paste_shapes`] at each of `places` in turn, as one paste: the page is scanned once, the masters are found once, and what follows the copies (holds, poses, links, containers, tags) is settled
/// once for them all. The copies stand in front in the order of `places`, `ids` names the top shapes of every copy in that order, and `created` counts them all.
pub(in crate::draw) fn paste_at_each(
    doc: &mut Document,
    page: u32,
    clip: &Clipboard,
    places: &[Placement],
    above: u32,
    route: PasteRoute,
) -> Result<Pasted, Problem> {
    paste_zoomed(doc, page, clip, places, above, route, DEFAULT_ZOOM)
}

/// [`paste_at_each`] at a gesture with `zoom` screen points to a paper inch.
fn paste_zoomed(
    doc: &mut Document,
    page: u32,
    clip: &Clipboard,
    places: &[Placement],
    above: u32,
    route: PasteRoute,
    zoom: f64,
) -> Result<Pasted, Problem> {
    let c = &*clip.contents;
    let found = scan::scan(doc, page, &HashSet::new())?;
    let across = transfer::pastes_across(route, c.foreign.is_none(), c.page, page);
    let elsewhere = route.transfers() || across;
    if c.foreign.is_none() && page != c.page && !elsewhere {
        page_ties::refuse_what_is_tied(c)?;
    }
    let going = if elsewhere { page_ties::going(c, route.takes_all())? } else { page_ties::Going::default() };
    let own = going.entries.as_deref().unwrap_or(&c.entries);
    let created = c
        .shapes
        .saturating_sub(going.left)
        .checked_mul(places.len())
        .filter(|n| found.count.saturating_add(*n) <= MAX_SHAPES_PER_PAGE)
        .ok_or_else(|| Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")))?;
    let first = new_id(&found, above)?;
    let scale = transfer::scale_between(doc, route, c.page, page)?;
    // A copy of this drawing's uses its masters; one from another drawing brings what it uses with it and names the drawing's.
    let mut adopted = c.foreign.as_deref().map(|foreign| adopt::adopt(doc, page, c, foreign)).transpose()?;
    let (masters, left_out) = if adopted.is_some() { (HashMap::new(), 0) } else { adopt::put_back(doc, &c.from, own, &c.masters)? };
    let arrived = adopted.as_mut().map(|a| c.objects.arriving(doc, &mut a.entries, route)).transpose()?;
    let entries: &[Entry] = adopted.as_ref().map_or(own, |a| a.entries.as_slice());
    let elsewhere_or_new = elsewhere || arrived.is_some();
    let with_objects =
        if page == c.page || elsewhere_or_new { arrived.as_ref().unwrap_or(&c.objects).give(doc, page, entries, elsewhere_or_new)? } else { None };
    let entries = with_objects.as_deref().unwrap_or(entries);
    // On another page, or from another drawing, a reference by `ID` to a shape not copied would reach another shape.
    let other_page = c.foreign.is_some() || page != c.page;
    let mut ctx = Ctx {
        ids: HashMap::new(),
        masters,
        unglue: HashMap::new(),
        next: first,
        other_page,
        transfer: elsewhere,
        leaves: HashSet::new(),
        names: Copies::new(page, plain_names(c)?),
        stems: instance_stems(c)?,
    };
    let mut made = Made::default();
    let copy = CopyOf { clip, entries, route, scale, scaling: paste_scale::scaling_of(doc, c, page, route), across, zoom };
    for at in places {
        put_copy(doc, page, &copy, *at, &mut ctx, &mut made)?;
    }
    let highest = ctx.next.saturating_sub(1);
    // Every copy of a shape held to a guide is released, one put where its original is too.
    let copied: HashSet<u32> = made.ids.iter().flat_map(|ids| ids.values().copied()).collect();
    crate::snap::hold::release_shapes(doc, page, &copied)?;
    carry_out(doc, page, &made.items, &made.from_a_group, &made.glued)?;
    paste_scale::rescale(doc, page, &copy, places, &made)?;
    // The copy of a linked shape is linked to the same row, and has the values the simulation gives that shape.
    beside_cells::give(doc, page, c, route, &made.ids, &mut made.notes)?;
    // A data graphic pasted with the shape it shows stands below the copy by formula again.
    crate::draw::data_graphic::reanchor(doc, page, &made.ids.iter().flat_map(|ids| ids.values().copied()).collect())?;
    // The copies of a container and its members have ties among themselves; a copy of a member alone has none to the container it was in, and joins the one it was put inside.
    // A loop among the copies is broken, and said.
    let untied = crate::draw::container::repair_copies(doc, page, &copied)?;
    let mut notes = going.notes;
    notes.extend(arrived.as_ref().and_then(HeldObjects::whole_documents_note));
    notes.extend((left_out > 0).then(|| crate::stencil::left_out_words(left_out, "its")));
    notes.append(&mut made.notes);
    notes.extend(adopted.as_ref().into_iter().flat_map(|a| a.notes.iter().cloned()));
    notes.extend(untied);
    notes.extend(copy.scaling.note().map(str::to_owned));
    arrive_copies(doc, page, c, &copy, &made, &mut notes)?;
    // The connectors among the copies, and those they cross, jump as the page's rule has it; a master keeps what was copied.
    if route != PasteRoute::Master {
        crate::draw::jumps::refresh_arrived(doc, page, &made.top_ids)?;
    }
    Ok(Pasted { ids: made.top_ids, created, highest, notes })
}

/// Puts one copy of the clipboard on page `page` at `at`, on top and in order, with the rows that glue its own shapes. `ctx` numbers it and names it; what is left to settle goes to `made`.
fn put_copy(doc: &mut Document, page: u32, copy: &CopyOf<'_>, at: Placement, ctx: &mut Ctx, made: &mut Made) -> Result<(), Problem> {
    let c = &*copy.clip.contents;
    // A paste that is scaled puts the copies where they were, and then takes them to their places with their sizes.
    let shift = if copy.scaling.beyond() { (0.0, 0.0) } else { copy.clip.shift_for(at, 1.0)? };
    ctx.ids.clear();
    ctx.unglue.clear();
    // The `ID`s, in the order the copies are made in.
    let first_top = made.top_ids.len();
    let mut numbered = ctx.next;
    for entry in copy.entries {
        made.top_ids.push(numbered);
        each_shape(&entry.shape, |s| {
            if !s.del {
                ctx.ids.entry(s.id).or_insert(numbered);
                numbered = numbered.checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))?;
            }
            Ok(())
        })?;
    }
    let rows = glue_within(c, ctx);
    let glued: HashSet<(u32, bool)> = rows.iter().filter_map(|r| Some((r.from_sheet, end_of(r.from_cell.as_deref())?))).collect();
    let mut copies: Vec<Arc<Shape>> = Vec::with_capacity(copy.entries.len());
    for entry in copy.entries {
        ctx.leaves = entry.leaves.iter().copied().collect();
        copies.push(copy_shape(doc, &entry.shape, ctx, 0)?);
    }
    let copies = transfer::carry_layers(doc, (copy.route, copy.across), page, c, copies, &mut made.notes)?;
    // Onto the page: on top, in order.
    let start = doc.page(page).map_or(0, |p| p.shapes.len());
    {
        let p = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
        for shape in copies {
            p.push_shape(shape);
        }
        for row in &rows {
            p.connects.push(row.clone());
        }
    }
    let top_ids = made.top_ids.get(first_top..).unwrap_or_default();
    let (items, from_a_group) = carries(doc, page, start, copy.entries, top_ids, shift, transfer::carried_scale(copy.scale, copy.scaling.beyond()))?;
    made.items.extend(items);
    made.from_a_group.extend(from_a_group);
    made.glued.extend(glued);
    made.ids.push(std::mem::take(&mut ctx.ids));
    Ok(())
}

/// The glue that stays between the copies of one paste, and in `ctx.unglue` the ends left as plain points.
fn glue_within(c: &Contents, ctx: &mut Ctx) -> Vec<Connect> {
    let mut rows: Vec<Connect> = Vec::new();
    for connect in &c.connects {
        match (ctx.ids.get(&connect.from_sheet), ctx.ids.get(&connect.to_sheet)) {
            (Some(from), Some(to)) => rows.push(connect_between(connect, *from, *to)),
            (Some(_), None) => {
                if let Some(end) = end_of(connect.from_cell.as_deref()) {
                    let ends = ctx.unglue.entry(connect.from_sheet).or_default();
                    if end {
                        ends.1 = true;
                    } else {
                        ends.0 = true;
                    }
                }
            }
            _ => {}
        }
    }
    rows
}

/// The copies to carry, put on page `page` from place `start` on, and for each whether it came out of a group (its pose cells, and the cells of it that carry a point between frames,
/// are then worked out whatever was written). The copies are moved by `shift`, copies to a page with `scale` times as many drawing units to the paper inch keep their place on paper as
/// one ([`transfer::on_paper`]), and a member copied alone is carried out of its groups: one map for each.
fn carries(
    doc: &Document,
    page: u32,
    start: usize,
    entries: &[Entry],
    top_ids: &[u32],
    shift: (f64, f64),
    scale: f64,
) -> Result<(Vec<Lift>, Vec<bool>), Problem> {
    let place = |k: usize| -> Result<ShapeRef, Problem> {
        let path = u32::try_from(start.saturating_add(k)).map_err(|_| Problem::failed("too many shapes"))?;
        Ok(ShapeRef { owner: Owner::Page(page), path: vec![path] })
    };
    // Where the copies' pins are on the page, read only for a page of another drawing scale.
    let mut pins: Vec<(f64, f64)> = Vec::new();
    if scale != 1.0 {
        let reader = Reader::new(doc);
        for (k, entry) in entries.iter().enumerate() {
            let pin = reader.pose(&SheetRef::Shape(place(k)?)).pin;
            pins.push(entry.lifted_by.map_or(pin, |map| map.apply(pin)));
        }
    }
    let onto = transfer::on_paper(&pins, scale)?.then(&Affine::translation(shift.0, shift.1));
    let mut items: Vec<Lift> = Vec::new();
    let mut from_a_group: Vec<bool> = Vec::new();
    for (k, entry) in entries.iter().enumerate() {
        if entry.lifted_by.is_none() && shift == (0.0, 0.0) && scale == 1.0 {
            continue;
        }
        let by = entry.lifted_by.map_or(onto, |map| map.then(&onto));
        items.push(Lift { id: top_ids.get(k).copied().unwrap_or(0), at: place(k)?, by });
        from_a_group.push(entry.lifted_by.is_some());
    }
    Ok((items, from_a_group))
}

/// Moves the shapes of `items` by their maps, keeping the ends in `glued`, and settles the cells that moved; `from_a_group` says which
/// came out of a group, whose pose and frame cells are then worked out whatever was written.
fn carry_out(doc: &mut Document, page: u32, items: &[Lift], from_a_group: &[bool], glued: &HashSet<(u32, bool)>) -> Result<(), Problem> {
    let written = lift(doc, items, glued)?;
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    for (place, item) in items.iter().enumerate() {
        let sheet = SheetRef::Shape(item.at.clone());
        changed.extend(written.get(place).into_iter().flatten().map(|name| (sheet.clone(), CellAddr::direct(name))));
        if from_a_group.get(place).copied().unwrap_or(false) {
            changed.extend(POSE_CELLS.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
            if let Some(shape) = doc.shape(&item.at) {
                changed.extend(frame_cells(&shape.sheet).into_iter().map(|addr| (sheet.clone(), addr)));
            }
        }
    }
    settle_carried(doc, None, page, &diacraft_calc::Changes { cells: changed, ..diacraft_calc::Changes::default() })
}

/// Copies shapes and pastes them on the same page at once, each `offset` away (drawing units): the clipboard is not used.
pub(crate) fn duplicate_shapes(doc: &mut Document, page: u32, ids: &[u32], offset: (f64, f64), above: u32) -> Result<Pasted, Problem> {
    duplicate_shapes_at(doc, page, ids, offset, above, DEFAULT_ZOOM)
}

/// [`duplicate_shapes`] at a gesture with `zoom` screen points to a paper inch.
pub(crate) fn duplicate_shapes_at(doc: &mut Document, page: u32, ids: &[u32], offset: (f64, f64), above: u32, zoom: f64) -> Result<Pasted, Problem> {
    let clip = copy_shapes(doc, page, ids)?;
    paste_zoomed(doc, page, &clip, &[Placement::Offset(offset.0, offset.1)], above, PasteRoute::Duplicate, zoom)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/copy/clipboard/tests.rs"]
mod tests;
