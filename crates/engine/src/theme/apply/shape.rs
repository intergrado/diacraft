//! The phases in which one shape's edits for a theme are planned.

use diacraft_doc::{FormulaSlot, Links, Owner, Resolver, Shape, ShapeRef, ShapeType, SheetRef};

use super::super::figure_groups::{Reached, families_reached};
use super::super::masters::{MasterShape, family, from_odg};
use super::{COLOUR_SCHEME, CUSTOM_SCHEME, FOLLOW_PAGE, Follow, LOCKS, MAX_THEMED_SHAPES, Planner, SELECTORS, ShapeEdit, locked, whole};
use crate::draw::Problem;
use crate::formatting::draws_own_figure;

/// What a shape starts with: the cells Remove Theme left, its own links and the shape of a master it stands for.
pub(super) struct ShapeStart {
    taken: Option<&'static [&'static str]>,
    own: Links,
    stood: Option<(MasterShape, Links)>,
}

/// A deleted-member marker is no shape, and nothing is written into it.
pub(super) fn deleted_member(shape: &Shape) -> bool {
    shape.del
}

/// A shape draws: not a group (its members do, but for one with a figure of its own, `figure_groups.rs`), a guide or a picture. A shape with no `Type` is read as a shape
/// (the missing type is seen with `Del`, and a hand-written part may leave it out).
pub(super) fn draws(shape: &Shape) -> bool {
    matches!(shape.kind, ShapeType::Shape | ShapeType::Unspecified)
}

/// The families for which the shape at `path` follows the style: all three for a shape that draws and for what the command asks for (`groups_draw`, `pictures_draw`), and for a group those that a theme
/// reaches it for. `master` is the master of the nearest group round it that has one.
pub(super) fn families_that_follow(planner: &mut Planner<'_>, path: &[u32], shape: &Shape, master: Option<u32>) -> Reached {
    // A table of an `.odg` keeps the fills and lines its file says: a theme passes it and its cells by, as it passes pictures.
    if crate::draw::tables::of_a_table(shape) {
        return Reached::default();
    }
    match shape.kind {
        ShapeType::Group if !planner.groups_draw => {
            let stands = planner.masters.stands_for(planner.doc, shape, master).map(|(at, _)| at);
            let at = ShapeRef { owner: Owner::Page(planner.page), path: path.to_vec() };
            let reached = families_reached(&planner.worked, &mut planner.reads, &at, shape, stands.as_ref());
            // The members of a locked group keep their look with it (`keeps_with_its_group`), so one that draws nothing itself is passed over too: a sign.
            let passed = reached.contains(&true) && is_theme_locked(planner, &at) && !draws_own_figure(&planner.worked, &at);
            match reached.contains(&true) {
                true if passed => Reached::default(),
                // An `.odg` says one parent for the whole look of a group, and nothing shows of the families that nobody reads.
                true if from_odg(shape) => [true; 3],
                _ => reached,
            }
        }
        ShapeType::Group => [true; 3],
        ShapeType::Foreign => [planner.pictures_draw; 3],
        _ => [draws(shape); 3],
    }
}

/// Notes a structure that an earlier version drew, which takes the calls of a theme that is chosen for the page. One on a locked layer is passed over; a shape that draws is counted where
/// its links are planned.
pub(super) fn note_structure(planner: &mut Planner<'_>, path: &[u32], shape: &Shape, draws: bool) -> Result<(), Problem> {
    if planner.takes.is_none() || planner.style.is_none() {
        return Ok(());
    }
    let passed = planner.asked.note(planner.doc, planner.page, (path, shape), &mut planner.locks, &planner.worked)?;
    if passed && !draws {
        planner.locked = planner.locked.saturating_add(1);
    }
    Ok(())
}

/// A group that waits for the theme with a colour scheme of its own is given the page's again, and nothing else: it follows no style.
pub(super) fn waits_for_theme(planner: &mut Planner<'_>, shape: &Shape, master: Option<u32>, draws: bool) -> bool {
    !draws && planner.is_waiting_group(shape, master)
}

/// A shape Remove Theme took the theme off, a group among them, loses cells to a theme command of its page, and no number of it is rewritten.
pub(super) fn shape_start(planner: &mut Planner<'_>, shape: &Shape, master: Option<u32>, draws: bool, waits: bool) -> Option<ShapeStart> {
    let taken = planner.cells_taken(shape);
    let removed = taken.is_some();
    if !draws && !waits && !removed {
        return None;
    }
    let own = shape.sheet.links;
    let stood = planner.masters.stands_for(planner.doc, shape, master);
    Some(ShapeStart { taken, own, stood })
}

/// A shape read from an `.odg` follows the theme by links of its own (`masters::from_odg`): its file says the style it follows as its automatic style's parent. For a family that the shape of its master
/// follows it for, it has none: it follows it through that.
pub(super) fn follow_theme(
    planner: &mut Planner<'_>,
    path: &[u32],
    shape: &Shape,
    follows: Reached,
    waits: bool,
    start: &ShapeStart,
) -> (ShapeEdit, bool) {
    let draws = follows.contains(&true);
    let own = start.own;
    let stood = start.stood.as_ref();
    // (One that a command has just made again in the place of such a shape is written as a new element, which names the style that the master's shape follows.)
    let through = stood.is_some() && (!from_odg(shape) || planner.pictures_draw);
    let passed = draws && keeps_with_its_group(planner, path, shape);
    if passed {
        hold(planner, start, [true; 3]);
    } else if draws && planner.style.is_some() {
        // A family that no member reads is the group's own still, and another instance of its master may draw a figure (`hold_for_a_group`).
        hold(planner, start, follows.map(|reached| !reached));
    }
    let families = match planner.style {
        Some(theme) if theme != 0 && draws && !passed => {
            planner.standing.note(path, shape, stood, theme);
            let theirs = stood.filter(|_| through).map(|(_, links)| *links);
            // (One read from an `.odg` has no link where its master's shape has the style.)
            let by_the_master = |f: usize| !through && family(own, f).is_none() && stood.is_some_and(|(_, links)| family(*links, f) == Some(theme));
            let of = |f: usize| if by_the_master(f) { Follow::Nothing } else { decide(family(own, f), theirs.map(|links| family(links, f)), theme) };
            only([0, 1, 2].map(of), follows)
        }
        _ => [Follow::Nothing; 3],
    };
    let families = if planner.groups_draw { families.map(by_a_link_of_its_own) } else { families };
    let stands = stood.map(|(at, _)| at.clone());
    let theirs = stood.filter(|_| through).map(|(_, links)| *links).unwrap_or_default();
    let mut edit = ShapeEdit { path: path.to_vec(), families, stands, through, theirs, ..ShapeEdit::default() };
    let removed = start.taken.is_some();
    for (i, name) in SELECTORS.iter().enumerate() {
        if removed || planner.rewrite.get(i) != Some(&true) {
            continue;
        }
        let Some(cell) = shape.sheet.cell(name) else { continue };
        let Some(now) = cell.value.as_ref().and_then(whole) else { continue };
        // A number of its own: not the page's (65534), not a custom scheme (65535), not a formula's, and not what the page selects already.
        if now == 65_534 || now == 65_535 || cell.formula != FormulaSlot::Absent {
            continue;
        }
        if let Some(&number) = planner.target.get(i) {
            // A custom set's number says that the cell's formula names a master: a shape that is to take it follows the page.
            let number = if (i == 1 && number == CUSTOM_SCHEME) || (waits && number != 0) { FOLLOW_PAGE } else { number };
            if now != number {
                edit.selectors.push((i, number));
            }
        }
    }
    let taken = start.taken.unwrap_or_default();
    let mut kept_by_theme_lock = false;
    if !taken.is_empty() || !edit.selectors.is_empty() {
        // Locks are looked up only for a shape that has a number of its own to change: most have none.
        let doc = planner.doc;
        let resolver = planner.resolver.get_or_insert_with(|| {
            super::note_resolver();
            Resolver::new(doc)
        });
        let at = ShapeRef { owner: Owner::Page(planner.page), path: path.to_vec() };
        let worked = &planner.worked;
        if removed {
            // Any of the theme locks keeps the shape as Remove Theme left it.
            kept_by_theme_lock = LOCKS.iter().flat_map(|locks| locks.iter()).any(|lock| locked(resolver, worked, &at, lock));
            edit.takes = if kept_by_theme_lock { &[] } else { taken };
        } else {
            let asked = edit.selectors.len();
            edit.selectors.retain(|(i, _)| LOCKS.get(*i).is_none_or(|locks| !locks.iter().any(|lock| locked(resolver, worked, &at, lock))));
            kept_by_theme_lock = edit.selectors.len() < asked;
        }
    }
    (edit, kept_by_theme_lock)
}

/// What a family of a shape does, from its own link and, for a shape that stands for a shape of a master, that shape's link (`theirs`); `theme` is the `Theme` style. A family with
/// no style or the root, of its own and from the master's shape, follows the style (a master that links a style of its own, or the style already, gives the shape that style: the
/// shape's own link would outrank the master's); a shape that links the style itself over a master's shape that does not, or does, gives the master the link.
fn decide(own: Option<u32>, theirs: Option<Option<u32>>, theme: u32) -> Follow {
    let root = |link: Option<u32>| matches!(link, None | Some(0));
    match theirs {
        None if root(own) => Follow::Own,
        None => Follow::Nothing,
        Some(theirs) if root(own) && root(theirs) => Follow::Master { starts: true },
        Some(theirs) if own == Some(theme) && (root(theirs) || theirs == Some(theme)) => Follow::Master { starts: false },
        Some(_) => Follow::Nothing,
    }
}

/// What the `families` do of a shape that follows the style for those of `follows` alone.
fn only(mut families: [Follow; 3], follows: Reached) -> [Follow; 3] {
    for (family, _) in families.iter_mut().zip(follows).filter(|(_, follows)| !follows) {
        *family = Follow::Nothing;
    }
    families
}

/// What a group's own figure does under a Quick Style where a shape would follow the style through its master's shape: it links the style itself. A theme leaves some groups alone,
/// and a link of the master would give each instance of one dropped later a figure that follows the theme.
fn by_a_link_of_its_own(follow: Follow) -> Follow {
    match follow {
        Follow::Own | Follow::Master { starts: true } => Follow::Own,
        Follow::Nothing | Follow::Master { starts: false } => Follow::Nothing,
    }
}

/// Whether the shape is a member of a group that keeps its look: it holds none of the five scheme cells, so it reads the group's, and
/// a group above it has one of the theme locks on. A theme passes over it, whatever numbers the group holds.
fn keeps_with_its_group(planner: &mut Planner<'_>, path: &[u32], shape: &Shape) -> bool {
    if path.len() < 2 || SELECTORS.iter().take(5).any(|name| shape.sheet.cell(name).is_some()) {
        return false;
    }
    (1..path.len()).any(|depth| {
        let group = ShapeRef { owner: Owner::Page(planner.page), path: path.get(..depth).unwrap_or_default().to_vec() };
        is_theme_locked(planner, &group)
    })
}

/// Whether the shape at `at` has one of the theme locks on, its own or its master's.
fn is_theme_locked(planner: &mut Planner<'_>, at: &ShapeRef) -> bool {
    let doc = planner.doc;
    let resolver = planner.resolver.get_or_insert_with(|| {
        super::note_resolver();
        Resolver::new(doc)
    });
    LOCKS.iter().flat_map(|locks| locks.iter()).any(|lock| locked(resolver, &planner.worked, at, lock))
}

/// [`hold`] for a group that the theme leaves alone: another instance of its master may draw a figure that the theme reaches, and is then linked itself.
pub(super) fn hold_for_a_group(planner: &mut Planner<'_>, shape: &Shape, master: Option<u32>) {
    if planner.style.is_none() || shape.kind != ShapeType::Group {
        return;
    }
    let stood = planner.masters.stands_for(planner.doc, shape, master);
    hold(planner, &ShapeStart { taken: None, own: shape.sheet.links, stood }, [true; 3]);
}

/// Holds the master's shape a shape the theme passes over for `families` reads them through, for those it has no link of its own for: linked, the master's
/// shape would change its look.
fn hold(planner: &mut Planner<'_>, start: &ShapeStart, families: Reached) {
    let Some((at, _)) = start.stood.as_ref().filter(|_| families.contains(&true)) else { return };
    let held = planner.held.entry(at.clone()).or_default();
    for ((f, h), passed) in held.iter_mut().enumerate().zip(families) {
        *h |= passed && family(start.own, f).is_none();
    }
}

/// A shape made while Apply Theme to New Shapes was off waits with its own `ColorSchemeIndex` 0 over a shape of a master. A command that gives it a colour scheme
/// again has it follow the style too, though it has no other shape begin to.
pub(super) fn wake_waiting_shape(planner: &Planner<'_>, shape: &Shape, follows: Reached, start: &ShapeStart, edit: &mut ShapeEdit) {
    if let Some(theme) = planner.wake
        && follows.contains(&true)
        && edit.through
        && edit.selectors.iter().any(|(i, _)| SELECTORS.get(*i) == Some(&COLOUR_SCHEME))
        && shape.sheet.cell(COLOUR_SCHEME).and_then(|c| c.value.as_ref()).and_then(whole) == Some(0)
    {
        edit.families = only([0, 1, 2].map(|f| decide(family(start.own, f), Some(family(edit.theirs, f)), theme)), follows);
    }
}

/// A shape a theme lock kept may have nothing left to write, but its layer is still read, so that it counts in `locked` alone on a locked layer.
pub(super) fn plan_shape(
    planner: &mut Planner<'_>,
    path: &[u32],
    shape: &Shape,
    draws: bool,
    start: &ShapeStart,
    edit: ShapeEdit,
    kept_by_theme_lock: bool,
) -> Result<(), Problem> {
    let writes = !edit.takes.is_empty() || edit.families.iter().any(|f| *f != Follow::Nothing) || !edit.selectors.is_empty();
    if writes || kept_by_theme_lock {
        // A shape on a locked layer is not written into: passed over, and counted. Its list is read only when it has something to change or a theme
        // lock kept its numbers. **The master's shape it reads a family through is held as it is**: linked, it would change the look of the shape the theme passes over.
        let page = planner.page;
        let at = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.to_vec() });
        if planner.locks.of(&planner.worked, page, shape, at)?.is_some() {
            planner.locked = planner.locked.saturating_add(1);
            if draws {
                hold(planner, start, [true; 3]);
            }
            return Ok(());
        }
        if writes {
            if planner.plan.len() >= MAX_THEMED_SHAPES {
                return Err(Problem::failed(format!("a theme is applied to at most {MAX_THEMED_SHAPES} shapes of a page at a time")));
            }
            planner.plan.push(edit);
        }
    }
    if kept_by_theme_lock {
        planner.theme_locked = planner.theme_locked.saturating_add(1);
    }
    Ok(())
}
