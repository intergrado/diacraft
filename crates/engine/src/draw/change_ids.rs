//! Change Shape gives each shape it changes a new `ID`, and what reached the old shape by its `ID` reaches the new one, in the same edit
//! (census answer (a) and (g), and the project rule for the rest until the census reads it).
//!
//! `change_shapes` (`draw/change.rs`) makes each change with the shape keeping its `ID`, and gives the new `ID`s in one step at the end ([`renumber`]): no evaluation in
//! between reads a reference to an `ID` that is gone, and the recalculation after the step works every cell out against the new `ID`s. Each thing that follows the `ID` is a
//! function of its own, so that a rule the census reads otherwise changes that function alone:
//!
//! * [`give_ids`]: each changed shape takes its new `ID` where it is (its place in the drawing order and its layers stay);
//! * [`page_formulas`]: **one walk of the page** rewrites each `Sheet.<old>!` of a formula of the page (every shape, its members, the page's sheet) to `Sheet.<new>!`, and each
//!   `Pages[<this page>]!Sheet.<old>!` too, by the text rules (`remap.rs`): the glue of a connector (`PAR(PNT(Sheet.<id>!Connections.X1,..))`,
//!   `_XFTRIGGER(Sheet.<id>!EventXFMod)`, a line glued to a line), the ties of containers, lists and callouts on both sides (`Relationships`, each call in its order), the
//!   fields and data graphics that read the shape, and the members that read their group. **A reference by name to a changed shape, `<old name>!`, names it by its new name**
//!   (census answer (c): `Rectangle!Width` became `Ellipse!Width`), where the name reached that shape: a name is looked for among the peers of the shape whose formula
//!   it is, by `NameU` or else `Name`, the first peer of the name winning ([`resolved_names`]). Text in a string or a quoted name, and a `Sheet.<id>`
//!   of another page, are kept. A name written as `Pages[<this page>]!<old name>!` follows too: the page it names is this one, and the name is looked for among the shapes of the
//!   page's top level. **The `<name>.<id>!` form** reaches the shape whose whole name it is, whatever its `ID`, else the shape of that name and `ID` (   calc `refs.rs` `peer_place`).
//!   It follows the changed shape it reached: as the new name when the shape took one, and, read by name and `ID`, with the new `ID` when the name
//!   stays. A name is written as it is where it reads bare, else in single quotes ([`name_text`]); **where what is written would read another shape** (another shape holds that name,
//!   or that name and new `ID` as its whole name), it is `Sheet.<new ID>` ([`Level::written`]). **A qualifier is read as the calculation reads it** (`diacraft_calc::shape_name_of`): the
//!   names of all its segments, joined by points, are the name, so `'Big disc.v2'`, `Big disc.v2` and `A.B.7` are told alike; the name before the last point and the digits after it are
//!   the name and `ID`. **An instance with no name of its own** is read by its master's stem and its `ID` (`Disc.7!`, R67 step 3) when no shape is read by the first two steps; its
//!   `Move::stem` is the stem it had, and what read it names it `Sheet.<new ID>` ([`InstanceScan`]);
//! * [`glue_rows`]: the page's `Connect` rows name the new `ID`s, as a connector's (`from_sheet`) or as the shape it is glued to (`to_sheet`);
//! * [`other_pages`]: a cell of every other page whose formula names a changed shape by `Pages[<the page>]!Sheet.<old>!` or by `Pages[<the page>]!<its name>!` (a shape of the
//!   page's top level) **is made the constant of the value it had** (census
//!   answer (c): the reference's formula became its literal value, with no reference and no error), as `remap::freeze_refs` makes a cell that names a shape that
//!   went (a cell with no cached value keeps its formula). The page is named as the calculation finds it (`calc/src/names.rs`): by `NameU` or `Name`, the first page with
//!   it, and a number by `NameU` alone. The document's sheet, the styles and the masters are not read (no rule says what becomes of them, and none of DiaCraft's own
//!   writes such a formula). A formula of the changed shape's own page that names its page by `Pages[..]`, by `Sheet.<id>` or by name, is rewritten with the rest of the page
//!   (not measured);
//! * [`comment_anchors`]: a comment on a changed shape is on the new one.
//! * [`follow_by_id`]: a shape a person renames keeps its `ID`, and every formula that read it by a name reads it by `Sheet.<ID>`.
//! * [`follow_names`]: the Org Chart's swaps keep the `ID`s ([`super::change::change_shapes_keeping_ids`]) and give an automatic name again: what named a position by its old name,
//!   on any page, names the new one (nothing is made a value: the `ID` is kept);
//! * [`Follow::cell`]: a cell read of the old shape before the change and written after the renumbering (its shape data, the cells the new master's `ReplaceCopyCells` names)
//!   names the changed shapes as the walk of the page would have made it ([`renumber`] hands it back).
//!
//! **What it costs.** One walk of each page whatever the number of shapes changed, one read of each level that holds a changed shape (its names), a test of each formula's text
//! before anything is read of it (`sheet.`, a `!` where a name changed, a `.<digits>!` where an `ID` did, and `pages[` on the other pages), a lookup for each reference found, one pass over the page's `Connect`
//! rows and one over the comments. A sheet, the list of rows and a chunk of comments are
//! copied only when something in them changes.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Page, Shape, ShapeList, ShapeRef, Sheet,
};
use diacraft_formula::{Index, Qualifier, Segment};
use diacraft_sort::SharedSort as _;

use super::remap::{cells, frozen, may_name_by_id, qualifier_end, sheet_at, sheet_refs, splice, with_cells};
use super::{Problem, page_mut, shape_mut};

/// The longest `ID` in digits (`u32::MAX` has ten).
const MAX_DIGITS: usize = 10;

/// A shape a change replaced: where it is, the `ID` it had and the one it takes, and the name a formula reached it by before the change (its `NameU`, else its `Name`). The shape
/// at `at` holds the new name already. A shape with no name of its own, an instance of a master, was read by its master's stem and its `ID`: `stem` is that stem, as it was
/// before the change.
pub(super) struct Move {
    pub(super) at: ShapeRef,
    pub(super) was: u32,
    pub(super) now: u32,
    pub(super) name: Option<Arc<str>>,
    pub(super) stem: Option<Arc<str>>,
}

/// The stem of the master of a shape that has no name of its own (what `<stem>.<ID>!` reads it by); `None` for a shape with a name, or none of a master.
pub(super) fn stem_of(doc: &Document, shape: &Shape) -> Option<Arc<str>> {
    if shape.name_u.is_some() || shape.name.is_some() {
        return None;
    }
    diacraft_calc::master_stem(doc.master(shape.master?)?)
}

/// What the changed shapes of page `page` are named by after [`renumber`], for a formula read before it and written after it.
pub(super) struct Follow {
    page: u32,
    map: HashMap<u32, u32>,
    names: PageNames,
    reached: Reached,
}

impl Follow {
    /// Makes the formula of a cell of the shape at `at` that was read before the change name the changed shapes by their new `ID`s and names.
    pub(super) fn cell(&self, at: &ShapeRef, cell: &mut Cell) {
        let FormulaSlot::Local(formula) = &cell.formula else { return };
        let peers = at.path.split_last().and_then(|(_, parent)| self.reached.get(parent));
        if let Some(source) = followed(&formula.source, self.page, &self.map, &self.names, peers, self.reached.get(&Vec::new())) {
            cell.formula = Cell::with_formula(&source, None).formula;
        }
    }
}

/// Gives the shapes `moves` names their new `ID`s, and makes everything listed in the module's documentation name them. `None` when there is nothing to give.
pub(super) fn renumber(doc: &mut Document, page: u32, moves: &[Move]) -> Result<Option<Follow>, Problem> {
    if moves.is_empty() {
        return Ok(None);
    }
    let map: HashMap<u32, u32> = moves.iter().map(|m| (m.was, m.now)).collect();
    let reached = resolved_names(doc, page, moves)?;
    give_ids(doc, page, moves)?;
    let names = PageNames::of(doc);
    page_formulas(doc, page, &map, &names, &reached)?;
    glue_rows(doc, page, &map)?;
    other_pages(doc, page, &map, &names, reached.get(&Vec::new()))?;
    comment_anchors(doc, page, &map);
    Ok(Some(Follow { page, map, names, reached }))
}

/// Makes the formulas that named a shape of `moves` by its name name it by the name it has now, for a swap that keeps the `ID`s (the Org Chart's):
/// one walk of the page and of each other page, and none where no name changed. A shape keeps its `ID`, so a formula of another page still reaches it, and takes the new name.
pub(super) fn follow_names(doc: &mut Document, page: u32, moves: &[Move]) -> Result<(), Problem> {
    let renamed = moves.iter().any(|m| {
        let now = doc.shape(&m.at).and_then(|shape| shape.name_u.as_ref().or(shape.name.as_ref()));
        m.name.is_some() && now != m.name.as_ref()
    });
    if !renamed {
        return Ok(());
    }
    let reached = resolved_names(doc, page, moves)?;
    rename_formulas(doc, page, &reached)
}

/// The formulas of the page, and of the other pages by `Pages[..]`, name each shape `reached` holds as it says.
fn rename_formulas(doc: &mut Document, page: u32, reached: &Reached) -> Result<(), Problem> {
    let names = PageNames::of(doc);
    let none = HashMap::new();
    page_formulas(doc, page, &none, &names, reached)?;
    let others: Vec<u32> = doc.pages.iter().map(|p| p.id).filter(|id| *id != page).collect();
    for on in others {
        let hits = walk(doc, on, |_, sheet| sheet_rewritten(sheet, page, &none, &names, None, reached.get(&Vec::new())))?;
        write_sheets(doc, on, hits)?;
    }
    Ok(())
}

/// Makes every formula of the drawing that read the shape of `moved` by its name, or by its master's stem and `ID`, read it by `Sheet.<ID>`; the shape holds its
/// new name already. `captured` is a whole name the shape takes and the `ID` of the shape of its level that read by it before: what read that shape goes on reading it by `Sheet.<ID>`.
/// The document's sheet and the styles are read too, which name a shape of a page by `Pages[..]`.
pub(super) fn follow_by_id(doc: &mut Document, page: u32, moved: &Move, captured: Option<(Arc<str>, u32)>) -> Result<(), Problem> {
    let parent = moved.at.path.split_last().map(|(_, parent)| parent.to_vec()).unwrap_or_default();
    let mut reached = resolved_names(doc, page, std::slice::from_ref(moved))?;
    let level = reached.entry(parent).or_default();
    level.by_sheet_id = true;
    if let Some((name, id)) = captured {
        level.renames = true;
        level.captured.insert(name, id);
    }
    rename_formulas(doc, page, &reached)?;
    let names = PageNames::of(doc);
    let none = HashMap::new();
    let top = reached.get(&Vec::new());
    let next = |sheet: &Arc<Sheet>| sheet_rewritten(sheet, page, &none, &names, None, top);
    if let Some(sheet) = next(&doc.sheet) {
        doc.sheet = sheet;
    }
    let styles: Vec<(usize, Arc<Sheet>)> = doc.styles.iter().enumerate().filter_map(|(at, style)| next(&style.sheet).map(|s| (at, s))).collect();
    for (at, sheet) in styles {
        let style = doc.styles.get_mut(at).ok_or_else(|| Problem::failed("a style went away"))?;
        Arc::make_mut(style).sheet = sheet;
    }
    Ok(())
}

/// The next `ID` free on the page above `floor`: for a shape that is changed with no new instance (a connector), which takes no place of its own on the page.
pub(super) fn next_free(doc: &Document, page: u32, floor: u32) -> Result<u32, Problem> {
    let highest = super::page_stats(doc, page).map_or(0, |(highest, _)| highest);
    highest.max(floor).checked_add(1).ok_or_else(|| Problem::failed("no shape ids are left on the page"))
}

// ---------------------------------------------------------------------------------------------------------------------------- the shapes

fn give_ids(doc: &mut Document, page: u32, moves: &[Move]) -> Result<(), Problem> {
    for m in moves {
        shape_mut(doc, page, &m.at.path).ok_or_else(|| Problem::failed("a changed shape went away"))?.id = m.now;
    }
    Ok(())
}

/// The names that reached a changed shape, by level (the path of the parent, empty for the page's top level): each old name, and the name the shape has now (the same when it kept
/// its name). A name reaches the first shape of the level that holds it (`calc` `peer_names`: the `NameU`, else the `Name`), so a changed shape's old name is listed only when no
/// shape before it in its level held the name. **Each level that holds a changed shape is read once**, whatever the number of shapes changed in it.
type Reached = HashMap<Vec<u32>, Level>;

/// What reached a changed shape of one level.
#[derive(Default)]
struct Level {
    /// By name alone, and so by a whole name `<name>.<number>`: each old name that reached a changed shape, and the name and the `ID` the shape has now.
    first: HashMap<Arc<str>, (Arc<str>, u32)>,
    /// By name and `ID`: a changed shape's old name and old `ID`, and the name and the `ID` it has now.
    by_id: HashMap<(Arc<str>, u32), (Arc<str>, u32)>,
    /// The names `<old name>.<old ID>` of changed shapes that were the whole name of a shape the change left alone, before any changed one: `<name>.<ID>!` read that shape.
    others: HashSet<Arc<str>>,
    /// For each name a rewritten qualifier may be written with, the `ID` after the change of the first shape that holds it then.
    after: HashMap<Arc<str>, u32>,
    /// By the master's stem and the `ID`: each changed shape that has no name of its own and that `<stem>.<ID>` reached, and the `ID` it has now.
    instances: HashMap<(Arc<str>, u32), u32>,
    /// Whether a changed shape has another name than it had, and whether one has another `ID`: noted as each is added.
    renames: bool,
    renumbers: bool,
    /// A changed shape is named by `Sheet.<ID>`, whatever its name (a person's rename).
    by_sheet_id: bool,
    /// Whole names that read another shape before the change and that a changed shape takes: the `ID` of the shape each read.
    captured: HashMap<Arc<str>, u32>,
}

impl Level {
    /// Adds a changed shape: its old name and `ID`, the ones it has now, and whether its old name alone reached it.
    fn add(&mut self, old: Arc<str>, was: u32, now: Arc<str>, id: u32, alone: bool) {
        self.renames |= old != now;
        self.renumbers |= was != id;
        if alone {
            self.first.insert(Arc::clone(&old), (Arc::clone(&now), id));
        }
        self.by_id.insert((old, was), (now, id));
    }

    /// Adds a changed shape with no name of its own that `<stem>.<ID>` reached: it is named by its new `ID` after the change.
    fn add_instance(&mut self, stem: Arc<str>, was: u32, id: u32) {
        self.renumbers = true;
        self.instances.entry((stem, was)).or_insert(id);
    }

    /// Whether a formula's text may name a changed shape of this level otherwise than by `Sheet.<id>`: a `!` where a name changed, a `<name>.<id>!` where an `ID` did.
    fn may_be_named_in(&self, source: &str) -> bool {
        (self.renames && source.contains('!')) || (self.renumbers && may_name_by_id(source))
    }

    /// Whether a formula's qualifier names a shape of `ID` that changed here, by name or by name and `ID`.
    fn reaches(&self, qualifier: &Qualifier) -> bool {
        self.read(qualifier).is_some()
    }

    /// The changed shape a formula's qualifier read before the change, as the calculation reads a name (`refs.rs` `peer_place`, with the qualifier's name from
    /// `diacraft_calc::shape_name_of`): `None` when it read none. **The three steps of R67**, each after the one before: the shape whose whole name it is, whatever its `ID`; the
    /// shape named what stands before the last point whose `ID` is the digits after it; the instance with no name of its own whose master's stem and `ID` they are.
    fn read<'l>(&'l self, qualifier: &Qualifier) -> Option<Read<'l>> {
        let Qualifier::Path(segments) = qualifier else { return None };
        let whole = diacraft_calc::shape_name_of(segments)?;
        if let Some((now, new)) = self.first.get(whole.as_str()) {
            return Some(Read { by: whole, was: None, now: Some(now), new: *new });
        }
        if self.others.contains(whole.as_str()) {
            return None;
        }
        let (name, was) = diacraft_calc::name_and_id(&whole)?;
        if let Some((now, new)) = self.by_id.get(&(Arc::from(name), was)) {
            return Some(Read { by: name.to_owned(), was: Some(was), now: Some(now), new: *new });
        }
        let new = *self.instances.get(&(Arc::from(name), was))?;
        Some(Read { by: whole, was: Some(was), now: None, new })
    }

    /// How a formula names the changed shape that is named `now` and numbered `new` after the change: by that name where it reads the shape, else by `Sheet.<ID>`.
    fn written(&self, now: &str, new: u32) -> String {
        if self.by_sheet_id || self.after.get(now).is_some_and(|holder| *holder != new) { format!("Sheet.{new}") } else { name_text(now, new) }
    }

    /// The `ID` of the shape a formula's qualifier read before a changed shape took its whole name.
    fn captured_by(&self, qualifier: &Qualifier) -> Option<u32> {
        let Qualifier::Path(segments) = qualifier else { return None };
        self.captured.get(diacraft_calc::shape_name_of(segments)?.as_str()).copied()
    }
}

/// A changed shape as a qualifier read it before the change.
struct Read<'l> {
    /// The name it was read by: the shape's name, which is the whole of a `<name>.<number>` that is one.
    by: String,
    /// The `ID` the qualifier gave after the name, where the shape was read by both.
    was: Option<u32>,
    /// The name the shape has now (`None` for one with no name of its own) and the `ID` it has now.
    now: Option<&'l Arc<str>>,
    new: u32,
}

/// The changed shapes of one level: each one's place, its old name and new one, and its old `ID` and new one.
type Changed = Vec<(u32, Arc<str>, Arc<str>, u32, u32)>;

/// A changed shape of one level with no name of its own: its place, the stem of its master, its old `ID` and its new one.
type Instance = (u32, Arc<str>, u32, u32);

/// What decides, in the one walk of a level, whether `<stem>.<ID>` reads a changed shape with no name of its own (R67 step 3): it does when no shape holds the whole name `<stem>.<ID>`
/// (step 1) and none is named `<stem>` with that `ID` (step 2), and no instance the change leaves alone comes before it with the same stem and `ID`.
struct InstanceScan<'d> {
    doc: &'d Document,
    /// The stem and the old `ID` of each changed instance.
    wanted: HashSet<(Arc<str>, u32)>,
    /// The whole names `<stem>.<ID>` of those, and the pair each is made of.
    wholes: HashMap<Arc<str>, (Arc<str>, u32)>,
    /// The places of the changed shapes: they were what their old names say, and are not read as they are now.
    moved: HashSet<u32>,
    /// The pairs that step 1 or step 2 reads some shape by.
    blocked: HashSet<(Arc<str>, u32)>,
    /// The first place of an instance the change leaves alone, by its stem and `ID`.
    first: HashMap<(Arc<str>, u32), u32>,
    /// The stem of each master looked at.
    stems: HashMap<u32, Option<Arc<str>>>,
}

impl<'d> InstanceScan<'d> {
    fn new(doc: &'d Document, named: &Changed, instances: &[Instance]) -> Self {
        let wanted: HashSet<(Arc<str>, u32)> = instances.iter().map(|(_, stem, was, _)| (Arc::clone(stem), *was)).collect();
        let wholes: HashMap<Arc<str>, (Arc<str>, u32)> =
            wanted.iter().map(|(stem, was)| (Arc::from(format!("{stem}.{was}")), (Arc::clone(stem), *was))).collect();
        let moved = named.iter().map(|c| c.0).chain(instances.iter().map(|i| i.0)).collect();
        let mut scan = InstanceScan { doc, wanted, wholes, moved, blocked: HashSet::new(), first: HashMap::new(), stems: HashMap::new() };
        // A changed shape that has a name was read by its old name and `ID`.
        for (_, old, _, was, _) in named {
            scan.block(old, *was);
        }
        scan
    }

    /// Notes that a shape named `name` with `id` is read by step 1 or step 2 of the pair it makes.
    fn block(&mut self, name: &Arc<str>, id: u32) {
        if let Some(pair) = self.wholes.get(name) {
            self.blocked.insert(pair.clone());
        }
        if self.wanted.contains(&(Arc::clone(name), id)) {
            self.blocked.insert((Arc::clone(name), id));
        }
    }

    /// Looks at the shape at `place` of the level.
    fn note(&mut self, place: u32, shape: &Shape) {
        if self.moved.contains(&place) {
            return;
        }
        if let Some(name) = shape.name_u.as_ref().or(shape.name.as_ref()) {
            self.block(name, shape.id);
            return;
        }
        let Some(master) = shape.master else { return };
        let doc = self.doc;
        let stem = self.stems.entry(master).or_insert_with(|| doc.master(master).and_then(|m| diacraft_calc::master_stem(m))).clone();
        if let Some(stem) = stem.filter(|stem| self.wanted.contains(&(Arc::clone(stem), shape.id))) {
            self.first.entry((stem, shape.id)).or_insert(place);
        }
    }

    /// Gives `level` the changed instances that `<stem>.<ID>` reads, the first of a pair where there are several.
    fn finish(self, mut instances: Vec<Instance>, level: &mut Level) {
        instances.shared_sort_by_key(|i| i.0);
        for (place, stem, was, id) in instances {
            let key = (stem, was);
            if !self.blocked.contains(&key) && self.first.get(&key).is_none_or(|first| *first > place) {
                level.add_instance(key.0, key.1, id);
            }
        }
    }
}

fn resolved_names(doc: &Document, page: u32, moves: &[Move]) -> Result<Reached, Problem> {
    // The changed shapes of each level: their places, their old names and their new ones, and those with no name.
    let mut levels: HashMap<Vec<u32>, (Changed, Vec<Instance>)> = HashMap::new();
    for m in moves {
        let Some((place, parent)) = m.at.path.split_last() else { continue };
        match (m.name.clone(), m.stem.clone()) {
            (Some(old), _) => {
                let Some(shape) = doc.shape(&m.at) else { continue };
                let now = shape.name_u.clone().or_else(|| shape.name.clone()).unwrap_or_else(|| Arc::clone(&old));
                levels.entry(parent.to_vec()).or_default().0.push((*place, old, now, m.was, m.now));
            }
            (None, Some(stem)) => levels.entry(parent.to_vec()).or_default().1.push((*place, stem, m.was, m.now)),
            (None, None) => {}
        }
    }
    let mut out = Reached::new();
    for (parent, (mut changed, instances)) in levels {
        let list = if parent.is_empty() {
            &doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?.shapes
        } else {
            &doc.shape(&ShapeRef { owner: Owner::Page(page), path: parent.clone() }).ok_or_else(|| Problem::failed("a group went away"))?.children
        };
        // The names a formula may have read a changed shape by: its old name, and that name, a point and its old `ID`. And the names one may be written with after.
        let wholes: Vec<Arc<str>> = changed.iter().map(|(_, old, _, was, _)| Arc::from(format!("{old}.{was}"))).collect();
        let wanted: HashSet<Arc<str>> = changed.iter().map(|c| Arc::clone(&c.1)).chain(wholes.iter().map(Arc::clone)).collect();
        let written: HashSet<Arc<str>> =
            changed.iter().flat_map(|(_, old, now, _, id)| [Arc::clone(now), Arc::from(format!("{old}.{id}"))]).collect();
        let places: HashMap<u32, u32> = changed.iter().map(|c| (c.0, c.4)).collect();
        let mut scan = (!instances.is_empty()).then(|| InstanceScan::new(doc, &changed, &instances));
        // The first place a shape the change left alone holds each of the first names at, and the `ID` after the change of the first shape that holds each of the second.
        let mut first: HashMap<Arc<str>, u32> = HashMap::new();
        let mut after: HashMap<Arc<str>, u32> = HashMap::new();
        for at in 0..list.len().min(MAX_SHAPES_PER_PAGE) {
            #[cfg(test)]
            super::NODES_WALKED.with(|c| c.set(c.get().saturating_add(1)));
            let (Some(shape), Ok(place)) = (list.get(at), u32::try_from(at)) else { break };
            if let Some(scan) = scan.as_mut() {
                scan.note(place, shape);
            }
            let Some(name) = shape.name_u.as_ref().or(shape.name.as_ref()) else { continue };
            let id = match places.get(&place) {
                Some(new) => *new,
                None => {
                    if wanted.contains(name) {
                        first.entry(Arc::clone(name)).or_insert(place);
                    }
                    shape.id
                }
            };
            if written.contains(name) {
                after.entry(Arc::clone(name)).or_insert(id);
            }
        }
        changed.shared_sort_by_key(|c| c.0);
        let mut reached = Level { after, ..Level::default() };
        for (place, old, now, was, id) in changed {
            // The name alone reaches the first shape of the level that holds it.
            let alone = !reached.first.contains_key(&old) && first.get(&old).is_none_or(|p| *p >= place);
            reached.add(old, was, now, id, alone);
        }
        reached.others = wholes.into_iter().filter(|whole| !reached.first.contains_key(whole) && first.contains_key(whole)).collect();
        if let Some(scan) = scan {
            scan.finish(instances, &mut reached);
        }
        out.insert(parent, reached);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------------- formulas

/// The pages by the names a formula's `Pages[..]` finds them by (`calc/src/names.rs` `page_named`): by `NameU` or `Name`, and by `NameU` alone for a number.
struct PageNames {
    any: HashMap<Arc<str>, u32>,
    universal: HashMap<Arc<str>, u32>,
}

impl PageNames {
    fn of(doc: &Document) -> PageNames {
        let (mut any, mut universal) = (HashMap::new(), HashMap::new());
        for p in doc.pages.iter() {
            if let Some(n) = &p.name_u {
                any.entry(Arc::clone(n)).or_insert(p.id);
                universal.entry(Arc::clone(n)).or_insert(p.id);
            }
            any.entry(Arc::clone(&p.name)).or_insert(p.id);
        }
        PageNames { any, universal }
    }

    fn page(&self, index: &Index) -> Option<u32> {
        match index {
            Index::Name(name) => self.any.get(name.as_ref()).copied(),
            Index::Number(n) => self.universal.get(n.to_string().as_str()).copied(),
        }
    }
}

/// Whether the text of a formula holds `needle` (lower-case ASCII) in any case.
pub(super) fn holds(source: &str, needle: &[u8]) -> bool {
    source.as_bytes().windows(needle.len()).any(|w| w.eq_ignore_ascii_case(needle))
}

/// The `Pages[..]!Sheet.<id>!` references of a formula: the page the brackets name (as the parser reads them), where the digits start and end, and the `ID`. Not the ones in
/// a string or a quoted name (`diacraft_formula::page_index_spans` says where each `Pages[..]` is).
pub(crate) fn page_sheet_refs(source: &str) -> Vec<(Index, usize, usize, u32)> {
    diacraft_formula::page_index_spans(source)
        .into_iter()
        .filter_map(|span| {
            let at = after_bracket(source, span.inside.end)?;
            let (start, end, id) = sheet_at(source, at)?;
            Some((span.index, start, end, id))
        })
        .collect()
}

/// The first name after the closing bracket of `Pages[..]!`, skipping blanks on either side of the bang.
fn after_bracket(source: &str, close: usize) -> Option<usize> {
    let rest = source.get(close.checked_add(1)?..)?.trim_start().strip_prefix('!')?.trim_start();
    source.len().checked_sub(rest.len())
}

/// Whether a name reads as one part of a qualifier: a letter or `_` and then letters, digits and `_`.
fn plain(name: &str) -> bool {
    name.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_') && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}

/// The qualifier that names the shape of the name `name` and `ID` `id`, as a formula writes it before a `!`: the name as it is when it is [`plain`], or is a plain word, a point
/// and digits (which the calculation reads by the whole name first), else in single quotes with each quote doubled. `Sheet.<ID>` where no way of writing the name reads it:
/// `ThePage`, `TheDoc` and `Styles` mean something else, quoted or not, and `Sheet.<number>` reads the shape of that `ID`.
fn name_text(name: &str, id: u32) -> String {
    let dotted = name.rsplit_once('.').filter(|(head, tail)| plain(head) && !tail.is_empty() && tail.bytes().all(|b| b.is_ascii_digit()));
    let taken = ["ThePage", "TheDoc", "Styles"].iter().any(|w| name.eq_ignore_ascii_case(w));
    match dotted {
        Some((head, _)) if head.eq_ignore_ascii_case("Sheet") => format!("Sheet.{id}"),
        _ if taken => format!("Sheet.{id}"),
        Some(_) => name.to_owned(),
        None if plain(name) => name.to_owned(),
        None => format!("'{}'", name.replace('\'', "''")),
    }
}

/// The qualifier that names what the formula's `qualifier`, written `written`, reached among `level`, when the shape it reached has another name or, read by name and `ID`,
/// another `ID`: `None` for one that reaches no changed shape and one that needs no change.
fn new_qualifier(written: &str, qualifier: &Qualifier, level: &Level) -> Option<String> {
    if let Some(id) = level.captured_by(qualifier) {
        return Some(format!("Sheet.{id}"));
    }
    let read = level.read(qualifier)?;
    // An instance with no name of its own is read by its master's stem, which the change may have made another: it is named by its new `ID`.
    let Some(now) = read.now else { return Some(format!("Sheet.{}", read.new)) };
    if **now != *read.by {
        return Some(level.written(now, read.new));
    }
    // The name stays. A shape read by its name reads by it still; one read by name and `ID` takes the new `ID`, unless that makes another shape's whole name.
    if read.was? == read.new {
        return None;
    }
    let another = level.after.get(format!("{}.{}", read.by, read.new).as_str()).is_some_and(|holder| *holder != read.new);
    if another { Some(format!("Sheet.{}", read.new)) } else { with_id(written, read.new) }
}

/// `written`, a qualifier that ends in the `ID` a shape was read by (`Door.7`, `'Big disc.v2.7'`), with `new` in its place.
fn with_id(written: &str, new: u32) -> Option<String> {
    let text = written.trim_end();
    let (body, close) = text.strip_suffix('\'').map_or((text, ""), |body| (body, "'"));
    let (head, _) = body.rsplit_once('.')?;
    Some(format!("{head}.{new}{close}"))
}

/// Whether the segments of a qualifier are `Pages[<page>]`, naming page `page` as the calculation finds it.
fn names_page(on: &[Segment], page: u32, names: &PageNames) -> bool {
    matches!(on, [p] if p.name.eq_ignore_ascii_case("Pages") && p.index.as_ref().is_some_and(|i| names.page(i) == Some(page)))
}

/// Where the qualifier after `Pages[..]!` begins, for the reference that starts at `start`: `pages` is every `Pages[..]` of `source`, in the order of the text
/// (`diacraft_formula::page_index_spans`).
fn after_page(source: &str, pages: &[diacraft_formula::PageIndexSpan], start: usize) -> Option<usize> {
    let open = start.checked_add("Pages[".len())?;
    let found = pages.get(pages.binary_search_by_key(&open, |p| p.inside.start).ok()?)?;
    after_bracket(source, found.inside.end)
}

/// The formula of page `page` with each reference by name to a changed shape, `<old name>!`, naming it by the name it has now (census answer (c)): a name of
/// `peers` (the names that reached a changed peer of the shape the formula is of), and a name after `Pages[<that page>]!`, which is looked for in `top` (those of the page's top
/// level). `None` when none does, and for a formula that does not parse.
fn renamed_refs(source: &str, page: u32, names: &PageNames, peers: Option<&Level>, top: Option<&Level>) -> Option<String> {
    let spans = diacraft_formula::reference_spans(source).ok()?;
    let pages = diacraft_formula::page_index_spans(source);
    let mut edits: Vec<(usize, usize, String)> = Vec::new();
    for span in spans {
        // The qualifier that names the shape, where it begins, and the names it is looked for among.
        let (from, qualifier, level) = match span.reference.qualifiers.as_slice() {
            [one] => (Some(span.start), one, peers),
            [Qualifier::Path(on), shape] if names_page(on, page, names) => (after_page(source, &pages, span.start), shape, top),
            _ => continue,
        };
        // The qualifier is the text from `from` to the `!` before the path.
        let (Some(from), Some(end)) = (from, qualifier_end(source, &span)) else { continue };
        if from >= end {
            continue;
        }
        if let Some(text) = source.get(from..end).zip(level).and_then(|(written, level)| new_qualifier(written, qualifier, level)) {
            edits.push((from, end, text));
        }
    }
    if edits.is_empty() { None } else { splice(source, edits) }
}

/// The formula of a cell of page `page` with each reference to a changed shape naming its new `ID`: `Sheet.<old>!`, and `Pages[<that page>]!Sheet.<old>!`. `None` when none
/// does.
fn rewritten(source: &str, page: u32, map: &HashMap<u32, u32>, names: &PageNames) -> Option<String> {
    let mut spans: Vec<(usize, usize, u32)> =
        sheet_refs(source).into_iter().filter_map(|(at, end, id)| map.get(&id).map(|new| (at, end, *new))).collect();
    for (index, at, end, id) in page_sheet_refs(source) {
        if let Some(new) = map.get(&id)
            && names.page(&index) == Some(page)
        {
            spans.push((at, end, *new));
        }
    }
    if spans.is_empty() {
        return None;
    }
    spans.sort_unstable_by_key(|s| s.0);
    let mut out = String::with_capacity(source.len().saturating_add(spans.len().saturating_mul(MAX_DIGITS)));
    let mut copied = 0_usize;
    for (at, end, new) in spans {
        out.push_str(source.get(copied..at)?);
        out.push_str(&new.to_string());
        copied = end;
    }
    out.push_str(source.get(copied..)?);
    Some(out)
}

/// Whether a formula names a changed shape of page `page` by `Pages[<that page>]!Sheet.<old>!`, or by `Pages[<that page>]!<a name in top>!` (`top`: the names that reached
/// a changed shape of the page's top level).
fn names_changed(source: &str, page: u32, map: &HashMap<u32, u32>, names: &PageNames, top: Option<&Level>) -> bool {
    if page_sheet_refs(source).iter().any(|(index, _, _, id)| map.contains_key(id) && names.page(index) == Some(page)) {
        return true;
    }
    let Some(top) = top.filter(|t| !t.by_id.is_empty() || !t.instances.is_empty()) else { return false };
    let Ok(spans) = diacraft_formula::reference_spans(source) else { return false };
    spans.iter().any(|span| match span.reference.qualifiers.as_slice() {
        [Qualifier::Path(on), shape] => names_page(on, page, names) && top.reaches(shape),
        _ => false,
    })
}

/// A sheet of another page with each cell whose formula names a changed shape of page `page` made the constant of its value ([`other_pages`]); `None` when none is.
fn sheet_frozen(sheet: &Arc<Sheet>, page: u32, map: &HashMap<u32, u32>, names: &PageNames, top: Option<&Level>) -> Option<Arc<Sheet>> {
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            (holds(&formula.source, b"pages[") && names_changed(&formula.source, page, map, names, top))
                .then(|| frozen(cell))
                .flatten()
                .map(|c| (addr, c))
        })
        .collect();
    (!changed.is_empty()).then(|| with_cells(sheet, changed))
}

/// A formula of page `page` with its references to the changed shapes rewritten: by `ID` ([`rewritten`]), and by name where `peers` or `top` holds one ([`renamed_refs`]).
/// `None` when it does not change. A formula that holds no `sheet.`, and nothing a changed name or `ID` may be named by ([`Level::may_be_named_in`]), is not read further.
fn followed(source: &str, page: u32, map: &HashMap<u32, u32>, names: &PageNames, peers: Option<&Level>, top: Option<&Level>) -> Option<String> {
    let peers = peers.filter(|level| level.may_be_named_in(source));
    let top = top.filter(|level| level.may_be_named_in(source) && holds(source, b"pages["));
    let by_id = holds(source, b"sheet.");
    let by_name = peers.is_some() || top.is_some();
    if !by_id && !by_name {
        return None;
    }
    let ided = if by_id { rewritten(source, page, map, names) } else { None };
    let named = if by_name { renamed_refs(ided.as_deref().unwrap_or(source), page, names, peers, top) } else { None };
    named.or(ided)
}

/// A sheet of page `page` with its formulas that name the changed shapes rewritten ([`followed`]). `None` when no formula of it changes.
fn sheet_rewritten(
    sheet: &Arc<Sheet>,
    page: u32,
    map: &HashMap<u32, u32>,
    names: &PageNames,
    peers: Option<&Level>,
    top: Option<&Level>,
) -> Option<Arc<Sheet>> {
    let changed: Vec<(CellAddr, Cell)> = cells(sheet)
        .into_iter()
        .filter_map(|(addr, cell)| {
            let FormulaSlot::Local(formula) = &cell.formula else { return None };
            let source = followed(&formula.source, page, map, names, peers, top)?;
            let mut next = cell.clone();
            next.formula = Cell::with_formula(&source, None).formula;
            Some((addr, next))
        })
        .collect();
    if changed.is_empty() {
        return None;
    }
    Some(with_cells(sheet, changed))
}

/// Sheets of a page that change: each by the path of its shape (`None` for the page's own sheet), and the sheet it becomes.
pub(super) type Rewrites = Vec<(Option<Vec<u32>>, Arc<Sheet>)>;

/// The sheets of page `on` that change ([`Rewrites`]), found in one walk of it.
pub(super) fn walk(doc: &Document, on: u32, mut rewrite: impl FnMut(Option<&[u32]>, &Arc<Sheet>) -> Option<Arc<Sheet>>) -> Result<Rewrites, Problem> {
    let p: &Page = doc.page(on).ok_or_else(|| Problem::failed("a page went away"))?;
    let mut hits: Rewrites = Vec::new();
    if let Some(sheet) = rewrite(None, &p.sheet) {
        hits.push((None, sheet));
    }
    let mut stack: Vec<(&ShapeList, usize)> = vec![(&p.shapes, 0)];
    let mut path: Vec<u32> = Vec::new();
    let mut nodes = 0_usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        nodes = nodes.saturating_add(1);
        #[cfg(test)]
        super::NODES_WALKED.with(|c| c.set(c.get().saturating_add(1)));
        if nodes > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if let Some(sheet) = rewrite(Some(&path), &shape.sheet) {
            hits.push((Some(path.clone()), sheet));
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(hits)
}

/// Writes the sheets [`walk`] found.
fn write_sheets(doc: &mut Document, on: u32, hits: Rewrites) -> Result<(), Problem> {
    for (path, sheet) in hits {
        match path {
            None => page_mut(doc, on).ok_or_else(|| Problem::failed("a page went away"))?.sheet = sheet,
            Some(path) => shape_mut(doc, on, &path).ok_or_else(|| Problem::failed("a shape went away"))?.sheet = sheet,
        }
    }
    Ok(())
}

/// The formulas of the page that name a changed shape name its new `ID`, in one walk of the page.
fn page_formulas(doc: &mut Document, page: u32, map: &HashMap<u32, u32>, names: &PageNames, reached: &Reached) -> Result<(), Problem> {
    let hits = walk(doc, page, |path, sheet| {
        // A name is looked for among the peers of the shape whose formula it is: the level of its parent.
        let peers = path.and_then(|p| p.split_last()).and_then(|(_, parent)| reached.get(parent));
        sheet_rewritten(sheet, page, map, names, peers, reached.get(&Vec::new()))
    })?;
    write_sheets(doc, page, hits)
}

/// The cells of every other page whose formulas name a changed shape through `Pages[..]` are made the constants of their values (census answer (c)), one walk
/// of each page.
fn other_pages(doc: &mut Document, page: u32, map: &HashMap<u32, u32>, names: &PageNames, top: Option<&Level>) -> Result<(), Problem> {
    let others: Vec<u32> = doc.pages.iter().map(|p| p.id).filter(|id| *id != page).collect();
    for on in others {
        let hits = walk(doc, on, |_, sheet| sheet_frozen(sheet, page, map, names, top))?;
        write_sheets(doc, on, hits)?;
    }
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------- glue and comments

/// The page's `Connect` rows name the new `ID`s: one pass, and the list is made again only when a row changes.
fn glue_rows(doc: &mut Document, page: u32, map: &HashMap<u32, u32>) -> Result<(), Problem> {
    let p = doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?;
    if !p.connects.iter().any(|c| map.contains_key(&c.from_sheet) || map.contains_key(&c.to_sheet)) {
        return Ok(());
    }
    let rows: Vec<Connect> = p
        .connects
        .iter()
        .map(|c| {
            let mut row = c.clone();
            row.from_sheet = map.get(&c.from_sheet).copied().unwrap_or(c.from_sheet);
            row.to_sheet = map.get(&c.to_sheet).copied().unwrap_or(c.to_sheet);
            row
        })
        .collect();
    page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.connects = Connects::from_vec(rows);
    Ok(())
}

/// A comment on a changed shape is on the new one, and so is its link to data (Change Shape keeps the link).
fn comment_anchors(doc: &mut Document, page: u32, map: &HashMap<u32, u32>) {
    doc.comments.move_shapes(page, map);
    if doc.data_sets.names_shapes(page, |s| map.contains_key(&s)) {
        Arc::make_mut(&mut doc.data_sets).move_shapes(page, map);
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;

    fn names(pages: &[(u32, &str, Option<&str>)]) -> PageNames {
        let (mut any, mut universal) = (HashMap::new(), HashMap::new());
        for (id, name, name_u) in pages {
            if let Some(n) = name_u {
                any.entry(Arc::from(*n)).or_insert(*id);
                universal.entry(Arc::from(*n)).or_insert(*id);
            }
            any.entry(Arc::from(*name)).or_insert(*id);
        }
        PageNames { any, universal }
    }

    /// The changed shapes of one level, each its old name and `ID` and the ones it has now, each the first holder of its name.
    fn level(changed: &[(&str, u32, &str, u32)]) -> Level {
        let mut level = Level::default();
        for (old, was, now, id) in changed {
            level.add(Arc::from(*old), *was, Arc::from(*now), *id, true);
        }
        level
    }

    #[test]
    fn a_page_qualified_sheet_reference_is_found_with_its_page_and_strings_and_quoted_names_are_not() {
        let refs = |s: &str| page_sheet_refs(s).into_iter().map(|(i, a, e, id)| (i, s.get(a..e).unwrap().to_owned(), id)).collect::<Vec<_>>();
        assert_eq!(refs("Pages[Page-1]!Sheet.12!Width"), [(Index::Name("Page-1".into()), "12".to_owned(), 12)]);
        assert_eq!(
            refs("pages['Page 1']!sheet.3!PinX+Pages[2]!Sheet.4!PinY"),
            [(Index::Name("Page 1".into()), "3".to_owned(), 3), (Index::Number(2), "4".to_owned(), 4)]
        );
        // A string, a reference with no sheet after the page, a page's own cell and a name that is no `Sheet.<id>`.
        assert!(refs("\"Pages[Page-1]!Sheet.12!Width\"").is_empty());
        assert!(refs("Pages[Page-1]!PageWidth").is_empty());
        assert!(refs("Pages[Page-1]!Process.12!Width").is_empty());
        assert!(refs("Pages[Page-1]!Sheet.!Width+Pages[Page-1]!Sheet.12345678901!Width").is_empty(), "no digits, or more than an ID holds");
    }

    #[test]
    fn a_formula_of_the_page_names_the_new_ids_and_one_of_another_page_is_told_whether_it_names_them() {
        let pages = names(&[(1, "Page-1", Some("Page-1")), (2, "Two", Some("Page-2")), (7, "7", None)]);
        let map: HashMap<u32, u32> = [(3, 9)].into_iter().collect();
        let on = |src: &str| rewritten(src, 1, &map, &pages);
        assert_eq!(on("Sheet.3!Width*2").as_deref(), Some("Sheet.9!Width*2"));
        assert_eq!(
            on("Pages[Page-1]!Sheet.3!Width").as_deref(),
            Some("Pages[Page-1]!Sheet.9!Width"),
            "a formula of the page that names its own page"
        );
        assert_eq!(on("Pages[Two]!Sheet.3!Width"), None, "another page's shape 3");
        assert_eq!(
            on("Sheet.4!Width+Sheet.3!Height+Pages[Page-1]!Sheet.3!PinX").as_deref(),
            Some("Sheet.4!Width+Sheet.9!Height+Pages[Page-1]!Sheet.9!PinX")
        );
        assert_eq!(on("\"Sheet.3!Width\"&Sheet.3!Width").as_deref(), Some("\"Sheet.3!Width\"&Sheet.9!Width"), "text in a string is kept");
        // On another page: only a `Pages[..]` that finds page 1, by its Name or its NameU, names the changed shape.
        let top = level(&[("Rectangle", 3, "Ellipse", 9)]);
        let names1 = |src: &str| names_changed(src, 1, &map, &pages, Some(&top));
        assert!(names1("Pages[Page-1]!Sheet.3!Width"));
        assert!(!names1("Sheet.3!Width"), "on another page `Sheet.3` is that page's shape");
        assert!(!names1("Pages[Two]!Sheet.3!Width") && !names1("Pages[Page-2]!Sheet.3!Width"), "page 2, by its Name and its NameU");
        assert!(!names1("Pages[Page-1]!Sheet.4!Width"), "a shape that was not changed");
        assert!(!names1("\"Pages[Page-1]!Sheet.3!Width\""), "text in a string");
        // A number in the brackets reads a page by its NameU alone: page 7's name is "7" and it has no NameU, so `Pages[7]` is none of these pages, and a quoted 7 is a name.
        assert!(!names_changed("Pages[7]!Sheet.3!Width", 7, &map, &pages, None));
        assert!(names_changed("Pages['7']!Sheet.3!Width", 7, &map, &pages, None));
        // By the name of a changed shape of the page's top level.
        assert!(names1("Pages[Page-1]!Rectangle!Width") && names1("Pages['Page-1']!'Rectangle'!Width"));
        assert!(!names1("Pages[Two]!Rectangle!Width") && !names1("Pages[Page-1]!Diamond!Width") && !names1("Rectangle!Width"));
    }

    #[test]
    fn spaces_around_bangs_keep_each_reference_on_its_own_page() {
        let pages = names(&[(1, "Here", None), (2, "Other", None)]);
        let map = HashMap::from([(3, 9)]);
        let top = level(&[("Rectangle", 3, "Ellipse", 9)]);
        let on = |src: &str| followed(src, 1, &map, &pages, Some(&top), Some(&top));
        for space in [" ", "\t", "\u{a0}", "\u{2003}"] {
            let text = |local: u32, name: &str| {
                format!("Pages[Other]!{space}Sheet.3!Width+Pages[Here]{space}!{space}Sheet.{local}{space}!Width+{name}{space}!{space}Width")
            };
            assert_eq!(on(&text(3, "Rectangle")), Some(text(9, "Ellipse")));
            assert!(names_changed(&format!("Pages[Here]!{space}Sheet.3 !Width"), 1, &map, &pages, None));
        }
    }

    #[test]
    fn a_name_and_id_reference_follows_the_shape_of_that_name_and_id_or_else_the_one_so_named() {
        let pages = names(&[(1, "Page-1", Some("Page-1"))]);
        // "Door" 7 keeps its name and takes 12; "Rectangle" 3 takes the name "Ellipse"; the shape named "Gate.4" is `ID` 4; "Two Words" 8 keeps its name.
        let reached =
            level(&[("Door", 7, "Door", 12), ("Rectangle", 3, "Ellipse", 9), ("Gate.4", 4, "Ellipse.13", 13), ("Two Words", 8, "Two Words", 14)]);
        let on = |src: &str| renamed_refs(src, 1, &pages, Some(&reached), Some(&reached));
        assert_eq!(on("Door.7!Width*2").as_deref(), Some("Door.12!Width*2"));
        assert_eq!(on("'Two Words'.8!Width").as_deref(), Some("'Two Words'.14!Width"), "the name stays as written");
        assert_eq!(on("Rectangle.3!Width+Pages[Page-1]!Door.7!PinX").as_deref(), Some("Ellipse!Width+Pages[Page-1]!Door.12!PinX"));
        assert_eq!(on("Gate.4!Width").as_deref(), Some("Ellipse.13!Width"), "the shape so named, with that ID");
        assert_eq!(on("Door!Width+'Two Words'!Width"), None, "a name alone that stays");
        assert_eq!(on("Door.5!Width+Gate.5!Width+Sheet.7!Width"), None, "another ID, and `Sheet.<id>`");
        assert!(may_name_by_id("A.7!Width") && may_name_by_id("1+'A B'.12!Width"));
        assert!(may_name_by_id("'A-B.7'!Width") && may_name_by_id("A B.7 !Width") && !may_name_by_id("'A.7x'!Width"));
        assert!(!may_name_by_id("A!Width") && !may_name_by_id("Prop.Cost+7!") && !may_name_by_id(".!x"));
    }

    #[test]
    fn a_whole_name_is_read_whatever_the_id_and_what_is_written_never_reads_another_shape() {
        let pages = names(&[(1, "Page-1", Some("Page-1"))]);
        // "Door" 7 keeps its name and takes 12; "Gate.99" (`ID` 4) keeps its name and takes 13; "Rectangle" 3 takes the name "Ellipse" and 9.
        let mut reached = level(&[("Door", 7, "Door", 12), ("Gate.99", 4, "Gate.99", 13), ("Rectangle", 3, "Ellipse", 9)]);
        let on = |reached: &Level, src: &str| renamed_refs(src, 1, &pages, Some(reached), Some(reached));
        assert_eq!(on(&reached, "Gate.99!Width"), None, "the whole name reads the shape whatever its `ID`");
        // Another shape that holds "Door.7" before the changed one is the shape `Door.7!` read, and it is not changed.
        reached.others.insert(Arc::from("Door.7"));
        assert_eq!(on(&reached, "Door.7!Width"), None);
        reached.others.clear();
        // Another shape that holds "Door.12" after the change: `Door.12!` would read it, so the shape is named by its `ID`.
        reached.after.insert(Arc::from("Door.12"), 40);
        assert_eq!(on(&reached, "Door.7!Width").as_deref(), Some("Sheet.12!Width"));
        // The name the shape takes is held by an earlier shape: the same.
        reached.after.insert(Arc::from("Ellipse"), 41);
        assert_eq!(on(&reached, "Rectangle.3!Width+Rectangle!Width").as_deref(), Some("Sheet.9!Width+Sheet.9!Width"));
        // A name the changed shape holds itself is no other shape.
        reached.after.insert(Arc::from("Ellipse"), 9);
        assert_eq!(on(&reached, "Rectangle!Width").as_deref(), Some("Ellipse!Width"));
    }

    #[test]
    fn a_reference_by_the_old_name_names_the_new_one_and_nothing_else_is_touched() {
        let reached = level(&[("Rectangle", 3, "Ellipse", 9), ("Box", 5, "Box", 5), ("Process.4", 4, "My Ellipse", 10)]);
        let pages = names(&[(1, "Page-1", Some("Page-1")), (2, "Two", Some("Page-2"))]);
        let on = |src: &str| renamed_refs(src, 1, &pages, Some(&reached), Some(&reached));
        assert_eq!(on("Rectangle!Width*2").as_deref(), Some("Ellipse!Width*2"));
        assert_eq!(on("'Rectangle'!Width+Rectangle!Height").as_deref(), Some("Ellipse!Width+Ellipse!Height"));
        assert_eq!(on("Process.4!PinX").as_deref(), Some("'My Ellipse'!PinX"), "a name that is no plain word is quoted");
        assert_eq!(on("Box!Width"), None, "a name that stays");
        assert_eq!(on("Diamond!Width+Width"), None);
        assert_eq!(on("\"Rectangle!Width\"&Width"), None, "text in a string");
        assert_eq!(on("Pages[Page-1]!Rectangle!Width").as_deref(), Some("Pages[Page-1]!Ellipse!Width"), "its own page by name");
        assert_eq!(
            on("pages['Page-1']!'Rectangle'!Width+Pages[Page-1]!Process.4!PinX*Rectangle!Height").as_deref(),
            Some("pages['Page-1']!Ellipse!Width+Pages[Page-1]!'My Ellipse'!PinX*Ellipse!Height")
        );
        assert_eq!(on("Pages[Two]!Rectangle!Width"), None, "another page's shape of that name");
        assert_eq!(on("Pages[Page-1]!Diamond!Width"), None);
        // A name of the page's top level is looked for in `top` alone, a bare name in `peers` alone.
        let top_only = renamed_refs("Rectangle!Width+Pages[Page-1]!Rectangle!Width", 1, &pages, None, Some(&reached));
        assert_eq!(top_only.as_deref(), Some("Rectangle!Width+Pages[Page-1]!Ellipse!Width"));
        assert_eq!(on("Sheet.3!Width"), None);
        assert_eq!(on("Rectangle!Width+("), None, "a formula that does not parse is left");
        // A name is written as it is where it reads back: a plain word, or a plain word, a point and digits (the whole name is read first), else in quotes; `Sheet.<ID>` for
        // the words that mean something else, and for `Sheet.<number>`, which reads the shape of that `ID`.
        assert_eq!(
            [
                ("Ellipse.5", 5),
                ("Ellipse.5", 7),
                ("it's", 1),
                ("5a", 1),
                ("A.B", 1),
                ("Door", 7),
                ("Sheet.3", 7),
                ("sheet.7", 7),
                ("ThePage", 4),
                ("Styles.2", 4)
            ]
            .map(|(name, id)| name_text(name, id)),
            ["Ellipse.5", "Ellipse.5", "'it''s'", "'5a'", "'A.B'", "Door", "Sheet.7", "Sheet.7", "Sheet.4", "Styles.2"]
        );
    }

    /// A cell of shape `id` on page `page`.
    fn cell_of(s: &crate::Session, page: u32, id: u32, name: &str) -> Cell {
        let d = s.document().unwrap();
        let at = d.find_shape(Owner::Page(page), id).unwrap();
        d.shape(&at).unwrap().sheet.cell(name).unwrap().clone()
    }

    #[test]
    fn a_formula_of_another_page_reading_an_unnamed_instance_becomes_its_value_when_change_shape_gives_it_a_new_id() {
        use crate::Session;
        use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape_with};
        use serde_json::json;

        let frame = |width: &str| {
            format!(
                r#"<Cell N="PinX" V="4"/><Cell N="PinY" V="4"/>{width}<Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.5"/>"#
            )
        };
        let master = shape_with(5, r#" Type="Shape""#, &frame(r#"<Cell N="Width" V="2"/>"#));
        let instance = shape_with(7, r#" Type="Shape" Master="1""#, &frame(r#"<Cell N="Width" V="2"/>"#));
        let other = shape_with(8, r#" NameU="Other" Name="Other" Type="Shape""#, &frame(r#"<Cell N="Width" V="3"/>"#));
        let reader =
            shape_with(9, r#" NameU="Reader" Name="Reader" Type="Shape""#, &frame(r#"<Cell N="Width" V="2" F="Pages[Page-1]!Disc.7!Width"/>"#));
        let kept = shape_with(10, r#" NameU="Kept" Name="Kept" Type="Shape""#, &frame(r#"<Cell N="Width" V="3" F="Pages[Page-1]!Other!Width"/>"#));
        let built = VsdxBuilder::new()
            .master(MasterSpec::new(1, "Disc").shapes(&master))
            .page(PageSpec::new(1, "Page-1").shapes(&format!("{instance}{other}")))
            .page(PageSpec::new(2, "Page-2").shapes(&format!("{reader}{kept}")))
            .build();
        let path = std::env::temp_dir().join(format!("diacraft-change-ids-instance-{}.vsdx", std::process::id()));
        std::fs::write(&path, &built).unwrap();
        let mut s = Session::isolated();
        s.execute("file.open", &json!({"path": path})).unwrap();
        let _ = std::fs::remove_file(&path);

        let before = cell_of(&s, 2, 9, "Width");
        assert_eq!(before.formula.text(), Some("Pages[Page-1]!Disc.7!Width"));
        assert_eq!(before.value.as_ref().and_then(diacraft_doc::Value::number), Some(2.0));

        let changed = s.execute("shape.change", &json!({"ids": [7], "master": "ellipse"})).unwrap();
        let now = changed["renumbered"][0]["now"].as_u64().unwrap();
        assert_ne!(now, 7, "{changed}");
        let after = cell_of(&s, 2, 9, "Width");
        assert_eq!(after.formula.text(), None, "the formula of the other page is gone");
        assert_eq!(after.value.as_ref().and_then(diacraft_doc::Value::number), Some(2.0), "the cell keeps its value as a constant");
        assert_eq!(cell_of(&s, 2, 10, "Width").formula.text(), Some("Pages[Page-1]!Other!Width"), "a formula that reads another shape is untouched");
        assert_eq!(cell_of(&s, 2, 10, "Width").value.as_ref().and_then(diacraft_doc::Value::number), Some(3.0));

        s.execute("edit.undo", &json!({})).unwrap();
        let undone = cell_of(&s, 2, 9, "Width");
        assert_eq!(undone.formula.text(), Some("Pages[Page-1]!Disc.7!Width"), "one undo gives the formula back");
        assert_eq!(undone.value.as_ref().and_then(diacraft_doc::Value::number), Some(2.0));
    }
}
