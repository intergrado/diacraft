//! Rotate Lane Label (`swimlane.rotate_label`): the words of a lane's title turn a quarter and back, and the title keeps its place and its depth.

use std::collections::HashMap;

use diacraft_doc::Document;

use super::super::lists::{Anchor, MAX_LIST_MEMBERS, Role, Structure, Trigger, direction, relayout, right_to_left, role, start_side, structure_of};
use super::super::outline::{words_are_turned, write_words};
use super::super::page::{Page, Unique};
use super::not_part;
use crate::draw::{Problem, layers};
use crate::stencil::container::{Side, find_style};

/// The lanes named, and each list of lanes once, so that the side at the start of its lanes is read once.
struct Named {
    lanes: Vec<u32>,
    starts: HashMap<u32, Side>,
}

/// Turns the words of the title of each lane named (a frame or a list names all its lanes), a quarter on and back: the title stays where it is, as deep as it is. A lane whose title an older
/// version put somewhere else than at the start of the lane is given it back there, with the words along it, and its structure is laid out again. → the lanes named.
pub fn rotate_label(doc: &mut Document, page: u32, ids: &[u32]) -> Result<Vec<u32>, Problem> {
    let Named { lanes, starts } = named_lanes(&Page::read(doc, page)?, page, ids)?;
    let lanes = layers::unlocked(doc, page, lanes)?;
    // The settings of each lane are read before any is written: a lane written changes none of another's.
    let plan = super::super::restyling(doc, page, &lanes, true)?;
    let before = doc.clone();
    let mut moved: Vec<Structure> = Vec::new();
    let mut titles = Vec::with_capacity(plan.len());
    {
        let p = Page::read(doc, page)?;
        for r in &plan {
            let style = r.settings.style.as_deref().and_then(find_style).ok_or_else(|| Problem::failed("a lane's style went away"))?;
            let start = p.list_of(r.id)?.and_then(|list| starts.get(&list).copied()).unwrap_or(Side::Left);
            let at_start = r.settings.heading == start;
            let turned = at_start && !p.shape_ref(r.id).and_then(|at| p.doc.shape(&at)).is_some_and(|shape| words_are_turned(&shape.sheet));
            if !at_start
                && let Some(s) = structure_of(&p, r.id)?
                && !moved.contains(&s)
            {
                moved.push(s);
            }
            titles.push((r, style, (start, turned)));
        }
    }
    for (r, style, heading) in titles {
        write_words(doc, page, r.at, style, heading, r.size, r.band)?;
    }
    for s in moved {
        relayout(doc, page, &s, Trigger::Lanes, Anchor::List)?;
    }
    crate::draw::settle(doc, &before, page, &lanes, &[])?;
    Ok(lanes)
}

/// The lanes `ids` name, a frame or a list of lanes standing for all of its lanes, and the side at the start of the lanes of each list.
fn named_lanes(p: &Page<'_>, page: u32, ids: &[u32]) -> Result<Named, Problem> {
    let mut lanes = Unique::new();
    for id in ids {
        if !p.has(*id) {
            return Err(Problem::bad(format!("page {page} has no shape {id}")));
        }
        match role(p, *id)? {
            Role::Lane => {
                lanes.push(*id);
            }
            Role::Frame | Role::Lanes => {
                let s = structure_of(p, *id)?.ok_or_else(|| not_part(*id))?;
                let held = p.list_members_of(s.lanes)?;
                // Each lane's title is written: a list of more lanes than a list is laid out with is not turned at once.
                if held.len() > MAX_LIST_MEMBERS {
                    return Err(Problem::failed(format!(
                        "the list {} holds {} lanes, more than the {MAX_LIST_MEMBERS} whose labels are turned at once: name fewer lanes",
                        s.lanes,
                        held.len()
                    )));
                }
                for lane in held {
                    lanes.push(lane);
                }
            }
            _ => return Err(Problem::bad(format!("shape {id} is not a lane, and has no lane label to rotate"))),
        }
    }
    let lanes = lanes.into_vec();
    let mut starts = HashMap::new();
    for lane in &lanes {
        let Some(list) = p.list_of(*lane)? else { continue };
        if starts.contains_key(&list) {
            continue;
        }
        if let Some(s) = structure_of(p, *lane)?
            && let Some(dir) = direction(p, s.lanes)?
        {
            let mirrored = right_to_left(p, &s, dir)?;
            starts.insert(list, start_side(dir, mirrored));
        }
    }
    Ok(Named { lanes, starts })
}
