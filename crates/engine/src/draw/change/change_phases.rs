//! The phases of a Change Shape edit: the shapes named on the page, the shapes changed, and what reads the cells worked out again.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, SectionKey, ShapeRef, SheetRef};

use super::{
    Changed, Done, Ids, MAX_NEW_MEMBERS, NewMaster, Old, Replacement, Skipped, Verdict, as_list_item, at_masters_size, bring, change_graphic,
    classify, drop_instance, gather, give_new_ids, lay_out_lists, master_facts, members_below, merged_shape, new_id, number_of, old_places, recentre,
    repair_glue, words, write_data, written,
};
use crate::draw::conn_points::numbers::close_own;
use crate::draw::conn_refs::ScanWork;
use crate::draw::data_graphic::{
    self,
    host::{locked, redrawn},
};
use crate::draw::local::{below, charge_all, localise_geometry};
use crate::draw::names::{instance_name, of_master};
use crate::draw::scan::Named;
use crate::draw::shapes::instance_links::leave_to_the_next_master;
use crate::draw::{Problem, Reader, layers, shape_mut, shapeops};
use crate::solutions::process::simulation::follow;
use crate::stencil::Way;
use crate::stencil::hooks::forget_unless_event;

/// What the changed shapes are still to do after the loop that changes them.
pub(super) enum Started {
    Finished(Box<Changed>),
    Running(Box<Run>),
}

/// A change that has changed shapes and still has to work out what reads them.
pub(super) struct Run {
    report: Changed,
    done: Vec<Done>,
    before: Document,
    lock_data: bool,
    master_has_text: bool,
    /// The highest `ID` the session has given on the page.
    above: u32,
}

/// The state of the loop that changes each shape named.
struct Changing<'a, 'r> {
    doc: &'a mut Document,
    page: u32,
    to: &'a Replacement<'r>,
    above: u32,
    give: Ids,
    way: Way,
    new: &'a NewMaster,
    report: Changed,
    done: Vec<Done>,
    made_members: usize,
    /// How many cells of masters the command may still look at.
    master_cells: u64,
}

/// Every shape named must be on the page, whatever becomes of it: found in one walk of the page, and the first one named that is missing refused.
pub(super) fn named_on_page(doc: &Document, page: u32, ids: &[u32]) -> Result<Named, Problem> {
    Named::of(doc, page, ids.iter().copied())
}

/// The shapes are changed, and take their new `ID`s, in the order `ids` names them (the order of the selection), a repeated `ID` at its first place.
pub(super) fn change_places(
    doc: &mut Document,
    page: u32,
    ids: &[u32],
    to: &Replacement<'_>,
    above: u32,
    give: Ids,
    named: &Named,
) -> Result<Started, Problem> {
    let mut places: Vec<(u32, ShapeRef)> = Vec::with_capacity(ids.len());
    for id in ids {
        places.push((*id, named.require(*id)?));
    }
    let before = doc.clone();
    // Change Shape is a person's pick of a master; a family switch of an org chart takes the drawing's own masters.
    let way = if give == Ids::New { Way::Dropped } else { Way::ByIds };
    let (mid, brought) = bring(doc, page, to, way)?;
    let new = master_facts(doc, mid)?;
    if new.replace_locked {
        return Err(Problem::failed(format!("master `{}` cannot replace shapes: its LockReplace is on", crate::text::shown(&new.name, 64))));
    }
    refuse_locked_members(doc, page, &places, &new)?;
    let mut changing = Changing {
        doc: &mut *doc,
        page,
        to,
        above,
        give,
        way,
        new: &new,
        report: Changed {
            master: mid,
            name: new.name.clone(),
            brought,
            changed: Vec::new(),
            unchanged: Vec::new(),
            skipped: Vec::new(),
            reglued: Vec::new(),
            highest_id: 0,
            renumbered: Vec::new(),
        },
        done: Vec::new(),
        made_members: 0,
        master_cells: diacraft_doc::MAX_MASTER_CELLS,
    };
    for (id, at) in places {
        change_one(&mut changing, id, &at)?;
    }
    let Changing { mut report, mut done, .. } = changing;
    if done.is_empty() {
        if report.unchanged.is_empty()
            && let Some(first) = report.skipped.first()
        {
            let more = report.skipped.len().saturating_sub(1);
            let why = &first.why;
            let words = match more {
                0 => format!(crate::said!("nothing was changed: {why}"), why = why),
                more => crate::counted!(
                    more,
                    "nothing was changed: {why} ({n} more shapes were left as they are)",
                    "nothing was changed: {why} ({n} more shapes were left as they are)",
                    why = why
                ),
            };
            return Err(Problem::failed(words));
        }
        return Ok(Started::Finished(Box::new(report)));
    }
    // The members that those of the new master took the place of are gone, and what the simulation says of them goes too.
    let gone: BTreeSet<u32> = done.iter().flat_map(|d| d.old.removed.iter().copied()).collect();
    follow::forget_shapes(doc, page, &gone)?;
    give_new_ids(doc, page, give, &mut report, &mut done)?;
    Ok(Started::Running(Box::new(Run { report, done, before, lock_data: new.locks.data, master_has_text: new.has_text, above })))
}

/// A shape whose members are made again is not one that holds a member on a locked layer, or an item of a data graphic that may not go: asked of the shapes that are
/// changed, before the first is.
fn refuse_locked_members(doc: &Document, page: u32, places: &[(u32, ShapeRef)], new: &NewMaster) -> Result<(), Problem> {
    let shows = |at: &ShapeRef| doc.shape(at).is_some_and(|shape| change_graphic::shows_items(doc, shape));
    if !layers::has_locked_layer(doc, page) && !places.iter().any(|(_, at)| shows(at)) {
        return Ok(());
    }
    let changed = places.iter().filter(|(id, at)| matches!(classify(doc, at, *id, new), Verdict::Change));
    let (hosts, others): (Vec<_>, Vec<_>) = changed.partition(|(_, at)| shows(at));
    let ids = |of: &[&(u32, ShapeRef)]| of.iter().map(|(id, _)| *id).collect::<Vec<u32>>();
    layers::refuse_locked_member(doc, page, &ids(&others), "changed")?;
    locked::refuse_changing(doc, page, &ids(&hosts))
}

/// Changes one shape named to the new master, or says why it was left.
fn change_one(changing: &mut Changing<'_, '_>, id: u32, at: &ShapeRef) -> Result<(), Problem> {
    match classify(changing.doc, at, id, changing.new) {
        Verdict::Skip(why) => changing.report.skipped.push(Skipped { id, why }),
        Verdict::Unchanged => changing.report.unchanged.push(id),
        Verdict::Change => {
            let page = changing.page;
            // What its data graphic wrote on the shape is no part of what the shape keeps: the graphic is drawn again on the changed shape.
            let bare = redrawn::without_its_cells(changing.doc, page, at)?;
            let mut old = gather(bare.as_ref().unwrap_or(&*changing.doc), at, id)?;
            // The words go along (R31 (m)), but where `ReplaceLockText` on the new master bars them, as it bars a shape's own. The Org Chart's family switch keeps the `ID`s and writes
            // the words of its own.
            let is_barred = changing.new.locks.text && changing.new.has_text;
            let said =
                (changing.give == Ids::New && !is_barred).then(|| words::of(bare.as_ref().unwrap_or(&*changing.doc), at, &old.shape)).flatten();
            leave_to_the_next_master(changing.doc, at, Arc::make_mut(&mut old.shape), &mut changing.master_cells)?;
            // A figure drawn along a line, old or new, is made anew as a drop of it is; a plain connector keeps what it has.
            let figure = old.one_d
                && (drawn_along(changing.doc, &SheetRef::Shape(at.clone()))
                    || changing.new.sheet.as_ref().is_some_and(|s| drawn_along(changing.doc, s)));
            if figure {
                make_anew(&mut old, drew_an_outline(changing.doc, at));
            } else if old.one_d {
                // A plain connector keeps the items of its data graphic, which are the only members it can hold: its frame is the same.
                old.removed.clear();
            }
            let lists = crate::draw::container::classifier_lists_of(changing.doc, page, at)?;
            if !lists.is_empty() {
                as_list_item(&mut old);
            } else if changing.give == Ids::New && !old.one_d && !old.nested {
                // A free shape that takes a new `ID` is sized by its masters and keeps its pin (R31 (c)). A list's item has its list's size rule;
                // the Org Chart family switch and a member of a group keep the frame as before.
                old.by_master = Some(at_masters_size(changing.doc, at));
            }
            let carry = if changing.new.copy.is_empty() {
                Vec::new()
            } else {
                super::change_copy::carried(bare.as_ref().unwrap_or(&*changing.doc), at, changing.new.sheet.as_ref(), &changing.new.copy)
            };
            // Each new shape takes an `ID` above the ones this change gave before it: an instance taken off the page holds none.
            let floor = if changing.give == Ids::New { changing.above.max(changing.report.highest_id) } else { changing.above };
            let made = if old.one_d && !figure { None } else { Some(drop_instance(changing.doc, page, changing.to, changing.way, floor, id)?) };
            let (dropped, numbers, highest, keeps, trial) = match made {
                Some(d) => (Some(d.shape), d.numbers, d.highest, d.keeps, Some(d.id)),
                None => (None, HashMap::new(), 0, (false, false), None),
            };
            changing.report.highest_id = changing.report.highest_id.max(highest);
            // A file holds no shapes nested deeper than a group may make them (`MAX_GROUP_DEPTH`): the new members go below the shape, which is `at.path.len()` levels down.
            if let Some(shape) = dropped.as_deref() {
                let deepest = at.path.len().saturating_sub(1).saturating_add(crate::draw::group::levels(shape));
                if deepest > crate::draw::MAX_GROUP_DEPTH {
                    changing.report.skipped.push(Skipped {
                        id,
                        why: format!(
                            "shape {id} would be nested too deeply by master `{}`: {deepest} levels, and at most {} are allowed",
                            crate::text::shown(&changing.new.name, 64),
                            crate::draw::MAX_GROUP_DEPTH
                        ),
                    });
                    return Ok(());
                }
            }
            if let Some(shape) = dropped.as_deref() {
                changing.made_members = changing.made_members.saturating_add(members_below(shape, MAX_NEW_MEMBERS));
                if changing.made_members > MAX_NEW_MEMBERS {
                    return Err(Problem::failed(format!(
                        "the new shapes would list more than {MAX_NEW_MEMBERS} members of their own, the most one change gives out: change fewer shapes at once"
                    )));
                }
            }
            let now = new_id(changing.doc, page, changing.give, id, trial, floor)?;
            changing.report.highest_id = changing.report.highest_id.max(now);
            let places = if old.one_d { Vec::new() } else { old_places(changing.doc, at) };
            // The new master's name, as the page is now: the shapes changed before hold theirs, and the shape itself does not count. The number after
            // the point is the `ID` the shape has once it is changed.
            let name = old.auto_name.then(|| {
                let stem = changing.doc.master(changing.new.id).map_or_else(|| changing.new.name.clone(), |master| of_master(master));
                instance_name(changing.doc, page, &stem, now, Some(id))
            });
            let merged = merged_shape(&old, changing.new, dropped.as_deref(), (&numbers, keeps), name)?;
            *shape_mut(changing.doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))? = merged;
            // The shape keeps its shape data, so only the new master says whether it is still an event that may have a trigger back.
            forget_unless_event(changing.doc, at, changing.new.sheet.as_ref())?;
            changing.report.changed.push(id);
            changing.report.renumbered.push((id, now));
            changing.done.push(Done { id, at: at.clone(), old, carry, places, lists, said });
        }
    }
    Ok(())
}

/// Whether the shape is a figure drawn along a line: it has members, or a thickness of its own (a route style of centre to centre, and a height).
fn drawn_along(doc: &Document, sheet: &SheetRef) -> bool {
    let reader = Reader::new(doc);
    let members = matches!(sheet, SheetRef::Shape(at) if doc.shape(at).is_some_and(|shape| change_graphic::holds_its_own(doc, shape)));
    members || ((reader.number(sheet, "ShapeRouteStyle") - 16.0).abs() < 0.5 && reader.number(sheet, "Height") > 0.0)
}

/// Whether the shape at `at` draws a closed outline that takes a fill, its own or a member's. The items of its data graphic are no part of the shape.
fn drew_an_outline(doc: &Document, at: &ShapeRef) -> bool {
    let Some(shape) = doc.shape(at) else { return false };
    let mut places = vec![at.clone()];
    for (k, member) in shape.children.iter().enumerate() {
        if let Ok(k) = u32::try_from(k)
            && !data_graphic::is_member(doc, member)
        {
            places.push(at.child(k));
            places.extend(below(doc, &at.child(k)));
        }
    }
    let shapes: Vec<(u32, ShapeRef)> = places.into_iter().filter_map(|place| doc.shape(&place).map(|s| (s.id, place.clone()))).collect();
    shapeops::draws_closed_outline(doc, &shapes)
}

/// Takes from the old shape what a figure's new instance has of its own: its height, its routing and its outline. Its ends and the formulas of its frame stay.
/// A line has no inside, so nobody chose its No Fill: where the old shape drew no closed outline (`outlined` false), its `FillPattern` 0 goes too and the figure
/// has its own fill.
fn make_anew(old: &mut Old, outlined: bool) {
    old.frozen.retain(|(name, _)| *name != "Height");
    let shape = Arc::make_mut(&mut old.shape);
    let mut sheet = shape.counted_sheet();
    for name in ["Height", "ObjType", "GlueType"] {
        sheet.remove_cell(&CellAddr::direct(name));
    }
    let no_fill = sheet.sheet.cell("FillPattern").is_some_and(|cell| !cell.owns_formula() && number_of(cell) == Some(0.0));
    if no_fill && !outlined {
        sheet.remove_cell(&CellAddr::direct("FillPattern"));
    }
    sheet.remove_sections(|section| matches!(section.name.as_str(), "Geometry" | "Connection"));
    let route = |row: &diacraft_doc::Row| row.name.as_deref() == Some("DiaCraftRoute");
    let user = SectionKey::new("User", None);
    if shape.sheet.section(&user).is_some_and(|section| section.rows.iter().any(|row| route(row)))
        && let Ok(section) = shape.counted_sheet().section_mut(&user)
    {
        section.retain_rows(|row| !route(row));
    }
}

/// What reads a cell the change wrote is worked out again, then the outline of a member is made local as a group's members have it.
pub(super) fn finish(doc: &mut Document, page: u32, run: Box<Run>) -> Result<Changed, Problem> {
    let Run { mut report, mut done, before, lock_data, master_has_text, above } = *run;
    let changed: Vec<(SheetRef, CellAddr)> = done.iter().flat_map(|d| written(&d.at, d.old.one_d)).collect();
    crate::draw::drop_scale::recalculate(doc, page, changed)?;
    let mut moved: Vec<(SheetRef, CellAddr)> = Vec::new();
    for d in &done {
        if recentre(doc, d)? {
            moved.extend(["PinX", "PinY"].iter().map(|n| (SheetRef::Shape(d.at.clone()), CellAddr::direct(n))));
        }
    }
    crate::draw::drop_scale::recalculate(doc, page, moved)?;
    for d in &done {
        write_data(doc, page, &d.at, &d.old.data, lock_data)?;
        // The cells the new master lists have the last word: they beat the locks and the shape data above.
        super::change_copy::put(doc, page, &d.at, &d.carry)?;
    }
    for d in &mut done {
        // After the shape data of every shape of the change, which a field of the words may name.
        if let Some(said) = d.said.take() {
            said.put(doc, page, &d.at, master_has_text)?;
        }
        if d.old.nested && !d.old.one_d {
            let mut listed = vec![d.at.clone()];
            listed.extend(below(doc, &d.at));
            charge_all(doc, &listed)?;
            localise_geometry(doc, page, &listed)?;
        }
    }
    report.highest_id = report.highest_id.max(change_graphic::drawn_again(doc, page, &done, above.max(report.highest_id))?);
    report.reglued = repair_glue(doc, page, &done)?;
    // A line keeps the points it holds itself, over another master's.
    close_own(doc, page, done.iter().map(|d| &d.at), &mut ScanWork::new())?;
    lay_out_lists(doc, page, &done)?;
    let touched: Vec<u32> = done.iter().map(|d| d.id).collect();
    let moved_ends: Vec<u32> = report.reglued.iter().map(|r| r.connector).collect();
    crate::draw::settle::settle(doc, &before, page, &touched, &moved_ends)?;
    // The values that moved to a new number stay only where the new shape takes them.
    crate::solutions::process::simulation::follow::drop_untaken(doc, &before, page, &report.renumbered)?;
    crate::draw::rename::follow_changed(doc, &before, page, &report.renumbered)?;
    Ok(report)
}
