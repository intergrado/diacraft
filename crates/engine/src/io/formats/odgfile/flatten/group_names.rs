//! The names the groups of a page are written with: a group's data, `ID` and link to a master are found in DiaCraft's document file by the group's `draw:name`, which must be
//! unique among the page's groups.
//!
//! * **A new group with no name** that DiaCraft's document file carries data for is named `Group_<ID>`, in the copy the writer is given.
//! * **A name that several groups share**, one of them new and one of them with such data, stays the first's: the group of the file that has it, or else the first new one from the back. Each other
//!   new group is drawn as `<name>_<ID>`. The drawing and the copy keep the name it was given; the writer is told the one to draw, writes it, and says the given one in the group's entry.
//!
//! * **A group of the file that a person gives a name another group of the page has, or whose name an undo takes away**, is named as a new one is: its element is written with another name anyway.
//! * **A group of the file that gains data** (a layer, say) and has no name, or one that another group of the page has, is named in the same way, so that its entry is found. When each
//!   group of the file with the name gains data, the first keeps it.
//! * **In a save with no file**, a group that came from one and has no name is named too when it has data or a link to a master: the new file holds no entry of it, and one found by its place is
//!   refused. A table that became a group is such a group, and so is a group with no data of the file that stands inside one with it.
//!
//! Either is `_2`, `_3` and so on when a group of the page has that name already. **A group with no data beside it stays as it is**: a `draw:g` the file had with no name, which only its members fill,
//! is written with none. A group an earlier save drew under another name keeps that name, which the file's index says.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Document, Page, Shape};

use super::empty_groups::{holds_shapes_again, is_drawn_group};
use super::{Flattened, PageBasis, Work};

/// The names a save gives the groups of one page, by the group's `ID`.
#[derive(Default)]
pub(super) struct Named {
    /// The groups that had none, for the copy to hold.
    pub(super) unnamed: HashMap<u32, Arc<str>>,
    /// Those of them that the copy may hold as the drawing does: the groups of the file, and in a save with no file those that hold the data of one, which are copied as they are though a new group
    /// is round them.
    pub(super) of_the_file: HashMap<u32, Arc<str>>,
    /// The names to draw groups with whose own another group of the page has.
    pub(super) drawn: Vec<(u32, Arc<str>)>,
}

/// One group of the page: its `ID`, the name the file has for it or would have (empty for none), whether it is new to the file, whether it is the file's and needs
/// an entry that the file does not hold, and whether the drawing holds the data of a file for it where a save has none ([`PageBasis::holds`]).
/// `inside` says that it holds none and stands in a group that does: the copy has that group, and all that is in it, as the drawing does.
struct Group<'n> {
    id: u32,
    name: &'n str,
    new: bool,
    gained: bool,
    kept: bool,
    inside: bool,
}

/// The groups of the file on the page that the drawing may hold otherwise than the file does.
#[derive(Default)]
struct Apart {
    /// Those with another name in the drawing than in the file, or none there: none of them is new, and a save writes the name of each. (A group that the file holds
    /// under a name made for it has the name it was given.)
    renamed: HashSet<u32>,
    /// Those whose own cells and sections are not the file's, whatever their members are: no other can hold data that the file's group does not.
    edited: HashSet<u32>,
}

/// What the groups that share a name are.
#[derive(Default)]
struct Shared {
    any_new: bool,
    /// One of them needs a key.
    any_key: bool,
    /// Those that came from a file give way as new ones do.
    all: bool,
    first: Option<u32>,
    first_of_file: Option<u32>,
    first_gained: Option<u32>,
    /// A group of the file has the name and needs no entry, so it keeps the name.
    plain_of_file: bool,
}

/// Whether another group of the page has a group's name.
type IsShared<'a> = &'a dyn Fn(&Group<'_>) -> bool;

impl Shared {
    /// Counts in `group`, one of them: `keyed` says that it needs a key, and `all` that those of a file give way as new ones do.
    fn count_in(&mut self, group: &Group<'_>, keyed: bool, all: bool) {
        self.any_new |= group.new;
        self.any_key |= keyed;
        self.all |= all;
        self.first.get_or_insert(group.id);
        if !group.new {
            self.first_of_file.get_or_insert(group.id);
            if group.gained {
                self.first_gained.get_or_insert(group.id);
            } else {
                self.plain_of_file = true;
            }
        }
    }

    /// Whether `group`, one of them, is drawn under another name.
    fn moves(&self, group: &Group<'_>) -> bool {
        if self.all {
            return self.first != Some(group.id);
        }
        if group.new {
            return self.any_new && self.any_key && self.first_of_file.or(self.first) != Some(group.id);
        }
        group.gained && (self.plain_of_file || self.first_gained != Some(group.id))
    }
}

/// The names of the groups of `page`, those of its shapes that show their master's shapes among them (`shown`), whose new shapes stand at `positions` (each with whether it is a group of the file walked for its new members). `held` says what the file holds of the page, and
/// `flat_file` that it is a flat one, which has no entry to say a given name in: a shared name stays there. Nothing is done for a page with no new group and no
/// changed group of the file.
///
/// **A drawing saved with no file** may hold groups that came from one, whose names are shared as that file had them. They are the file's, and keep them, unless one of them has data or a link to a
/// master: its entry is refused under a shared name, so the first of them keeps the name and each other is drawn under another, as new ones are. One with no name that has either is named too.
pub(super) fn of_page(
    doc: &Document,
    page: &Page,
    positions: &[(usize, bool)],
    (held, flat_file): (PageBasis<'_>, bool),
    (before, shown): (&Flattened, &HashSet<(u32, u32)>),
    work: &mut Work,
) -> Result<Named, String> {
    let mut named = Named::default();
    let no_file = matches!(held, PageBasis::Model);
    let is_a_group = |shape: &Shape| is_drawn_group(shape) || shown.contains(&(page.id, shape.id));
    let any_new = positions.iter().any(|(p, _)| page.shapes.get(*p).is_some_and(|s| is_a_group(s)));
    let apart = if flat_file { Apart::default() } else { differing(page, held, work)? };
    if !any_new && apart.renamed.is_empty() && apart.edited.is_empty() && !(no_file && page.shapes.iter().any(|s| is_a_group(s))) {
        return Ok(named);
    }
    let mut groups = groups_of(page, positions, held, (before, &apart.renamed), &is_a_group, work)?;
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for group in &groups {
        let count = counts.entry(group.name).or_insert(0);
        *count = count.saturating_add(1);
    }
    let shared = |group: &Group<'_>| !flat_file && !group.name.is_empty() && counts.get(group.name).is_some_and(|n| *n > 1);
    let gained = with_new_data(page, held, (&groups, &shared), &apart.edited, work)?;
    if !groups.iter().any(|group| (group.name.is_empty() && (group.new || no_file)) || gained.contains(&group.id) || shared(group)) {
        return Ok(named);
    }
    // Which groups need a key at all. The walk is charged here, in the steps of this copy, and past the room it is refused as any other is.
    let outside = if flat_file { Vec::new() } else { named_outside(doc, page.id) };
    work.tick(outside.len() as u64)?;
    let keys = diacraft_odg::groups_needing_a_key(page, &outside, work.cap.saturating_sub(work.steps));
    work.tick(keys.steps)?;
    if keys.over {
        work.tick(u64::MAX)?;
    }
    for group in &mut groups {
        group.gained = gained.contains(&group.id);
    }
    // (A save into the file keeps the style and the points of a new group, such as a copy of another program's, in its entry. So does the entry of a name that was taken away.)
    let has_a_look = |group: &Group<'_>| !no_file && group.new && keys.looks.contains(&group.id);
    let mut names: HashMap<&str, Shared> = HashMap::new();
    for group in groups.iter().filter(|group| shared(group)) {
        // (A shape that shows its master's shapes has a link to it, which its entry holds.)
        let linked = shown.contains(&(page.id, group.id));
        let keyed = linked || group.gained || has_a_look(group) || keys.ids.contains(&group.id);
        names.entry(group.name).or_default().count_in(group, keyed, no_file && !group.new && (linked || keys.data.contains(&group.id)));
    }
    let mut taken: HashSet<String> = HashSet::new();
    for group in &groups {
        let stem = if group.name.is_empty() {
            let asked = (has_a_look(group), keys.ids.contains(&group.id), keys.data.contains(&group.id));
            if !needs_a_name(group, no_file, shown.contains(&(page.id, group.id)), asked) {
                continue;
            }
            "Group"
        } else {
            if !names.get(group.name).is_some_and(|name| name.moves(group)) {
                continue;
            }
            group.name
        };
        let mut candidate = format!("{stem}_{}", group.id);
        let mut again = 1u32;
        while counts.contains_key(candidate.as_str()) || taken.contains(&candidate) {
            again = again.saturating_add(1);
            candidate = format!("{stem}_{}_{again}", group.id);
        }
        let name: Arc<str> = Arc::from(candidate.as_str());
        taken.insert(candidate);
        if group.name.is_empty() {
            if !group.new || group.kept || group.inside || apart.renamed.contains(&group.id) {
                named.of_the_file.insert(group.id, Arc::clone(&name));
            }
            named.unnamed.insert(group.id, name);
        } else {
            named.drawn.push((group.id, name));
        }
    }
    Ok(named)
}

/// Whether `group`, which has no name, is given one. A new one is when it has a look of its own to keep (`look`), a link to a master (`linked`) or an `ID` that is asked for (`id`), and one of the
/// file when it gains data. In a save with no file, one that came from a file is when it has a link or data of its own (`data`), and so is one inside such a group.
fn needs_a_name(group: &Group<'_>, no_file: bool, linked: bool, (look, id, data): (bool, bool, bool)) -> bool {
    if group.new && !group.inside { look || linked || id } else { group.gained || (no_file && (linked || data)) }
}

/// The top-level shapes of `page` that hold a group which `names` gives a name, by their places, each with the names on the groups that have none. A step for each shape looked at, and for each group
/// round a named one.
pub(super) fn put(page: &Page, names: &HashMap<u32, Arc<str>>, work: &mut Work) -> Result<Vec<(usize, Arc<Shape>)>, String> {
    let starved = |_| "there is not enough memory to save the new shapes".to_owned();
    let mut made: BTreeMap<usize, Arc<Shape>> = BTreeMap::new();
    // Every shape in the order it is met, with its place among the shapes of the one round it, and where that one is in this list.
    let mut met: Vec<(&Arc<Shape>, usize, Option<usize>)> = Vec::new();
    met.try_reserve(page.shapes.len()).map_err(starved)?;
    met.extend(page.shapes.iter().enumerate().map(|(pos, shape)| (shape, pos, None)));
    let mut next = 0usize;
    while let Some(&(shape, ..)) = met.get(next) {
        work.tick(1)?;
        if let Some(name) = names.get(&shape.id).filter(|_| shape.name_u.as_deref().is_none_or(str::is_empty)) {
            // The way down to the group, from the shape of the top level.
            let mut way = Vec::new();
            let mut round = Some(next);
            while let Some((_, pos, outer)) = round.and_then(|at| met.get(at)) {
                work.tick(1)?;
                way.push(*pos);
                round = *outer;
            }
            if let Some((top, whole)) = way.pop().and_then(|top| page.shapes.get(top).map(|whole| (top, whole))) {
                let mut group = Some(made.entry(top).or_insert_with(|| Arc::clone(whole)));
                for pos in way.into_iter().rev() {
                    group = group.and_then(|group| Arc::make_mut(group).children.get_mut(pos));
                }
                if let Some(group) = group.map(Arc::make_mut) {
                    (group.name, group.name_u) = (Some(Arc::clone(name)), Some(Arc::clone(name)));
                }
            }
        }
        met.try_reserve(shape.children.len()).map_err(starved)?;
        met.extend(shape.children.iter().enumerate().map(|(pos, child)| (child, pos, Some(next))));
        next = next.saturating_add(1);
    }
    Ok(made.into_iter().collect())
}

/// The groups of the file on the page that are [`Apart`]. A step for each group looked at, on the page and in the file; the very shapes of the top level that the file
/// holds are not.
fn differing(page: &Page, held: PageBasis<'_>, work: &mut Work) -> Result<Apart, String> {
    let mut out = Apart::default();
    let PageBasis::Index(index) = held else { return Ok(out) };
    let Some(was) = index.held_page().map(diacraft_odg::HeldPage::page) else { return Ok(out) };
    // The shapes of the top level before the first one that is not the very shape the file holds, and after the last one, are as they were.
    let same = |(a, b): &(&Arc<Shape>, &Arc<Shape>)| Arc::ptr_eq(a, b);
    let front = was.shapes.iter().zip(page.shapes.iter()).take_while(same).count();
    let rest = was.shapes.len().min(page.shapes.len()).saturating_sub(front);
    let back = was.shapes.iter().rev().zip(page.shapes.iter().rev()).take(rest).take_while(same).count();
    let mut of_file: HashMap<u32, (&Arc<Shape>, Option<&str>)> = HashMap::new();
    for (in_the_file, page) in [(true, &**was), (false, page)] {
        let mut stack: Vec<&Arc<Shape>> =
            page.shapes.iter().take(page.shapes.len().saturating_sub(back)).skip(front).filter(|shape| is_drawn_group(shape)).collect();
        while let Some(shape) = stack.pop() {
            work.tick(1)?;
            stack.extend(shape.children.iter().filter(|shape| is_drawn_group(shape)));
            let name = shape.name_u.as_deref().filter(|name| !name.is_empty());
            if in_the_file {
                of_file.insert(shape.id, (shape, name));
            } else if let Some(&(held, held_name)) = of_file.get(&shape.id)
                && !Arc::ptr_eq(held, shape)
            {
                if !Arc::ptr_eq(&held.sheet, &shape.sheet) {
                    out.edited.insert(shape.id);
                }
                if held_name != name && index.given().get(&shape.id).is_none_or(|names| Some(&*names.given) != name) {
                    out.renamed.insert(shape.id);
                }
            }
        }
    }
    Ok(out)
}

/// The groups of the file that hold what its entries did not give them ([`diacraft_odg::groups_with_new_data`]), of those that need a name of their own to hold it: the
/// `edited` ones with no name, or one that is `shared`. Charged as the walks of the groups are.
fn with_new_data(
    page: &Page,
    held: PageBasis<'_>,
    (groups, shared): (&[Group<'_>], IsShared<'_>),
    edited: &HashSet<u32>,
    work: &mut Work,
) -> Result<HashSet<u32>, String> {
    let PageBasis::Index(index) = held else { return Ok(HashSet::new()) };
    let without = |group: &&Group<'_>| !group.new && (group.name.is_empty() || shared(group)) && edited.contains(&group.id);
    let candidates: HashSet<u32> = groups.iter().filter(without).map(|group| group.id).collect();
    let Some(was) = index.held_page().map(diacraft_odg::HeldPage::page).filter(|_| !candidates.is_empty()) else { return Ok(HashSet::new()) };
    let found = diacraft_odg::groups_with_new_data(was, page, &candidates, work.cap.saturating_sub(work.steps));
    work.tick(found.steps)?;
    if found.over {
        work.tick(u64::MAX)?;
    }
    Ok(found.ids)
}

/// Every group of the page in pre-order, back to front, a step for each shape. A group of the file that is `renamed` counts as a new one.
fn groups_of<'n>(
    page: &'n Page,
    positions: &[(usize, bool)],
    held: PageBasis<'n>,
    (before, renamed): (&Flattened, &HashSet<u32>),
    is_a_group: &dyn Fn(&Shape) -> bool,
    work: &mut Work,
) -> Result<Vec<Group<'n>>, String> {
    let starved = || "there is not enough memory to save the new shapes".to_owned();
    let new_tops: HashSet<usize> = positions.iter().filter(|(_, mixed)| !mixed).map(|(p, _)| *p).collect();
    let mut groups: Vec<Group<'n>> = Vec::new();
    // Each with whether it is under a new shape of the top level, whether it is on the top level itself, and whether it is inside a group that the copy has as the drawing does.
    let mut stack: Vec<(&'n Arc<Shape>, bool, bool, bool)> = Vec::new();
    stack.try_reserve(page.shapes.len()).map_err(|_| starved())?;
    stack.extend(page.shapes.iter().enumerate().rev().map(|(at, s)| (s, new_tops.contains(&at), true, false)));
    while let Some((shape, under, top, inside)) = stack.pop() {
        work.tick(1)?;
        if !is_a_group(shape) {
            continue;
        }
        let own = shape.name_u.as_deref().unwrap_or_default();
        // A group of the file moved into a new group is the file's still, and keeps its name: in a save into the file, a group is new when the file lacks it, or it is a shape of the top level the
        // copy makes. One that an earlier save wrote is the file's too, but is named again when it has no name: the copy made of it now holds the same one. One the file holds as a plain shape is new.
        let (name, new) = match held {
            PageBasis::Model => (own, under),
            PageBasis::Index(index) => {
                let earlier = before.was_flattened(page.id, shape.id);
                let drawn = index.given().get(&shape.id).filter(|names| *names.given == *own).map(|names| &*names.drawn);
                let new = !held.holds(shape) || holds_shapes_again(shape, held);
                (
                    drawn.unwrap_or(own),
                    new || renamed.contains(&shape.id) || if own.is_empty() { earlier || (top && under) } else { top && under && !earlier },
                )
            }
        };
        groups.try_reserve(1).map_err(|_| starved())?;
        let kept = matches!(held, PageBasis::Model) && held.holds(shape);
        groups.push(Group { id: shape.id, name, new, gained: false, kept, inside: inside && !kept });
        stack.try_reserve(shape.children.len()).map_err(|_| starved())?;
        // (A new shape of the top level is made anew, whatever it holds.)
        let as_drawn = inside || (kept && !(top && under));
        stack.extend(shape.children.iter().rev().map(|c| (c, under, false, as_drawn)));
    }
    Ok(groups)
}

/// The shapes of page `page` that a comment, a data link or an issue names: the writer gives each group among them its `ID`, in an entry keyed by the group's name.
fn named_outside(doc: &Document, page: u32) -> Vec<u32> {
    let comments = doc.comments.iter().filter(|c| c.page == page).filter_map(|c| c.shape);
    let issues = doc.validation.issues.iter().filter(|i| i.page == Some(page)).filter_map(|i| i.shape);
    let links = doc.data_sets.iter().flat_map(|set| set.links_on_page(page)).map(|(shape, _)| shape);
    comments.chain(issues).chain(links).collect()
}
