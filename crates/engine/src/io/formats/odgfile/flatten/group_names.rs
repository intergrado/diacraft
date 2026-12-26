//! The names the groups of a page are written with: a group's data, `ID` and link to a master are found in DiaCraft's document file by the group's `draw:name`, which must be
//! unique among the page's groups.
//!
//! * **A new group with no name** that DiaCraft's document file carries data for is named `Group_<ID>`, in the copy the writer is given.
//! * **A name that several groups share**, one of them new and one of them with such data, stays the first's: the group of the file that has it, or else the first new one from the back. Each other
//!   new group is drawn as `<name>_<ID>`. The drawing and the copy keep the name it was given; the writer is told the one to draw, writes it, and says the given one in the group's entry.
//!
//! * **A group of the file that a person gives a name another group of the page has, or whose name an undo takes away**, is named as a new one is: its element is written with another name anyway.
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
    /// Those of them that are groups of the file, which the copy holds as the drawing does.
    pub(super) of_the_file: HashMap<u32, Arc<str>>,
    /// The names to draw groups with whose own another group of the page has.
    pub(super) drawn: Vec<(u32, Arc<str>)>,
}

/// One group of the page: its `ID`, the name the file has for it or would have (empty for none), and whether it is new to the file.
struct Group<'n> {
    id: u32,
    name: &'n str,
    new: bool,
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
}

impl Shared {
    /// Whether `group`, one of them, is drawn under another name.
    fn moves(&self, group: &Group<'_>) -> bool {
        if self.all {
            return self.first != Some(group.id);
        }
        group.new && self.any_new && self.any_key && self.first_of_file.or(self.first) != Some(group.id)
    }
}

/// The names of the groups of `page`, those of its shapes that show their master's shapes among them (`shown`), whose new shapes stand at `positions` (each with whether it is a group of the file walked for its new members). `held` says what the file holds of the page, and
/// `flat_file` that it is a flat one, which has no entry to say a given name in: a shared name stays there. Nothing is done for a page with no new group.
///
/// **A drawing saved with no file** may hold groups that came from one, whose names are shared as that file had them. They are the file's, and keep them, unless one of them has data or a link to a
/// master: its entry is refused under a shared name, so the first of them keeps the name and each other is drawn under another, as new ones are.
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
    let renamed = if flat_file { HashSet::new() } else { renamed(page, held, work)? };
    if !any_new && renamed.is_empty() && !(no_file && page.shapes.iter().any(|s| is_a_group(s))) {
        return Ok(named);
    }
    let groups = groups_of(page, positions, held, (before, &renamed), &is_a_group, work)?;
    let mut counts: HashMap<&str, u32> = HashMap::new();
    for group in &groups {
        let count = counts.entry(group.name).or_insert(0);
        *count = count.saturating_add(1);
    }
    let shared = |group: &Group<'_>| !flat_file && !group.name.is_empty() && counts.get(group.name).is_some_and(|n| *n > 1);
    if !groups.iter().any(|group| (group.new && group.name.is_empty()) || shared(group)) {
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
    // (A save into the file keeps the style and the points of a new group, such as a copy of another program's, in its entry. So does the entry of a name that was taken away.)
    let has_a_look = |group: &Group<'_>| !no_file && group.new && keys.looks.contains(&group.id);
    let mut names: HashMap<&str, Shared> = HashMap::new();
    for group in groups.iter().filter(|group| shared(group)) {
        let name = names.entry(group.name).or_default();
        name.any_new |= group.new;
        // (A shape that shows its master's shapes has a link to it, which its entry holds.)
        let linked = shown.contains(&(page.id, group.id));
        name.any_key |= linked || has_a_look(group) || keys.ids.contains(&group.id);
        name.all |= no_file && !group.new && (linked || keys.data.contains(&group.id));
        name.first.get_or_insert(group.id);
        if !group.new {
            name.first_of_file.get_or_insert(group.id);
        }
    }
    let mut taken: HashSet<String> = HashSet::new();
    for group in &groups {
        let stem = if group.name.is_empty() {
            if !group.new || !(has_a_look(group) || shown.contains(&(page.id, group.id)) || keys.ids.contains(&group.id)) {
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
            if renamed.contains(&group.id) {
                named.of_the_file.insert(group.id, Arc::clone(&name));
            }
            named.unnamed.insert(group.id, name);
        } else {
            named.drawn.push((group.id, name));
        }
    }
    Ok(named)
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

/// The groups of the file on the page that have another name in the drawing than in the file, or none there: none of them is new, and a save writes the name of each. (A group
/// that the file holds under a name made for it has the name it was given.) A step for each group looked at, on the page and in the file; the very shapes that the file holds are not.
fn renamed(page: &Page, held: PageBasis<'_>, work: &mut Work) -> Result<HashSet<u32>, String> {
    let mut out = HashSet::new();
    let PageBasis::Index(index) = held else { return Ok(out) };
    let Some(was) = index.held_page().map(diacraft_odg::HeldPage::page) else { return Ok(out) };
    // The shapes of the top level before the first one that is not the very shape the file holds, and after the last one, are as they were.
    let same = |(a, b): &(&Arc<Shape>, &Arc<Shape>)| Arc::ptr_eq(a, b);
    let front = was.shapes.iter().zip(page.shapes.iter()).take_while(same).count();
    let rest = was.shapes.len().min(page.shapes.len()).saturating_sub(front);
    let back = was.shapes.iter().rev().zip(page.shapes.iter().rev()).take(rest).take_while(same).count();
    let mut names: HashMap<u32, Option<&str>> = HashMap::new();
    for (of_the_file, page) in [(true, &**was), (false, page)] {
        let mut stack: Vec<&Arc<Shape>> =
            page.shapes.iter().take(page.shapes.len().saturating_sub(back)).skip(front).filter(|shape| is_drawn_group(shape)).collect();
        while let Some(shape) = stack.pop() {
            work.tick(1)?;
            stack.extend(shape.children.iter().filter(|shape| is_drawn_group(shape)));
            let name = shape.name_u.as_deref().filter(|name| !name.is_empty());
            if of_the_file {
                names.insert(shape.id, name);
            } else if names.get(&shape.id).is_some_and(|was| *was != name)
                && index.given().get(&shape.id).is_none_or(|names| Some(&*names.given) != name)
            {
                out.insert(shape.id);
            }
        }
    }
    Ok(out)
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
    // Each with whether it is under a new shape of the top level, and whether it is on the top level itself.
    let mut stack: Vec<(&'n Arc<Shape>, bool, bool)> = Vec::new();
    stack.try_reserve(page.shapes.len()).map_err(|_| starved())?;
    stack.extend(page.shapes.iter().enumerate().rev().map(|(at, s)| (s, new_tops.contains(&at), true)));
    while let Some((shape, under, top)) = stack.pop() {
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
        groups.push(Group { id: shape.id, name, new });
        stack.try_reserve(shape.children.len()).map_err(|_| starved())?;
        stack.extend(shape.children.iter().rev().map(|c| (c, under, false)));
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
