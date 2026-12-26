//! The Protection locks: where an edit a person asks for meets a shape's locks (`docs/commands/shapes.md` "Locks").
//! Each lock has rows of its own in the specification.
//!
//! This is the one place the rules are read: every route of a lock asks here, as every move asks `move_lock`. A lock is on when its value is not 0:
//! what its formula works out to now, on the shape or inherited from its master or the root style (`style-any`), an error reading 0. It bars the commands
//! a person or a program runs, never a write in the ShapeSheet, a layout, glue or a theme. A shape a lock bars is **passed over** and listed (`locked`)
//! with words that say why ([`passed_words`], the project rule); when every shape named is passed over, the command is refused in those words and changes nothing.

pub mod move_lock;
pub mod protection;

mod deletable;
mod lock;
mod lock_reader;
mod passed;
pub(crate) mod settings;
mod size_locks;
mod split;
mod turn_lock;
mod words;

pub use deletable::Deletable;
pub use lock::Lock;
pub use passed::Passed;
pub use size_locks::{SizeLocks, Sizes};
pub use words::{kept_for_delete_lock, passed_words};

pub(crate) use lock_reader::LockReader;
pub(crate) use size_locks::{proportional_low, size_refusal};
pub(crate) use turn_lock::{flip_passed, turn_passed, turn_refusal};
pub(crate) use words::{refusal, with_clear_lock};

pub(crate) use deletable::{deletable_for, split_along};
use split::split_deletable;
use std::collections::{HashSet, VecDeque};

use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::Problem;
use super::container::{Holders, last_phases};
use super::read::Reader;
use super::scan;

/// How a refusal by a Protection lock ends: how to free the shape.
pub(crate) const CLEAR_LOCK: &str = "; a lock is cleared in the Protection dialog or the ShapeSheet";

/// The most shapes inside one shape the delete's look at its members reads: a group's members to any depth, all on one budget for the call.
pub(crate) const MAX_LOOKED_INSIDE: usize = 200_000;

/// **The setting the commands use: [`GroupDelete::Whole`]**, observed: "Deleting or cutting a whole group removes it with
/// its members, even members with LockDelete = 1, in one undo step. A LockDelete = 1 shape selected on its own, whether a member inside its group or a top-level shape, is not
/// removed and gets no undo step. In a mixed selection, the shapes that are not locked are removed, and the locked ones (a group with its own LockDelete = 1, plus its members)
/// stay. Cut on a locked shape removes nothing, but still copies to the clipboard." And, the owner's own addition to the reference, which shows nothing: a short status-bar note
/// names the locked shapes that stayed (the answer's `says`), with no dialog.
pub const GROUP_DELETE: GroupDelete = GroupDelete::Whole;

// ---- selection ----------------------------------------------------------------------------------------------------------------------

/// The box of Protect Document that guards shapes.
const PROTECT_SHAPES: &str = "ProtectShapes";

/// Why a shape named was passed over.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// Its own lock.
    Own(Lock),
    /// It holds a shape, `member` by its name, whose lock bars the act: a group deleted with a member locked against deletion under [`GroupDelete::Refuse`], and a list selected
    /// itself that holds such a shape and stays for it (`split_holders`; it may still give up its free items, `keep_list_items`).
    Holds { member: String, lock: Lock },
    /// It is in a group, `group` by its name, whose `LockGroup` keeps its members.
    InGroup { group: String },
    /// It is a phase that its flowchart keeps, which would have none without it. No lock keeps it.
    LastPhase,
    /// It is on a locked layer, by the layer's name, for a command that passes such a shape over.
    OnLockedLayer { layer: String },
}

/// What a delete or a cut of a group does when a member of it, at any depth, holds `LockDelete`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupDelete {
    /// The former project rule, "a group is deleted whole or not at all": the group is passed over, naming the member. Kept as a setting, tested, not used.
    Refuse,
    /// The group is deleted whole, the member with it; a locked shape selected by itself, a member inside its group or a shape at the top of the page, is not removed.
    Whole,
}

/// How the shapes of a holder are treated in the walk of [`deletable_with`].
#[derive(Clone, Copy, PartialEq, Eq)]
enum Frame {
    /// The holder goes, as one named: its free shapes go with it.
    Goes,
    /// The holder goes, as one a kept holder gave up: its free shapes are given up with it.
    GivenUp,
    /// The holder stays for its own lock: its free shapes are given up.
    Kept,
}

/// What the walk of [`walk`] finds: the shapes given up, the shapes held by what goes, the shapes the locks keep, and the free connectors between two shapes that a holder which stays holds, of which
/// [`connectors_given_up`] says whether they go.
struct Taken {
    given_up: Vec<u32>,
    held: Vec<u32>,
    passed: Vec<Passed>,
    between: Vec<u32>,
}

/// Whether `lock` is on for the shape `sheet` now: its value, its own or inherited, is not 0; a cell that holds none, and an error, read 0.
pub(crate) fn is_on(reader: &Reader<'_>, sheet: &SheetRef, lock: Lock) -> bool {
    let value = reader.number(sheet, lock.cell());
    value != 0.0 && !value.is_nan()
}

/// The name a shape is shown by in the words (`move_lock`'s).
pub(crate) fn name_of(doc: &Document, at: &ShapeRef, id: u32) -> String {
    super::move_lock::shown_name(doc, at, id)
}

/// The shapes `ids` named on a page, split by `lock` on each shape itself (the one partition): the `ID`s that are free, in the order named, and the shapes passed
/// over. An `ID` that is not on the page is kept with the free ones, for the command to refuse in its own words. Found in one walk of the page.
pub(crate) fn split_own(doc: &Document, page: u32, ids: &[u32], lock: Lock) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut free = Vec::with_capacity(ids.len());
    let mut passed: Vec<Passed> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    for id in ids {
        match named.get(*id) {
            Some(at) if is_on(&reader, &SheetRef::Shape(at.clone()), lock) => {
                if seen.insert(*id) {
                    passed.push(Passed { id: *id, name: name_of(doc, at, *id), why: Why::Own(lock) });
                }
            }
            _ => free.push(*id),
        }
    }
    Ok((free, passed))
}

/// The group above the shape at `at`, at any depth, that holds `LockGroup` (its members are not deleted, cut, taken out or grouped apart):
/// the nearest such group, by its name. `None` for a shape at the top of the page, and for one no group above holds the lock.
pub(crate) fn locked_group_above(doc: &Document, reader: &Reader<'_>, at: &ShapeRef) -> Option<String> {
    let depth = at.path.len();
    for keep in (1..depth).rev() {
        let group = ShapeRef { owner: at.owner, path: at.path.get(..keep)?.to_vec() };
        if is_on(reader, &SheetRef::Shape(group.clone()), Lock::Group) {
            let id = doc.shape(&group).map_or(0, |s| s.id);
            return Some(name_of(doc, &group, id));
        }
    }
    None
}

/// The refusal when a look at members runs out of budget before it has looked at every shape.
pub(crate) fn too_many_in_look() -> Problem {
    Problem::failed("too many shapes to check for shapes locked against deletion")
}

/// The first shape below `at` (its members, to any depth) whose `LockDelete` is on, by its name, charging `budget` for every shape looked at. `None` when none is. A look that
/// runs out of budget before it has looked at every shape refuses in words, so the shape is not taken for free of locked members.
fn locked_member(doc: &Document, reader: &Reader<'_>, at: &ShapeRef, budget: &mut usize) -> Result<Option<String>, Problem> {
    let Some(shape) = doc.shape(at) else { return Ok(None) };
    let mut stack: Vec<ShapeRef> = (0..shape.children.len()).filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)).collect();
    while let Some(member) = stack.pop() {
        let Some(m) = doc.shape(&member).filter(|m| !m.del) else { continue };
        if *budget == 0 {
            return Err(too_many_in_look());
        }
        *budget -= 1;
        if is_on(reader, &SheetRef::Shape(member.clone()), Lock::Delete) {
            return Ok(Some(name_of(doc, &member, m.id)));
        }
        if member.path.len() < super::MAX_GROUP_DEPTH {
            stack.extend((0..m.children.len()).filter_map(|i| u32::try_from(i).ok()).map(|i| member.child(i)));
        }
    }
    Ok(None)
}

/// Refuses a rebuild that would delete any shape among `ids` or inside them whose `LockDelete` is on: the locked shapes are named by
/// [`refusal`]. A look that runs out of budget before it has looked at every shape refuses in words, not passing. Nothing is deleted here.
pub(crate) fn refuse_deleting_locked(doc: &Document, page: u32, ids: &[u32]) -> Result<(), Problem> {
    refuse_deleting_locked_within(doc, page, ids, MAX_LOOKED_INSIDE)
}

/// [`refuse_deleting_locked`] with the look's budget given.
fn refuse_deleting_locked_within(doc: &Document, page: u32, ids: &[u32], max_looked: usize) -> Result<(), Problem> {
    if ids.is_empty() {
        return Ok(());
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut passed = Vec::new();
    let mut seen = HashSet::new();
    let mut budget = max_looked;
    for id in ids {
        let Some(top) = named.get(*id) else { continue };
        let mut stack = vec![top.clone()];
        while let Some(at) = stack.pop() {
            let Some(shape) = doc.shape(&at).filter(|s| !s.del) else { continue };
            if budget == 0 {
                return Err(too_many_in_look());
            }
            budget -= 1;
            if is_on(&reader, &SheetRef::Shape(at.clone()), Lock::Delete) && seen.insert(shape.id) {
                passed.push(Passed { id: shape.id, name: name_of(doc, &at, shape.id), why: Why::Own(Lock::Delete) });
            }
            if at.path.len() < super::MAX_GROUP_DEPTH {
                let count = shape.children.len();
                stack.extend((0..count).rev().filter_map(|i| u32::try_from(i).ok()).map(|i| at.child(i)));
            }
        }
    }
    if passed.is_empty() { Ok(()) } else { Err(refusal(&passed, "deleted")) }
}

/// The shapes inside the shape `id`, to any depth, itself left out, each once, in the order a walk breadth first finds them: what a delete of a container takes.
fn all_inside(holders: &Holders<'_>, id: u32) -> Result<Vec<u32>, Problem> {
    let mut seen: HashSet<u32> = std::iter::once(id).collect();
    let mut found: Vec<u32> = Vec::new();
    let mut queue: VecDeque<u32> = std::iter::once(id).collect();
    while let Some(next) = queue.pop_front() {
        for member in holders.parts(next)? {
            if seen.insert(member) {
                found.push(member);
                queue.push_back(member);
            }
        }
    }
    Ok(found)
}

/// Whether the shape `id`'s own `LockDelete` is on.
fn delete_locked(holders: &Holders<'_>, reader: &Reader<'_>, id: u32) -> bool {
    holders.shape_ref(id).is_some_and(|at| is_on(reader, &SheetRef::Shape(at), Lock::Delete))
}

/// The first shape locked against deletion that a list at or below `root` holds, to any depth, a list whose own `LockDelete` is off. `None` when no such list holds one.
fn locked_in_a_list(holders: &Holders<'_>, reader: &Reader<'_>, root: u32) -> Result<Option<u32>, Problem> {
    let locked = |id: u32| delete_locked(holders, reader, id);
    let mut below = all_inside(holders, root)?;
    if !below.iter().any(|id| locked(*id)) {
        return Ok(None);
    }
    below.insert(0, root);
    for list in below {
        if holders.is_list(list)?
            && !locked(list)
            && let Some(found) = all_inside(holders, list)?.into_iter().find(|id| locked(*id))
        {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

/// The words of why `id` is passed over, holding `member` which is locked against deletion.
fn holds_locked(doc: &Document, holders: &Holders<'_>, id: u32, member: u32) -> Passed {
    let name = |shape: u32| holders.shape_ref(shape).map_or_else(|| format!("Sheet.{shape}"), |at| name_of(doc, &at, shape));
    Passed { id, name: name(id), why: Why::Holds { member: name(member), lock: Lock::Delete } }
}

/// Whether `asked` is the one shape of the flowchart of the frame `frame` among the shapes `selected`: no other shape inside the frame, at any depth, nor the frame, is selected.
fn alone_of_the_flowchart(holders: &Holders<'_>, frame: u32, asked: u32, selected: &HashSet<u32>) -> Result<bool, Problem> {
    let mut flowchart = all_inside(holders, frame)?;
    flowchart.push(frame);
    Ok(!flowchart.into_iter().any(|id| id != asked && selected.contains(&id)))
}

/// The frame that `list`, a list selected itself that goes, takes with it ("The list goes when all its items are free, and the whole flowchart goes with it":
/// observed for a flowchart's list of two free lanes; the conditions are a project rule). It is the frame of the Cross-Functional
/// Flowchart whose list of lanes `list` is ([`Holders::flowchart_of`], never a BPMN pool's), when its own `LockDelete` is 0, it is on no locked layer (its Lock Container is not asked)
/// and stands in no container, it holds nothing of its own but the list of lanes and the list of phases, and no shape of the list of phases is locked against deletion or on a locked
/// layer. `None` otherwise, and the frame stays, also for a list that holds no lane (no row reads one). A list that goes by itself holds no shape locked against deletion
/// ([`split_holders`] passes over one that does), and one that a selected frame takes along has its frame decided already, so what the lanes hold is not asked.
fn frame_along(doc: &Document, page: u32, holders: &Holders<'_>, reader: &Reader<'_>, list: u32) -> Result<Option<u32>, Problem> {
    let Some((frame, phases)) = holders.flowchart_of(list)? else { return Ok(None) };
    if holders.parts(list)?.is_empty() {
        return Ok(None);
    }
    if delete_locked(holders, reader, frame) || holders.keeps(frame)? || holders.stands_in_one(frame)? {
        return Ok(None);
    }
    if holders.parts(frame)?.into_iter().any(|part| part != list && Some(part) != phases) {
        return Ok(None);
    }
    if let Some(phases) = phases {
        let mut of_phases = all_inside(holders, phases)?;
        of_phases.push(phases);
        if of_phases.iter().any(|id| delete_locked(holders, reader, *id)) || super::layers::first_locked(doc, page, &of_phases)?.is_some() {
            return Ok(None);
        }
    }
    Ok(Some(frame))
}

/// The frames that the lists of `named`, shapes selected that go, take with them ([`frame_along`]), each once and left out when it is among the shapes `decided` (a frame that is
/// selected itself is decided by its own lock), and each marked decided.
fn frames_along(
    doc: &Document,
    page: u32,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    named: &[u32],
    decided: &mut HashSet<u32>,
) -> Result<Vec<u32>, Problem> {
    let mut frames = Vec::new();
    for id in named {
        if !holders.is_list(*id)? {
            continue;
        }
        if let Some(frame) = frame_along(doc, page, holders, reader, *id)?
            && decided.insert(frame)
        {
            frames.push(frame);
        }
    }
    Ok(frames)
}

/// What the containers and the frames among `free`, shapes named that go, take along: what they hold at any depth, but what a shape locked against deletion holds, which stays
/// with it. A list among them that is inside another of them is among the answer too.
fn taken_along(holders: &Holders<'_>, reader: &Reader<'_>, free: &[u32]) -> Result<HashSet<u32>, Problem> {
    let mut taken: HashSet<u32> = HashSet::new();
    let mut queue: VecDeque<u32> = VecDeque::new();
    for id in free {
        if !holders.is_list(*id)? {
            queue.push_back(*id);
        }
    }
    while let Some(next) = queue.pop_front() {
        for member in holders.parts(next)? {
            if !delete_locked(holders, reader, member) && taken.insert(member) {
                queue.push_back(member);
            }
        }
    }
    Ok(taken)
}

/// The shapes of `free` that are a list holding a shape locked against deletion, and that no container or frame among them takes along, are passed over, each naming the first
/// such shape: such a list stays, and gives up its free items ([`keep_list_items`]). Every other shape goes: a container and a frame
/// never stay for what they hold, and a list that one takes along goes with it, its locked items staying. → the shapes still free, in the order named, and the ones passed over.
pub(crate) fn split_holders(doc: &Document, holders: &Holders<'_>, reader: &Reader<'_>, free: Vec<u32>) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    let along = taken_along(holders, reader, &free)?;
    let mut still = Vec::with_capacity(free.len());
    let mut passed = Vec::new();
    for id in free {
        if holders.is_list(id)?
            && !along.contains(&id)
            && let Some(member) = locked_in_a_list(holders, reader, id)?
        {
            passed.push(holds_locked(doc, holders, id, member));
        } else {
            still.push(id);
        }
    }
    Ok((still, passed))
}

/// The shapes `ids` a delete or a cut names that it takes, and the ones the locks keep: `split_deletable`,
/// then the shapes that the containers and the lists among them hold, each by its own lock. What `shape.delete` and `edit.cut` ask.
///
/// **A delete never refuses the whole for one locked shape** (observed for a BPMN pool and a Cross-Functional Flowchart; the general rule is ours): every locked shape stays,
/// and every other shape named goes. A container or a frame goes whatever it holds. What it takes along leaves out a locked member **together with what that member holds**
/// (observed for a locked lane), and each shape selected is asked by its own lock, so with Select All a locked lane keeps its locked shapes alone. A locked phase holds no
/// shape in this sense. Lock Container on a frame or a list changes nothing in this.
///
/// **A container or list kept by its own `LockDelete` still gives up the free shapes it holds** in the same undo step (observed: a list with its own
/// `LockDelete` 1 deleted alone stays with its own members and its list's items go, "Undo Delete" giving all back; unlocked shapes are removed,
/// locked ones stay, in one undo step for what was removed). What it gives up goes through the same locks as named shapes. A locked container (Lock
/// Container) loses no member, so gives up none. A flowchart's kept lanes list keeps its locked lanes and what they hold (`keep_locked_lanes`).
///
/// **A flowchart's list of lanes selected itself with no locked shape takes the whole flowchart with it**: its frame, the list of phases and the phases
/// (observed; `frame_along` says when the frame stays instead). The frame is in `frames` and in `held`.
///
/// **A list selected itself, with no frame or container taking it along, that holds a locked shape stays**, and its free items go (observed for a locked item and a free one,
/// and for a locked shape in a free lane; `keep_list_items` says how far). Its locked items are listed after the list and keep all they hold. A list whose items are all locked
/// gives up nothing (observed).
/// **A connector glued to two shapes is a member of what holds both**, and goes with a holder that goes unless its own lock keeps it. A holder that stays keeps it with the two
/// shapes, and gives it up when one of them goes ([`connectors_given_up`]; ours).
/// **A phase goes alone**, whatever stands in it and is locked (observed). The only one of a flowchart or a pool stays (observed), and so do all when all are named without it (`without_last_phases`).
/// **After a container round a classifier list and its items goes, the one locked item that stayed is the shape to select** (`select_after`).
pub fn deletable(doc: &Document, page: u32, ids: &[u32]) -> Result<Deletable, Problem> {
    deletable_with(doc, page, ids, GROUP_DELETE)
}

/// [`deletable()`] with the group rule `policy` in place of [`GROUP_DELETE`]: what a test of each setting asks.
pub fn deletable_with(doc: &Document, page: u32, ids: &[u32], policy: GroupDelete) -> Result<Deletable, Problem> {
    let (ids, last) = without_last_phases(doc, page, ids)?;
    let split = split_deletable(doc, page, &ids, policy)?;
    let mut passed: Vec<Passed> = last.into_iter().chain(split.passed).collect();
    // No container or list among the shapes named: nothing else is taken or given up, and the page is not read again.
    if !split.holders && split.kept_holders.is_empty() {
        return Ok(Deletable { named: split.free, passed, tied: split.tied, ..Deletable::default() });
    }
    let holders = Holders::read(doc, page)?;
    let reader = Reader::new(doc);
    // Every shape named is decided by its own lock; each shape inside one is decided once, by its own.
    let selected: HashSet<u32> = ids.iter().copied().collect();
    let mut decided = selected.clone();
    let (named, whole) = split_holders(doc, &holders, &reader, split.free)?;
    // The lists that stay first, so that what walks does not take a shape of a locked item.
    let (free_items, between) = keep_list_items(doc, &holders, &reader, whole, &mut decided, &mut passed)?;
    let mut queue: VecDeque<(u32, Frame)> = holders.but_phases(&named)?.into_iter().map(|id| (id, Frame::Goes)).collect();
    for id in holders.but_phases(&split.kept_holders)? {
        if !holders.keeps(id)? {
            keep_locked_lanes(doc, &holders, &reader, id, &selected, &mut decided, &mut passed)?;
            queue.push_back((id, Frame::Kept));
        }
    }
    let mut given_up = Vec::new();
    for item in free_items {
        if decided.insert(item) {
            given_up.push(item);
            queue.push_back((item, Frame::GivenUp));
        }
    }
    let frames = frames_along(doc, page, &holders, &reader, &named, &mut decided)?;
    queue.extend(frames.iter().map(|id| (*id, Frame::Goes)));
    let going: Vec<u32> = queue.iter().filter(|(_, how)| *how != Frame::Kept).map(|(id, _)| *id).collect();
    keep_what_locked_members_hold(doc, &holders, &reader, &going, &mut decided, &mut passed)?;
    let mut taken = Taken { given_up, held: frames.clone(), passed, between };
    walk(doc, &holders, &reader, queue, &mut decided, &mut taken)?;
    connectors_given_up(&holders, &named, &mut decided, &mut taken)?;
    let select_after = select_after(&holders, &reader, &selected, &named, &taken.passed)?;
    Ok(Deletable { named, given_up: taken.given_up, held: taken.held, frames, passed: taken.passed, select_after, tied: true })
}

/// The shapes `ids` that a delete or a cut names without the phases that their flowchart keeps ([`last_phases`]), and those phases, passed over.
fn without_last_phases(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    let last = last_phases(doc, page, ids)?;
    let named = scan::Named::of(doc, page, last.iter().copied())?;
    let passed = last.iter().filter_map(|id| named.get(*id).map(|at| Passed { id: *id, name: name_of(doc, at, *id), why: Why::LastPhase })).collect();
    Ok((ids.iter().copied().filter(|id| !last.contains(id)).collect(), passed))
}

/// The shapes to select after a delete or a cut of the shapes `selected`: **the one locked item of a list that stayed**, when a container went round the list and each of its
/// items (observed; how far it reaches is a project rule). All of these hold: the
/// container is the one shape selected, and it goes (`named`); it is no flowchart's frame and no BPMN pool's; the one shape that the locks keep (`passed`) is an item of a list
/// typed `List` that the container holds, locked by its own lock; the container holds each item of that list; no other item of the list is locked; and neither the container nor
/// the list is under Lock Container or on a locked layer. Empty in every other case, in which nothing is selected after (observed for a flowchart's frame, a pool's frame and a
/// Classic container round shapes).
fn select_after(holders: &Holders<'_>, reader: &Reader<'_>, selected: &HashSet<u32>, named: &[u32], passed: &[Passed]) -> Result<Vec<u32>, Problem> {
    let (Some(container), [stayed]) = (named.first().copied(), passed) else { return Ok(Vec::new()) };
    if selected.len() != 1 || !selected.contains(&container) || !delete_locked(holders, reader, stayed.id) {
        return Ok(Vec::new());
    }
    if holders.is_frame(container)? || holders.keeps(container)? {
        return Ok(Vec::new());
    }
    let parts = holders.parts(container)?;
    let held: HashSet<u32> = parts.iter().copied().collect();
    for list in parts {
        if !holders.is_typed_list(list) || holders.keeps(list)? {
            continue;
        }
        let items = holders.list_members_of(list)?;
        let locked = items.iter().filter(|item| delete_locked(holders, reader, **item)).count();
        if locked == 1 && items.contains(&stayed.id) && items.iter().all(|item| held.contains(item)) {
            return Ok(vec![stayed.id]);
        }
    }
    Ok(Vec::new())
}

/// Lists each shape of `whole`, the lists that stay, as passed over. Such a list gives up its free items, and its locked items are listed after it, each with all inside it
/// decided so that nothing of it is taken. A list under Lock Container or on a locked layer gives up none, one whose items are all locked
/// gives up nothing and lists none, and a flowchart's list of lanes with no locked lane gives up nothing while its frame is on a locked layer. A connector from item to item is no item: it does not say
/// whether all are locked. → the free items, which the caller takes, and the free connectors between two of them ([`connectors_given_up`]).
fn keep_list_items(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    whole: Vec<Passed>,
    decided: &mut HashSet<u32>,
    passed: &mut Vec<Passed>,
) -> Result<(Vec<u32>, Vec<u32>), Problem> {
    let (mut free, mut between) = (Vec::new(), Vec::new());
    for list in whole {
        let id = list.id;
        passed.push(list);
        if holders.keeps(id)? {
            continue;
        }
        let (mut items, mut connectors) = (Vec::new(), Vec::new());
        for part in holders.parts(id)? {
            let kind = if holders.shapes_joined(part)?.is_some() { &mut connectors } else { &mut items };
            kind.push((part, delete_locked(holders, reader, part)));
        }
        if items.iter().all(|(_, locked)| *locked) {
            continue;
        }
        if !items.iter().any(|(_, locked)| *locked)
            && let Some((frame, _)) = holders.flowchart_of(id)?
            && holders.keeps(frame)?
        {
            continue;
        }
        for (parts, given) in [(items, &mut free), (connectors, &mut between)] {
            for (part, locked) in parts {
                if locked {
                    keep_item(doc, holders, part, decided, passed)?;
                } else {
                    given.push(part);
                }
            }
        }
    }
    Ok((free, between))
}

/// **A connector between two shapes that a holder which stays holds goes when one of the two goes**, and stays with them when both stay (ours): those of `taken.between`, given up with the rest. A
/// delete takes a connector with the shape it is glued to in any case; this is what makes a cut take it too, as it takes the other members.
fn connectors_given_up(holders: &Holders<'_>, named: &[u32], decided: &mut HashSet<u32>, taken: &mut Taken) -> Result<(), Problem> {
    if taken.between.is_empty() {
        return Ok(());
    }
    let going: HashSet<u32> = named.iter().chain(&taken.given_up).chain(&taken.held).copied().collect();
    for connector in std::mem::take(&mut taken.between) {
        let goes = holders.shapes_joined(connector)?.is_some_and(|ends| ends.iter().any(|shape| going.contains(shape)));
        if goes && decided.insert(connector) {
            taken.given_up.push(connector);
        }
    }
    Ok(())
}

/// **A locked member of what goes stays together with what it holds** (and "A container deleted or cut"): each locked item of a list
/// below `going` is listed and decided, and what every other locked member holds is decided, so that no walk takes it, also where a file names it beside its holder. A locked
/// phase or list of phases holds nothing in this sense: the list gives up its free phases, as a list kept by its own lock does.
fn keep_what_locked_members_hold(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    going: &[u32],
    decided: &mut HashSet<u32>,
    passed: &mut Vec<Passed>,
) -> Result<(), Problem> {
    let mut seen: HashSet<u32> = going.iter().copied().collect();
    let mut queue: VecDeque<u32> = going.iter().copied().collect();
    while let Some(next) = queue.pop_front() {
        for item in holders.list_members_of(next)? {
            if delete_locked(holders, reader, item) && !holders.is_phase_or_phases(item)? {
                keep_item(doc, holders, item, decided, passed)?;
            }
        }
        for member in holders.parts(next)? {
            if !seen.insert(member) {
                continue;
            }
            if !delete_locked(holders, reader, member) {
                queue.push_back(member);
            } else if !holders.is_phase_or_phases(member)? {
                decided.extend(all_inside(holders, member)?);
            }
        }
    }
    Ok(())
}

/// Lists `item`, a locked item of a list that stays, by its own lock, and marks it and all inside it decided, so that nothing of it is taken.
fn keep_item(doc: &Document, holders: &Holders<'_>, item: u32, decided: &mut HashSet<u32>, passed: &mut Vec<Passed>) -> Result<(), Problem> {
    if decided.insert(item)
        && let Some(at) = holders.shape_ref(item)
    {
        passed.push(Passed { id: item, name: name_of(doc, &at, item), why: Why::Own(Lock::Delete) });
    }
    decided.extend(all_inside(holders, item)?);
    Ok(())
}

/// **A flowchart's list of lanes with its own `LockDelete`, selected itself, keeps its locked lanes with all that they hold** (observed): each
/// locked lane is listed and decided before anything is walked, since a list of a file names a shape of a lane too. It holds when no other shape of the flowchart is selected and
/// the frame does not keep what it holds (a locked layer on it does: project rule). Any other list, and a container with its own lock, gives up what it did.
fn keep_locked_lanes(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    list: u32,
    selected: &HashSet<u32>,
    decided: &mut HashSet<u32>,
    passed: &mut Vec<Passed>,
) -> Result<(), Problem> {
    let Some((frame, _)) = holders.flowchart_of(list)? else { return Ok(()) };
    if holders.keeps(frame)? || !alone_of_the_flowchart(holders, frame, list, selected)? {
        return Ok(());
    }
    for lane in holders.list_members_of(list)? {
        if delete_locked(holders, reader, lane) {
            keep_item(doc, holders, lane, decided, passed)?;
        }
    }
    Ok(())
}

/// Walks what the holders of `queue` hold, breadth first, each shape not yet `decided` once and by its own lock: a free one goes (held by what goes, or given up by what stays) and
/// is looked into; a locked one stays and is listed, and gives up its free shapes if it is a frame that is not a locked container. A free connector between two shapes of a holder that stays waits in
/// `taken.between`.
fn walk(
    doc: &Document,
    holders: &Holders<'_>,
    reader: &Reader<'_>,
    mut queue: VecDeque<(u32, Frame)>,
    decided: &mut HashSet<u32>,
    taken: &mut Taken,
) -> Result<(), Problem> {
    while let Some((frame, how)) = queue.pop_front() {
        for member in holders.parts(frame)? {
            // A flowchart's frame that stays gives up its flowchart's shapes whatever its Lock Container says, and nothing that the lock holds.
            if how == Frame::Kept && holders.lock_holds(frame, member)? {
                continue;
            }
            if decided.contains(&member) {
                continue;
            }
            if how == Frame::Kept && !delete_locked(holders, reader, member) && holders.shapes_joined(member)?.is_some() {
                taken.between.push(member);
                continue;
            }
            decided.insert(member);
            let Some(at) = holders.shape_ref(member) else { continue };
            if is_on(reader, &SheetRef::Shape(at.clone()), Lock::Delete) {
                taken.passed.push(Passed { id: member, name: name_of(doc, &at, member), why: Why::Own(Lock::Delete) });
                if !holders.parts(member)?.is_empty() && !holders.keeps(member)? {
                    queue.push_back((member, Frame::Kept));
                }
                continue;
            }
            if how == Frame::Kept
                && let Some(inside) = locked_in_a_list(holders, reader, member)?
            {
                taken.passed.push(holds_locked(doc, holders, member, inside));
                continue;
            }
            let next = if how == Frame::Goes {
                taken.held.push(member);
                Frame::Goes
            } else {
                taken.given_up.push(member);
                Frame::GivenUp
            };
            queue.push_back((member, next));
        }
    }
    Ok(())
}

/// The shapes `ids` an ungroup names, split by `LockGroup`: a group that holds it, and a group inside one that does (taking it apart changes
/// the members of the locked group), are passed over.
pub(crate) fn split_ungroup(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    split_by(doc, page, ids, |reader, at| {
        if is_on(reader, &SheetRef::Shape(at.clone()), Lock::Group) {
            Some(Why::Own(Lock::Group))
        } else {
            locked_group_above(doc, reader, at).map(|group| Why::InGroup { group })
        }
    })
}

/// The shapes `ids` named, split by `why` asked of each shape found on the page (one walk of it): an `ID` not on the page is kept with the free ones.
fn split_by(doc: &Document, page: u32, ids: &[u32], why: impl Fn(&Reader<'_>, &ShapeRef) -> Option<Why>) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    if ids.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }
    let named = scan::Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let mut free = Vec::with_capacity(ids.len());
    let mut passed: Vec<Passed> = Vec::new();
    let mut seen: HashSet<u32> = HashSet::with_capacity(ids.len());
    for id in ids {
        match named.get(*id).and_then(|at| why(&reader, at).map(|w| (at, w))) {
            Some((at, why)) => {
                if seen.insert(*id) {
                    passed.push(Passed { id: *id, name: name_of(doc, at, *id), why });
                }
            }
            None => free.push(*id),
        }
    }
    Ok((free, passed))
}

/// The first of the shapes `ids` that is in a group holding `LockGroup`: a group made of members of such a group would take them out of it.
/// → its words, for a refusal; `None` when none is.
pub(crate) fn grouping_refusal(doc: &Document, page: u32, ids: &[u32]) -> Result<Option<Problem>, Problem> {
    let (_, passed) = split_members(doc, page, ids)?;
    Ok((!passed.is_empty()).then(|| refusal(&passed, "grouped")))
}

/// The shapes `ids` split by the groups they are in: those in a group that holds `LockGroup`, at any depth above them, are passed over (a
/// locked group gives up no member), the others are free. A shape's own `LockGroup` keeps its members, not its place.
pub(crate) fn split_members(doc: &Document, page: u32, ids: &[u32]) -> Result<(Vec<u32>, Vec<Passed>), Problem> {
    split_by(doc, page, ids, |reader, at| locked_group_above(doc, reader, at).map(|group| Why::InGroup { group }))
}

// ---- size ---------------------------------------------------------------------------------------------------------------------------

/// The words for one shape a size lock left nothing to change (the one axis asked for is locked).
pub(crate) fn kept_refusal(doc: &Document, at: &ShapeRef, id: u32, locks: SizeLocks) -> Problem {
    refusal(&[Passed { id, name: name_of(doc, at, id), why: Why::Own(locks.named()) }], "sized")
}

// ---- line ends ----------------------------------------------------------------------------------------------------------------------
/// Refuses a move of the end `begin` (else the end point) of the line `id` that its locks bar: `LockBegin` or `LockEnd` on that end,
/// and `LockWidth` on a line, which keeps its length and its direction, so neither end moves (the project rule). → the refusal, in words; `None`
/// when the end is free. Glue that moves an end is no move of the person's and reads no lock here.
pub(crate) fn end_refusal(doc: &Document, page: u32, id: u32, begin: bool) -> Result<Option<Problem>, Problem> {
    let at = super::require_shape(doc, page, id)?;
    let sheet = SheetRef::Shape(at.clone());
    let reader = Reader::new(doc);
    if !reader.is_one_d(&sheet) {
        return Ok(None);
    }
    let (lock, which) = if begin { (Lock::Begin, "begin") } else { (Lock::End, "end") };
    let name = name_of(doc, &at, id);
    if is_on(&reader, &sheet, lock) {
        return Ok(Some(Problem::failed(format!(
            // i18n: which = begin | end
            "{name} is locked against {why} ({cell}), so its {which} point was left where it is; a lock is cleared in the Protection dialog or the ShapeSheet",
            why = lock.against(),
            cell = lock.cell()
        ))));
    }
    if is_on(&reader, &sheet, Lock::Width) {
        return Ok(Some(Problem::failed(format!(
            // i18n: which = begin | end
            "{name} is a line locked against changes to its length and direction (LockWidth), so its {which} point was left where it is; a lock is cleared in the Protection dialog or the ShapeSheet"
        ))));
    }
    Ok(None)
}

/// Whether the drawing's Protect Document has its Shapes box on: its settings' `ProtectShapes` holds 1 (or `true`) (a shape's `LockSelect` counts only
/// then). A drawing that holds no such setting has it off.
pub fn protects_shapes(doc: &Document) -> bool {
    settings::box_is_on(doc, PROTECT_SHAPES)
}

/// The shapes of a page that cannot be selected for their `LockSelect`: every shape, at any depth, whose `LockSelect` is on, while
/// the drawing's Protect Document protects shapes ([`protects_shapes`]); none otherwise, and nothing is walked. What a click, a rubber band, Select All and `select.*` pass over.
pub fn unselectable(doc: &Document, page: u32) -> Result<HashSet<u32>, Problem> {
    if !protects_shapes(doc) {
        return Ok(HashSet::new());
    }
    let every = scan::scan_every(doc, page)?;
    let reader = Reader::new(doc);
    Ok(every.into_iter().filter(|(_, at)| is_on(&reader, &SheetRef::Shape(at.clone()), Lock::Select)).map(|(id, _)| id).collect())
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/protect/tests.rs"]
mod tests;
