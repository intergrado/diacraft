//! The tables of `.odg` drawings behind every edit: a table is moved and resized as one thing, and its members stay what the file's table has.
//!
//! A table is a marked group (`docs/diacraft-format.md` 3.15). After an edit, each marked group that changed is held to these rules: the same members in the same order, each the same but for its
//! words and for what a resize of the group works out, and the group's own fill, line and words as they were. A group that keeps them is stamped again; an edit that does not is refused in words.
//! A table whose words or size changed then has its rows worked out anew.

mod attach;
mod cell_at;
mod columns;
mod geometry;
mod lines;
mod member;
mod names;
mod need;
pub(crate) mod opening;
mod refused;
mod rescaled;
mod resized;
mod rows;
pub(crate) mod ungroup;

pub use self::cell_at::table_cell_at;
pub use self::names::{TableCell, is_table, table_cell, table_cells};

pub(crate) use self::names::table_places;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

pub(crate) use self::geometry::frame_of;
use self::member::Change;
pub(crate) use self::need::of as need_of;
pub(crate) use self::opening::lay_by_words;
pub(crate) use self::refused::Refused;
pub(crate) use self::rescaled::rescaled;
pub(crate) use self::rows::reflow;
use crate::draw::page_index;
use diacraft_doc::{
    CellAddr, Document, HeldGroup, MAX_SHAPE_DEPTH, MemberMark, Owner, Page, Shape, ShapeList, ShapeRef, TableMark, TextPart, looks_stamp,
    words_stamp,
};
use diacraft_odg::table::fold::without_table;

/// The cells of a table's group that draw something of its own, which its members draw instead, and those that say how it is picked and drawn.
const OWN_LOOK: [&str; 14] = [
    "FillPattern",
    "FillForegnd",
    "FillBkgnd",
    "FillForegndTrans",
    "FillBkgndTrans",
    "LinePattern",
    "LineColor",
    "LineWeight",
    "LineColorTrans",
    "ShdwPattern",
    "BeginArrow",
    "EndArrow",
    "SelectMode",
    "DisplayMode",
];

/// The cells of a table's group that place words of its own, which it has none of.
const OWN_WORDS: [&str; 7] = ["TxtPinX", "TxtPinY", "TxtWidth", "TxtHeight", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

/// A table whose words or size an edit changed, so that its rows may grow or shrink.
#[derive(Debug)]
pub(crate) struct Changed {
    pub page: u32,
    pub table: u32,
    /// The `ID`s of the cells whose words changed.
    pub words: HashSet<u32>,
    /// The table has another width or height.
    pub resized: bool,
}

/// The look through the changed shapes of one page.
struct Look<'a, 'b> {
    /// The changed shapes of the page as it was, members too, by `ID`.
    was: HashMap<u32, &'a Arc<Shape>>,
    page: u32,
    changed: &'b mut Vec<Changed>,
}

/// What an edit left of one table: the group with its stamps, and what of its words and size changed.
struct Held {
    stamped: Option<Arc<Shape>>,
    words: Vec<u32>,
    resized: bool,
}

/// What the members of a table went through.
struct Members {
    /// The group with the lines as they were, when an edit gave them rows for words they have not.
    group: Option<Shape>,
    /// The `ID`s of the cells whose words changed.
    words: Vec<u32>,
}

impl<'a> Look<'a, '_> {
    fn remember(&mut self, shape: &'a Arc<Shape>, depth: usize) {
        self.was.insert(shape.id, shape);
        if depth < MAX_SHAPE_DEPTH {
            for member in shape.children.iter() {
                self.remember(member, depth.saturating_add(1));
            }
        }
    }

    /// `shapes` with what the rules write; `None` when they write nothing. `changed` are the shapes of the list to look at, each with its place.
    fn list<'s>(
        &mut self,
        shapes: &ShapeList,
        changed: impl Iterator<Item = (usize, &'s Arc<Shape>)>,
        depth: usize,
    ) -> Result<Option<ShapeList>, Refused> {
        let mut out: Option<ShapeList> = None;
        for (at, shape) in changed {
            if let Some(new) = self.shape(shape, depth)? {
                let _ = out.get_or_insert_with(|| shapes.clone()).set(at, new);
            }
        }
        Ok(out)
    }

    /// One changed shape: a table's group, or a group that may hold one.
    fn shape(&mut self, shape: &Arc<Shape>, depth: usize) -> Result<Option<Arc<Shape>>, Refused> {
        // A table's own members are not looked at here, so one that is met stands in no table, as after Ungroup: it is an ordinary shape from then on.
        if shape.ext.get().is_some_and(|data| MemberMark::of(&data.odf).is_some()) {
            return Ok(Some(Arc::new(marked_with(shape, None))));
        }
        let was = self.was.get(&shape.id).copied();
        if was.is_some_and(|was| Arc::ptr_eq(was, shape)) {
            return Ok(None);
        }
        let mark_of = |shape: &Shape| shape.ext.get().and_then(|data| TableMark::of(&data.odf));
        let had = was.filter(|was| mark_of(was).is_some());
        match (had, mark_of(shape)) {
            (Some(was), Some(mark)) => {
                let held = held(was, shape, &mark)?;
                if !held.words.is_empty() || held.resized {
                    self.changed.push(Changed { page: self.page, table: shape.id, words: held.words.into_iter().collect(), resized: held.resized });
                }
                Ok(held.stamped)
            }
            // The shape that was a table is here still, and is one no more.
            (Some(_), None) => Err(Refused::OwnLook),
            // A table new to the page (a paste) is taken as it is when its stamps hold, and is an ordinary group when they do not.
            (None, Some(mark)) => Ok(pasted(shape, &mark)),
            (None, None) if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() => {
                let children = self.list(&shape.children, shape.children.iter().enumerate(), depth.saturating_add(1))?;
                Ok(children.map(|children| Arc::new(Shape { children, ..Shape::clone(shape) })))
            }
            (None, None) => Ok(None),
        }
    }
}

/// Holds the tables of `next` that the edit changed to the rules above, and stamps again those the edit resized. Only the chunks of a page's list that the edit changed are looked at.
/// The answer is the tables whose words or size changed, which [`reflow`] gives their rows.
pub(crate) fn follow(next: &mut Document, before: &Document) -> Result<Vec<Changed>, Refused> {
    let mut tables: Vec<Changed> = Vec::new();
    let mut changed: Vec<(usize, Arc<Page>)> = Vec::new();
    for (at, page) in next.pages.iter().enumerate() {
        let was = page_before(before, at, page);
        if was.is_some_and(|was| Arc::ptr_eq(was, page)) {
            continue;
        }
        let empty = ShapeList::new();
        let old = was.map_or(&empty, |was| &was.shapes);
        let mut look = Look { was: HashMap::new(), page: page.id, changed: &mut tables };
        for (_, shape) in of_other_chunks(old, &page.shapes) {
            look.remember(shape, 0);
        }
        if let Some(shapes) = look.list(&page.shapes, of_other_chunks(&page.shapes, old), 0)? {
            changed.push((at, Arc::new(Page { shapes, ..Page::clone(page) })));
        }
    }
    for (at, page) in changed {
        // The place is one of the list's own, so it is there to be set.
        let _ = next.pages.set(at, page);
    }
    attach::refuse_on_cells(next, before)?;
    Ok(tables)
}

/// The tables of `next` whose cells show another field text than in `before`.
pub(crate) fn fields_changed(before: &Document, next: &Document) -> Vec<(u32, u32)> {
    let mut tables: HashSet<(u32, u32)> = HashSet::new();
    for page in crate::draw::sheet::changed_pages(before, next) {
        crate::draw::fields::each_changed_shape(before, next, page, &mut |path, was, now| {
            if !field_text_changed(was, now) {
                return;
            }
            let Some((_, above)) = path.split_last() else { return };
            let at = ShapeRef { owner: Owner::Page(page), path: above.to_vec() };
            let Some(table) = next.shape(&at) else { return };
            if table.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some() {
                tables.insert((page, table.id));
            }
        });
    }
    let mut out: Vec<(u32, u32)> = tables.into_iter().collect();
    out.sort_unstable();
    out
}

/// Whether a field of `now` shows another text than in `was`.
fn field_text_changed(was: &Shape, now: &Shape) -> bool {
    fn parts(shape: &Shape) -> &[TextPart] {
        shape.text.as_ref().map_or(&[], |text| text.parts.as_slice())
    }
    let (was, now) = (parts(was), parts(now));
    was.len() == now.len()
        && was.iter().zip(now).any(|(was, now)| match (was, now) {
            (TextPart::Fld { ix: was_ix, text: was }, TextPart::Fld { ix: now_ix, text: now }) => was_ix == now_ix && was != now,
            _ => false,
        })
}

/// The page of `before` that `page`, at place `at` now, was.
fn page_before<'a>(before: &'a Document, at: usize, page: &Page) -> Option<&'a Arc<Page>> {
    before.pages.get(at).filter(|was| was.id == page.id).or_else(|| before.pages.iter().find(|was| was.id == page.id))
}

/// The shapes of `list` that stand in a chunk `other` does not share, each with its place: those an edit may have changed. Nothing else of the list is read.
fn of_other_chunks<'a>(list: &'a ShapeList, other: &ShapeList) -> impl Iterator<Item = (usize, &'a Arc<Shape>)> {
    let shared: HashSet<usize> = other.chunk_arcs().iter().map(|chunk| Arc::as_ptr(chunk).addr()).collect();
    let placed = list.chunk_arcs().iter().scan(0_usize, |next, chunk| {
        let start = *next;
        *next = next.saturating_add(chunk.len());
        Some((start, chunk))
    });
    placed
        .filter(move |(_, chunk)| !shared.contains(&Arc::as_ptr(chunk).addr()))
        .flat_map(|(start, chunk)| chunk.iter().enumerate().map(move |(at, shape)| (start.saturating_add(at), shape)))
}

/// The group of a table that is new to its page, without its mark when its members are not the ones the mark stamped.
fn pasted(group: &Arc<Shape>, mark: &TableMark) -> Option<Arc<Shape>> {
    let members = || group.children.iter().map(|member| &**member);
    if mark.looks == looks_stamp(members()) && mark.words == words_stamp(members()) {
        return None;
    }
    let mut group = marked_with(group, None);
    for at in 0..group.children.len() {
        let member = group.children.get(at).cloned();
        if let Some(member) = member.filter(|member| member.ext.get().is_some_and(|data| MemberMark::of(&data.odf).is_some())) {
            let stripped = Arc::new(marked_with(member.as_ref(), None));
            // The place is one of the list's own, so it is there to be set.
            let _ = group.children.set(at, stripped);
        }
    }
    Some(Arc::new(group))
}

/// `group` with `mark` in the place of the one it has.
fn marked_with(group: &Shape, mark: Option<&TableMark>) -> Shape {
    let mut group = group.clone();
    let data = group.ext.make_mut();
    data.odf.held.retain(|held| held.group != HeldGroup::Table);
    if let Some(mark) = mark {
        data.odf.held.extend(mark.held());
    }
    group.ext.tidy();
    group
}

/// The table's group `now`, which was `was`: refused when it is not the same table, and stamped again when the values of its members changed.
fn held(was: &Shape, now: &Arc<Shape>, mark: &TableMark) -> Result<Held, Refused> {
    let moved_words = OWN_WORDS.iter().any(|name| !member::same_cell(was.sheet.cell(name), now.sheet.cell(name)));
    // Words on the group itself, or rows that say how they would look, are drawn nowhere.
    if was.text != now.text || moved_words || !member::same_words(was, now) {
        return Err(Refused::OwnWords(now.id));
    }
    if OWN_LOOK.iter().any(|name| was.sheet.cell(name) != now.sheet.cell(name)) {
        return Err(Refused::OwnLook);
    }
    let (old, new) = (was.children.len(), now.children.len());
    if new > old {
        return Err(Refused::ShapeAdded);
    }
    if new < old {
        return Err(Refused::CellMoved);
    }
    let layers = |shape: &Shape| shape.sheet.cell("LayerMember").cloned();
    // A cell takes the layers of its table and none of its own.
    let own_layers =
        was.children.iter().zip(now.children.iter()).any(|(was, member)| {
            !member::same_cell(was.sheet.cell("LayerMember"), member.sheet.cell("LayerMember")) && layers(member) != layers(now)
        });
    if own_layers {
        return Err(Refused::OnCell(now.id));
    }
    let checked = members_checked(was, now)?;
    let resized = ["Width", "Height"].iter().any(|name| (geometry::number(was, name) - geometry::number(now, name)).abs() > 1e-9);
    let layered = on_its_layers(checked.group.as_ref().unwrap_or(now));
    let group = layered.or(checked.group);
    let now: &Shape = group.as_ref().unwrap_or(now);
    let members = || now.children.iter().map(|member| &**member);
    let stamped = TableMark { looks: looks_stamp(members()), words: words_stamp(members()), ..mark.clone() };
    let stamped = if stamped == *mark { group.map(Arc::new) } else { Some(Arc::new(marked_with(now, Some(&stamped)))) };
    Ok(Held { stamped, words: checked.words, resized })
}

/// Each member of `now` against the one of `was`: a cell may take other words and looks of words, and nothing else of a member changes.
fn members_checked(was: &Shape, now: &Shape) -> Result<Members, Refused> {
    let mut out = Members { group: None, words: Vec::new() };
    for (at, (was, new)) in was.children.iter().zip(now.children.iter()).enumerate() {
        if Arc::ptr_eq(was, new) {
            continue;
        }
        match member::changed(was, new) {
            Change::None => {}
            Change::Place => return Err(Refused::CellMoved),
            Change::Look => return Err(if member::is_lines(new) { Refused::OwnLook } else { Refused::CellLook }),
            // A format given to the whole table reaches the lines, which have no words: the rows it left are taken back.
            Change::Words if member::is_lines(new) && was.text == new.text => {
                let _ = out.group.get_or_insert_with(|| now.clone()).children.set(at, Arc::clone(was));
            }
            Change::Words if member::is_lines(new) => return Err(Refused::OwnLook),
            Change::Words => out.words.push(new.id),
        }
    }
    Ok(out)
}

/// `group` with each member on the layers of the group; `None` when they are on them already.
fn on_its_layers(group: &Shape) -> Option<Shape> {
    let of_table = group.sheet.cell("LayerMember");
    let mut layered: Option<Shape> = None;
    for (at, member) in group.children.iter().enumerate() {
        if member::same_cell(member.sheet.cell("LayerMember"), of_table) {
            continue;
        }
        let mut member = Shape::clone(member);
        // The counted sheet moves what the shape holds among its cells, and DiaCraft does not read, with the cell.
        let mut sheet = member.counted_sheet();
        match of_table {
            // (A cell more than a sheet may hold is refused, and the member keeps the layers it had.)
            Some(cell) => {
                let _ = sheet.set_cell(&CellAddr::direct("LayerMember"), cell.clone());
            }
            None => {
                sheet.remove_cell(&CellAddr::direct("LayerMember"));
            }
        }
        // The place is one of the list's own, so it is there to be set.
        let _ = layered.get_or_insert_with(|| group.clone()).children.set(at, Arc::new(member));
    }
    layered
}

/// Whether `shape` is a table or one of its members.
pub(crate) fn of_a_table(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| TableMark::of(&data.odf).is_some() || MemberMark::of(&data.odf).is_some())
}

/// Why no words can be typed on `shape`, a table or the lines of one; `None` for a cell, and for any other shape.
pub(crate) fn words_refusal(shape: &Shape) -> Option<Refused> {
    let data = shape.ext.get()?;
    if TableMark::of(&data.odf).is_some() {
        return Some(Refused::OwnWords(shape.id));
    }
    matches!(MemberMark::of(&data.odf), Some(MemberMark::Lines)).then_some(Refused::OwnLook)
}

/// The table that holds the cell at `at`, when `at` is one.
pub(crate) fn table_above(doc: &Document, at: &ShapeRef) -> Option<ShapeRef> {
    let (_, above) = at.path.split_last().filter(|(_, above)| !above.is_empty())?;
    let table = ShapeRef { owner: at.owner, path: above.to_vec() };
    doc.shape(&table)?.ext.get().and_then(|data| TableMark::of(&data.odf))?;
    Some(table)
}

/// The table that holds shape `id` of `page` as a member, and `id` itself for any other shape: what a connector end let go on a cell in the window is glued to.
pub fn table_holding(doc: &Document, page: u32, id: u32) -> u32 {
    let found = || {
        let at = page_index::find_shape(doc, page, id)?;
        let mut list = &doc.page(page)?.shapes;
        let (_, above) = at.path.split_last()?;
        for &index in above {
            let shape = list.get(usize::try_from(index).ok()?)?;
            if shape.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some() {
                return Some(shape.id);
            }
            list = &shape.children;
        }
        None
    };
    found().unwrap_or(id)
}

/// Whether one of the shapes `ids` of `page`, members of groups too, is a table.
pub fn any_table(doc: &Document, page: u32, ids: &[u32]) -> bool {
    if ids.is_empty() {
        return false;
    }
    let ids: HashSet<u32> = ids.iter().copied().collect();
    doc.page(page).is_some_and(|page| {
        page.shapes
            .walk()
            .to_depth(MAX_SHAPE_DEPTH)
            .any(|(shape, _)| ids.contains(&shape.id) && shape.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some())
    })
}

/// Every table of `doc` as an ordinary group: the mark and the markup of its file's table are gone. → how many there were.
pub(crate) fn make_ordinary(doc: &mut Document) -> usize {
    let mut made = 0;
    let pages: Vec<(usize, Arc<Page>)> = doc
        .pages
        .iter()
        .enumerate()
        .filter_map(|(at, page)| ordinary_list(&page.shapes, 0, &mut made).map(|shapes| (at, Arc::new(Page { shapes, ..Page::clone(page) }))))
        .collect();
    for (at, page) in pages {
        let _ = doc.pages.set(at, page);
    }
    made
}

/// `shapes` with each table made an ordinary group, members of groups too; `None` when there is none.
fn ordinary_list(shapes: &ShapeList, depth: usize, made: &mut usize) -> Option<ShapeList> {
    let mut out: Option<ShapeList> = None;
    for (at, shape) in shapes.iter().enumerate() {
        let new = if shape.ext.get().and_then(|data| TableMark::of(&data.odf)).is_some() {
            *made = made.saturating_add(1);
            Some(without_table(shape))
        } else if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            ordinary_list(&shape.children, depth.saturating_add(1), made).map(|children| Shape { children, ..Shape::clone(shape) })
        } else {
            None
        };
        if let Some(new) = new {
            let _ = out.get_or_insert_with(|| shapes.clone()).set(at, Arc::new(new));
        }
    }
    out
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/tables/tests.rs"]
mod tests;
