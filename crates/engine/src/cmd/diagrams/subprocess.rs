//! The sub-process pages of a process: `process.create_subprocess`, `process.link_subprocess`, `process.move_to_subprocess` and `process.subprocesses`, documented in
//! `docs/commands/diagrams.md`.
//!
//! Each command that writes is one undo step. The rules of which shape leads where are in `draw/page/subprocess.rs`.

use std::collections::HashSet;

use diacraft_doc::{Document, Owner, ShapeRef, check_given_page_name};
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::documents::can_edit_pages;
use crate::cmd::params::{listed_ids, optional_bool, page_or_first, target_page};
use crate::cmd::stencils::master_key;
use crate::cmd::{CommandSpec, from_doc, has_document, optional_text, required_u32};
use crate::draw::subprocess::activity::{activity_kind, turn_tasks};
use crate::draw::subprocess::link::link_to_page;
use crate::draw::subprocess::move_out::{MoveOut, move_out};
use crate::draw::subprocess::new_page::new_page;
use crate::draw::subprocess::page_name::page_name;
use crate::draw::subprocess::takes::{Standing, Taken, create_asks, create_takes, link_asks, link_takes, move_asks};
use crate::draw::subprocess::{SubProcessLink, SubProcessLinks};
use crate::draw::{Reader, Which};
use crate::error::Result;
use crate::undo_label;

/// The most shapes, and the most shapes that lead to the page, one answer of `process.subprocesses` lists.
const MAX_LISTED: usize = 1_000;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "process.create_subprocess",
            "New Sub-Process",
            ["Process", "Subprocess"],
            None,
            "id: whole number, the shape that gets a page of its own. A shape in a group stands for its outermost group; page: whole number, optional, the shape's page (default the first page that holds it); name: text, optional, the name of \
             the page made, at most 31 characters, not \"page\" and digits, and not the name of another page. Without it the whole text of the shape on one line, each slash as a low line, up to 255 characters. A page is made each \
             time, and the shape's link leads to the new one. Answers {page, id, target, name, link, replaced, text_added, converted}: target is the page's id, link is the name of the link's row, replaced says that the shape led to \
             another page before, text_added says that a shape that showed no text was given the page's name, and converted says that a BPMN Task became a collapsed sub-process",
            can_edit_pages,
            create
        ),
        cmd!(
            "process.link_subprocess",
            "Link to Sub-Process",
            ["Process", "Subprocess"],
            None,
            "ids: array of whole numbers, the shapes of one page that lead to the page. A connector or a line is passed over, and a shape on a locked layer is passed over and listed in skipped. With every shape named on one, the call is refused; to: whole number, the id of the page, which is not a background page; page: whole \
             number, optional, the shapes' page (default the first page that holds them all). A shape that leads to another page has that link written anew, and its other links stay. Answers {page, ids, target, name, added, replaced, converted, skipped}: \
             ids are the shapes whose links changed, added counts the links made, replaced counts the links written anew, converted is the ids of the BPMN Tasks that became collapsed sub-processes, and skipped is {id, why} for each shape passed over",
            has_document,
            link
        ),
        cmd!(
            "process.move_to_subprocess",
            "Move to Sub-Process",
            ["Process", "Subprocess"],
            None,
            "ids: array of whole numbers, the shapes that move to a page of their own: two or more, connectors counted, or one container. A shape in a group stands for its outermost group, and a swimlane or a pool is refused. The order counts only where \
             flows reach several of the shapes: the one named first gives the place of the shape left; page: whole \
             number, optional, the shapes' page (default the first page that holds them all); name: text, optional, the name of the page made, at most 31 characters, not \"page\" and digits, and not the name of another page (default the name of \
             an added page); master: text or whole number, optional, the master of the shape left in their place, by the id or the name of a built-in master or of the drawing's own (default BPMN's Sub-Process for BPMN shapes, else Subprocess). \
             Answers {page, id, target, name, moved, reglued, stayed, copied, lanes, notes}: id is the shape left, target is the page's id, moved is {from, to} for each shape and connector moved, with its id on both pages, reglued is {id, end} \
             for each connector's end now glued to the shape left, stayed is the ids of the named connectors that stay, copied is {from, to} for those of them with a copy on the new page, lanes is the ids of the frames of the cross-functional flowcharts copied there, \
             and notes is what was done otherwise than asked",
            can_edit_pages,
            move_to
        ),
        cmd!(
            query "process.subprocesses",
            "Sub-Processes",
            ["Process", "Subprocess"],
            None,
            "page: whole number, optional, the page asked about (default the first page that is not a background); ids: array of whole numbers, optional, the selection, for which the answer says whether the three commands would take it; \
             led_from: true or false, optional (default false), whether to list the shapes of other pages whose sub-process page this is, which reads every page. Answers {page, shapes, more, led_from, can}: shapes are {id, state, target, \
             name, link, kind} for each shape that leads to a sub-process page (state page), names a page that is not there (missing) or another document (document). kind is embedded, reusable or null, and can is {create, link, move}, each null when \
             the command would take the ids and else why not. A lock, a swimlane, a pool and a drawing that holds as many pages as it can are told when the command runs",
            has_document,
            subprocesses
        ),
    ]
}

fn create(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.create_subprocess";
    let id = required_u32(p, "id", ID)?;
    let given = optional_text(p, "name", ID)?;
    // A name a program gives is held to the rules of page names, as `page.add` holds it.
    if let Some(name) = given {
        check_given_page_name(name).map_err(|e| from_doc(ID, e))?;
    }
    let page = target_page(s, p, &[id], ID)?;
    s.edit(undo_label::NEW_SUB_PROCESS, |doc| {
        let shape = create_takes(doc, page, &[id]).map_err(|e| e.into_engine(ID))?;
        make(doc, page, shape, given)
    })
}

/// Makes the page, the link and the text of Create New for `shape`, and turns a Task.
fn make(doc: &mut Document, page: u32, shape: Standing, given: Option<&str>) -> Result<Value> {
    const ID: &str = "process.create_subprocess";
    let id = shape.id;
    let (text, holds_fields) = shown_text(doc, page, id);
    let name = match given {
        Some(name) => {
            doc.check_free_page_name(name, None).map_err(|e| from_doc(ID, e))?;
            Some(name.to_owned())
        }
        None => page_name(doc, &text),
    };
    let (target, name) = new_page(doc, page, name.as_deref()).map_err(|e| e.into_engine(ID))?;
    let taken = Taken { shapes: vec![shape], lines: Vec::new() };
    let replaced = link_to_page(doc, page, &taken, target).map_err(|e| e.into_engine(ID))?.replaced > 0;
    let link = SubProcessLinks::new(doc).lead(page, id).map(|lead| lead.row);
    let text_added = text.is_empty() && !holds_fields && add_text(doc, page, id, &name)?;
    let converted = !turn_tasks(doc, page, &taken.shapes).map_err(|e| e.into_engine(ID))?.is_empty();
    Ok(
        json!({"page": page, "id": id, "target": target, "name": name, "link": link, "replaced": replaced, "text_added": text_added, "converted": converted}),
    )
}

/// The text the shape is known by (`draw::words_holder`), its fields worked out, and whether it holds any.
fn shown_text(doc: &Document, page: u32, shape: u32) -> (String, bool) {
    let holder = doc.find_shape(diacraft_doc::Owner::Page(page), shape).map(|at| crate::draw::words_holder(&crate::draw::Reader::new(doc), &at));
    let Some(view) = holder.and_then(|at| crate::draw::shown_text_view_at(doc, &at)) else { return (String::new(), false) };
    let mut fields = view.fields.iter().peekable();
    let mut text = String::new();
    for (at, c) in view.chars.chars().enumerate() {
        while let Some(field) = fields.next_if(|field| field.at <= at) {
            text.push_str(&field.text);
        }
        text.push(c);
    }
    fields.for_each(|field| text.push_str(&field.text));
    (text, !view.fields.is_empty())
}

/// Gives a shape that shows no text the page's name, unless its text may not be changed.
fn add_text(doc: &mut Document, page: u32, shape: u32, name: &str) -> Result<bool> {
    const ID: &str = "process.create_subprocess";
    let holder = crate::draw::typing_target(doc, page, shape);
    if crate::draw::text_edit_refusal(doc, page, holder).is_some() {
        return Ok(false);
    }
    crate::draw::set_text(doc, page, holder, name).map_err(|e| e.into_engine(ID))
}

fn link(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.link_subprocess";
    let ids = listed_ids(p, "ids", ID)?;
    let to = required_u32(p, "to", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    s.edit_if(undo_label::LINK_TO_SUB_PROCESS, |doc| {
        let taken = link_takes(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
        let linked = link_to_page(doc, page, &taken, to).map_err(|e| e.into_engine(ID))?;
        // A shape linked to its own page, or to one that leads back to it, has no sub-process page from this link, and a Task stays one.
        let turn: Vec<Standing> = if to == page {
            Vec::new()
        } else {
            let mut links = SubProcessLinks::new(doc);
            let changed: HashSet<u32> = linked.ids.iter().copied().collect();
            taken
                .shapes
                .iter()
                .filter(|shape| changed.contains(&shape.id) && matches!(links.state(page, shape.id), SubProcessLink::Page(_)))
                .cloned()
                .collect()
        };
        let converted = turn_tasks(doc, page, &turn).map_err(|e| e.into_engine(ID))?;
        let skipped: Vec<Value> = linked.skipped.iter().map(|(id, why)| json!({"id": id, "why": why})).collect();
        let answer = json!({"page": page, "ids": linked.ids, "target": to, "name": linked.name, "added": linked.added, "replaced": linked.replaced, "converted": converted, "skipped": skipped});
        Ok((answer, !linked.ids.is_empty()))
    })
}

fn move_to(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.move_to_subprocess";
    let ids = listed_ids(p, "ids", ID)?;
    let name = optional_text(p, "name", ID)?;
    if let Some(name) = name {
        check_given_page_name(name).map_err(|e| from_doc(ID, e))?;
    }
    let master = match p.get("master") {
        None | Some(Value::Null) => None,
        Some(_) => Some(master_key(p, ID)?),
    };
    let page = target_page(s, p, &ids, ID)?;
    // The page made has the number after the highest: the shapes a page of that number held before are not given again.
    let next = s.document_or(ID)?.pages.iter().map(|on| on.id).max().and_then(|highest| highest.checked_add(1)).unwrap_or(u32::MAX);
    let above = [s.id_floor(page), s.id_floor(next)];
    let asked = MoveOut { page, ids: &ids, name, master: master.as_deref(), above, follow: s.apply_theme_to_new_shapes() };
    let done = s.edit(undo_label::MOVE_TO_SUB_PROCESS, |doc| {
        if let Some(name) = name {
            doc.check_free_page_name(name, None).map_err(|e| from_doc(ID, e))?;
        }
        move_out(doc, &asked).map_err(|e| e.into_engine(ID))
    })?;
    for (page, highest) in [page, done.target].into_iter().zip(done.highest) {
        s.note_id(page, highest);
    }
    let pairs = |pairs: &[(u32, u32)]| pairs.iter().map(|(from, to)| json!({"from": from, "to": to})).collect::<Vec<_>>();
    let end = |which: Which| if which == Which::Begin { "begin" } else { "end" };
    let reglued: Vec<Value> = done.reglued.iter().map(|(id, which)| json!({"id": id, "end": end(*which)})).collect();
    Ok(json!({
        "page": page, "id": done.id, "target": done.target, "name": done.name, "moved": pairs(&done.moved), "reglued": reglued,
        "stayed": done.stayed, "copied": pairs(&done.copied), "lanes": done.lanes, "notes": done.notes,
    }))
}

fn subprocesses(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "process.subprocesses";
    let page = page_or_first(s, p, ID)?;
    let ids = match p.get("ids") {
        None | Some(Value::Null) => None,
        Some(_) => Some(listed_ids(p, "ids", ID)?),
    };
    let led_from = optional_bool(p, "led_from", ID)?.unwrap_or(false);
    let doc = s.document_or(ID)?;
    let mut links = SubProcessLinks::new(doc);
    let (shapes, mut more) = listed(doc, &mut links, page);
    let mut answer = json!({"page": page, "shapes": shapes});
    if led_from {
        let (from, cut) = leading_here(doc, &mut links, page);
        more |= cut;
        answer["led_from"] = Value::Array(from);
    }
    answer["more"] = Value::Bool(more);
    if let Some(ids) = ids {
        answer["can"] = can(doc, page, &ids);
    }
    Ok(answer)
}

/// The shapes that stand on a page and are not deleted, each with its address, in drawing order.
fn top_shapes(doc: &Document, page: u32) -> Vec<(ShapeRef, u32)> {
    let shapes = doc.page(page).into_iter().flat_map(|on| on.shapes.iter().enumerate());
    let at = |index: usize| u32::try_from(index).ok().map(|step| ShapeRef { owner: Owner::Page(page), path: vec![step] });
    shapes.filter(|(_, shape)| !shape.del).filter_map(|(index, shape)| Some((at(index)?, shape.id))).collect()
}

/// The shapes of the page that lead somewhere, and whether there are more than are listed.
fn listed(doc: &Document, links: &mut SubProcessLinks<'_>, page: u32) -> (Vec<Value>, bool) {
    let mut out = Vec::new();
    let reader = Reader::new(doc);
    for (at, id) in top_shapes(doc, page) {
        let Some(lead) = links.lead(page, id) else { continue };
        if out.len() >= MAX_LISTED {
            return (out, true);
        }
        let (state, target, name) = match lead.link {
            SubProcessLink::Page(to) => ("page", Some(to), doc.page(to).map(|on| on.name.to_string()).unwrap_or_default()),
            SubProcessLink::Document => ("document", None, lead.text),
            SubProcessLink::Missing => ("missing", None, lead.text),
            SubProcessLink::None => continue,
        };
        let kind = activity_kind(&reader, &at);
        out.push(json!({"id": id, "state": state, "target": target, "name": name, "link": lead.row, "kind": kind}));
    }
    (out, false)
}

/// The shapes of other pages whose sub-process page is `page`, and whether there are more than are listed.
fn leading_here(doc: &Document, links: &mut SubProcessLinks<'_>, page: u32) -> (Vec<Value>, bool) {
    let mut out = Vec::new();
    let others: Vec<u32> = doc.numbered_pages().map(|on| on.id).filter(|&id| id != page).collect();
    for from in others {
        for (_, id) in top_shapes(doc, from) {
            if links.state(from, id) != SubProcessLink::Page(page) {
                continue;
            }
            if out.len() >= MAX_LISTED {
                return (out, true);
            }
            out.push(json!({"page": from, "id": id}));
        }
    }
    (out, false)
}

/// Why Create New, Link to Existing and Create from Selection would not take `ids`, or null for the one that would. A lock, a lane, a pool and a drawing with no room for a page are told
/// when the command runs.
fn can(doc: &Document, page: u32, ids: &[u32]) -> Value {
    let create = create_asks(doc, page, ids).err().map(|problem| problem.message);
    let link = link_asks(doc, page, ids).err().map(|problem| problem.message);
    let move_out = move_asks(doc, page, ids).err().map(|problem| problem.message);
    json!({"create": create, "link": link, "move": move_out})
}
