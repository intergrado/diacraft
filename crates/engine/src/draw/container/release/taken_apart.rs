//! What a container is to an Ungroup (`docs/commands/shapes.md`): which holders are more than a group and stay whole, what a container that is taken apart lets go of, and what says of
//! a shape that it is a container. Disband Container ([`super::super::disband`]) refuses the same containers, and hands what they hold on in the same way.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{Document, FormulaSlot, SectionKey, Shape, ShapeRef};
use diacraft_formula::{CellRef, Qualifier};
use diacraft_sort::SharedSort as _;

use super::{Hit, write_back};
use crate::draw::arrange::siblings;
use crate::draw::container::held_by_lock::{is_flowchart_frame, is_pool_frame, locked_words};
use crate::draw::container::lists::{self, Role};
use crate::draw::container::locked_holder;
use crate::draw::container::membership::{Graph, lane_ties};
use crate::draw::container::page::Page;
use crate::draw::container::regroup;
use crate::draw::container::settings::Settings;
use crate::draw::remap::{cells, frozen, with_cells};
use crate::draw::scan::Named;
use crate::draw::ties::{LIST_MEMBERS, MEMBERS, Ties};
use crate::draw::{Problem, shape_mut};
use crate::stencil::container::designs::PART_ROW;

/// The `User` row that says that a shape is a container.
const TYPE_ROW: &str = "msvStructureType";

/// How the names of the rows of its settings begin: those of the reference application and DiaCraft's own.
const SETTINGS: [&str; 2] = ["msvSDContainer", "DiaCraftContainer"];

/// The containers of one list that an Ungroup takes apart, each after the ones that hold it.
struct Apart<'a> {
    page: Page<'a>,
    parent: Vec<u32>,
    ids: Vec<u32>,
}

impl<'a> Apart<'a> {
    /// The containers among the groups `groups` of `page`, by the list they are in. A list is none, and neither is a shape that holds a shape on its edge and is typed nothing.
    fn among(doc: &'a Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<Vec<Apart<'a>>, Problem> {
        let mut by_list: BTreeMap<Vec<u32>, Vec<u32>> = BTreeMap::new();
        for (id, at) in groups {
            by_list.entry(regroup::list_of(at)).or_default().push(*id);
        }
        let mut found = Vec::new();
        for (parent, ids) in by_list {
            let Some(page) = regroup::read(doc, page, &parent)? else { continue };
            let mut deep: Vec<(usize, u32)> = Vec::new();
            for id in ids.into_iter().filter(|id| page.typed(*id) == Some("Container")) {
                deep.push((regroup::above(&page, id)?.len(), id));
            }
            if !deep.is_empty() {
                deep.shared_sort_by(|a, b| a.0.cmp(&b.0));
                found.push(Apart { page, parent, ids: deep.into_iter().map(|(_, id)| id).collect() });
            }
        }
        Ok(found)
    }

    /// The ties of the list once the containers hold nothing.
    fn emptied(&self) -> Result<Graph, Problem> {
        let p = &self.page;
        let going: HashSet<u32> = self.ids.iter().copied().collect();
        let mut graph = Graph::new();
        let mut held: HashMap<u32, HashSet<u32>> = HashMap::with_capacity(self.ids.len());
        for id in &self.ids {
            held.insert(*id, p.members_of(*id)?.into_iter().collect());
        }
        // A file may hold a tie on the side of the shape alone: the container does not name what names it.
        let named = siblings(p.doc, p.id, &self.parent).unwrap_or_default();
        for shape in named.iter().filter(|shape| shape.sheet.cell("Relationships").is_some()) {
            for holder in p.containers_of(shape.id)? {
                if !going.contains(&shape.id) && held.get(&holder).is_some_and(|held| !held.contains(&shape.id)) {
                    graph.leave(p, holder, shape.id)?;
                }
            }
        }
        for id in &self.ids {
            hand_on(p, &mut graph, *id, &going)?;
        }
        Ok(graph)
    }
}

/// Whether the shape `id` is a list, or a frame, a list, a lane or a phase of a cross-functional flowchart or a pool: what it holds has an order that it gives.
fn holds_an_order(page: &Page<'_>, id: u32) -> Result<bool, Problem> {
    Ok(match page.typed(id) {
        Some("List") => true,
        Some(_) => lists::role(page, id)? != Role::Other || is_pool_frame(page, id)?,
        None => false,
    })
}

/// The groups among the shapes `ids` of `page` that Ungroup leaves whole ([`holds_an_order`]). An `ID` that is not on the page is passed by.
pub(crate) fn more_than_a_group(doc: &Document, page: u32, ids: &[u32]) -> Result<HashSet<u32>, Problem> {
    let named = Named::of(doc, page, ids.iter().copied())?;
    let mut by_list: BTreeMap<Vec<u32>, Vec<u32>> = BTreeMap::new();
    for id in ids {
        if let Some(at) = named.get(*id).filter(|at| doc.shape(at).is_some_and(|shape| !shape.children.is_empty())) {
            by_list.entry(regroup::list_of(at)).or_default().push(*id);
        }
    }
    let mut kept = HashSet::new();
    for (parent, ids) in by_list {
        let Some(p) = regroup::read(doc, page, &parent)? else { continue };
        for id in ids {
            if holds_an_order(&p, id)? {
                kept.insert(id);
            }
        }
    }
    Ok(kept)
}

/// Refuses in words the container `id`, which is to be `what` (disbanded, ungrouped) with the containers `going`, when a lock keeps what it holds in it: Lock Container of its own or of one that it is
/// in, and a locked layer that a member is on. `act` names the command (a disband, an ungroup).
pub(in crate::draw::container) fn refuse_kept(p: &Page<'_>, id: u32, going: &HashSet<u32>, (what, act): (&str, &str)) -> Result<(), Problem> {
    // A container that a locked container holds is one of its members, and it loses none.
    if let Some(outer) = locked_holder(p, id, going)? {
        return Err(locked_words(id, outer, what));
    }
    // A flowchart's frame holds the lock on, and it is inert for the lists a Disband releases.
    if Settings::read(p, id)?.locked && !is_flowchart_frame(p, id)? {
        // i18n: what = disbanded | ungrouped
        return Err(Problem::failed(format!("container {id} is locked, so it cannot be {what}: unlock it first")));
    }
    // A member on a locked layer would have its ties to the container rewritten.
    for m in p.members_of(id)? {
        if let Some(layer) = p.locked_layer(m)? {
            return Err(Problem::bad(format!(
                // i18n: act = a disband | an ungroup
                "shape {m} is on layer {ix} (\"{name}\"), which is locked, and it is a member of container {id}: {act} would rewrite its ties to the container, and a \
                 shape on a locked layer is not edited; unlock the layer first",
                ix = layer.ix,
                name = crate::text::shown(&layer.name, 64)
            )));
        }
    }
    Ok(())
}

/// Takes what the container `id` holds out of it, on both sides, and gives it to the containers that hold `id` themselves, but not to one of `going`.
pub(in crate::draw::container) fn hand_on(p: &Page<'_>, graph: &mut Graph, id: u32, going: &HashSet<u32>) -> Result<(), Problem> {
    let above: Vec<u32> = graph.containers_of(p, id)?.into_iter().filter(|c| !going.contains(c)).collect();
    let members = p.members_of(id)?;
    graph.leave_many(p, id, &members)?;
    lane_ties::leave_with_lane(p, graph, id, &members)?;
    for m in &members {
        for a in lane_ties::heirs(p, graph, &above, *m)? {
            // A container on a locked layer takes no member: the shapes are left in none.
            if p.on_locked_layer(a)? {
                p.pass_over(a);
            } else {
                graph.join(p, a, *m, None)?;
            }
        }
    }
    Ok(())
}

/// Refuses in words a container among the groups `groups` of `page` that a lock keeps from being taken apart, as Disband Container refuses it.
pub(crate) fn refuse_kept_among(doc: &Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<(), Problem> {
    for Apart { page, ids, .. } in Apart::among(doc, page, groups)? {
        let going: HashSet<u32> = ids.iter().copied().collect();
        for id in ids {
            refuse_kept(&page, id, &going, ("ungrouped", "an ungroup"))?;
        }
    }
    Ok(())
}

/// Has the containers among the groups `groups` of `page`, which are about to be taken apart, let go of what they hold. They stay in the containers they are in themselves, whose members the shapes that
/// drew them become ([`regroup::Regroup::left`]); these shapes are parts of a design no more. → the containers.
pub(crate) fn let_go(doc: &mut Document, page: u32, groups: &[(u32, ShapeRef)]) -> Result<HashSet<u32>, Problem> {
    let (mut graphs, mut found) = (Vec::new(), HashSet::new());
    for apart in Apart::among(doc, page, groups)? {
        graphs.push(apart.emptied()?);
        found.extend(apart.ids);
    }
    for graph in graphs {
        graph.write(doc, page)?;
    }
    for (_, at) in groups.iter().filter(|(id, _)| found.contains(id)) {
        let parts = doc.shape(at).map_or(0, |group| group.children.len());
        for part in (0..parts).filter_map(|place| u32::try_from(place).ok()).map(|place| at.child(place)) {
            drop_rows(shape_mut(doc, page, &part.path).ok_or_else(went_away)?, |name| name == PART_ROW);
        }
    }
    Ok(found)
}

/// Makes the shape at `at`, a container that was taken apart and stays as a plain shape, no container: its ties to members go, and the `User` rows of its role and its settings. A cell of its own that
/// reads one of these rows keeps the value it had.
pub(crate) fn unmark(doc: &mut Document, page: u32, at: &ShapeRef) -> Result<(), Problem> {
    let shape = doc.shape(at).ok_or_else(went_away)?;
    let read = cells(&shape.sheet).into_iter().filter_map(|(addr, cell)| match &cell.formula {
        FormulaSlot::Local(formula) if reads_a_mark(&formula.source, shape.id) => Some((addr, frozen(cell)?)),
        _ => None,
    });
    let sheet = with_cells(&shape.sheet, read.collect());
    let mut ties = Ties::of_cell(shape.sheet.cell("Relationships"));
    ties.drop_codes(&[MEMBERS, LIST_MEMBERS]);
    let hit = Hit::new(doc, page, &at.path, shape, ties, false);
    let shape = shape_mut(doc, page, &at.path).ok_or_else(went_away)?;
    shape.sheet = sheet;
    drop_rows(shape, is_mark);
    write_back(doc, page, vec![hit])
}

fn went_away() -> Problem {
    Problem::failed("a shape went away")
}

/// Whether the `User` row of this name says that its shape is a container, or how it is one.
fn is_mark(name: &str) -> bool {
    let begins = |start: &&str| name.get(..start.len()).is_some_and(|head| head.eq_ignore_ascii_case(start));
    name.eq_ignore_ascii_case(TYPE_ROW) || SETTINGS.iter().any(begins)
}

/// Whether the formula `source` of the shape `id` reads a row of its own that [`is_mark`] tells.
fn reads_a_mark(source: &str, id: u32) -> bool {
    let own = |cell: &CellRef| match cell.qualifiers.as_slice() {
        [] => true,
        [Qualifier::Path(path)] => match path.as_slice() {
            [word, number] => word.name.eq_ignore_ascii_case("sheet") && number.name.parse() == Ok(id),
            _ => false,
        },
        _ => false,
    };
    let marked =
        |cell: &CellRef| matches!(cell.path.as_slice(), [section, row, ..] if section.name.eq_ignore_ascii_case("User") && is_mark(&row.name));
    diacraft_formula::reference_spans(source).is_ok_and(|spans| spans.iter().any(|span| own(&span.reference) && marked(&span.reference)))
}

/// Whether the shape holds a `User` row whose name `which` says.
fn holds_row(shape: &Shape, which: impl Fn(&str) -> bool) -> bool {
    let user = shape.sheet.sections.iter().filter(|section| section.name.as_str() == "User");
    user.flat_map(|section| section.rows.iter()).any(|row| row.name.as_deref().is_some_and(&which))
}

/// Takes the `User` rows whose names `which` says from the shape, and the section with them when it is left with nothing.
fn drop_rows(shape: &mut Shape, which: impl Fn(&str) -> bool) {
    if !holds_row(shape, &which) {
        return;
    }
    let mut counted = shape.counted_sheet();
    if let Ok(user) = counted.section_mut(&SectionKey::new("User", None)) {
        user.retain_rows(|row| !row.name.as_deref().is_some_and(&which));
    }
    counted.remove_sections(|section| {
        section.name.as_str() == "User" && section.rows.is_empty() && section.cells.is_empty() && section.passthrough.is_empty()
    });
}
