//! `master.new`, `master.from_shapes`, `master.copy_to`, `master.cut`, `master.paste` and `master.move`: masters into the Document Stencil and into a stencil open for editing.
//!
//! Each command acts on the masters the `stencil` of the call names, as `master.rename` does (`masters::resolve`: the drawing's own or a stencil open for editing, and no other), runs in that
//! document, and leaves the listing of a stencil and the drawing's undo step to `Session::in_document`. A copy is always added, and a name the list holds gets a point
//! and the copy's own number. A paste of instances that hold nothing of their own is a copy of their masters, and a paste of anything else is one master made of the shapes.
//! A cut leaves the masters on the clipboard as `stencil.copy` does and deletes them as `master.delete` does, in one step. The work on the masters themselves is in `stencil::master_add`.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

use diacraft_doc::{Document, MAX_MASTERS, Master};
use serde_json::{Value, json};

use crate::cmd::clipboard::can_paste;
use crate::cmd::master_delete;
use crate::cmd::master_window::Change;
use crate::cmd::masters::{self, Target, apart};
use crate::cmd::params::{optional_bool, optional_whole, required_ids};
use crate::cmd::shape::protect;
use crate::cmd::{CommandSpec, has_document, optional_text, required_text, required_u32};
use crate::draw;
use crate::draw::protect::Deletable;
use crate::error::{Result, bad, failed, shown};
use crate::history::Selected;
use crate::session::DocId;
use crate::stencil::master_add::{self, MAX_STENCIL_MASTERS, Scratch};
use crate::stencil::{self, Units, document_stencil};
use crate::{Session, undo_label};

/// What a step that adds masters is called, and what it puts them at.
struct Adding<'a> {
    cmd: &'static str,
    label: &'static str,
    target: &'a Target,
    at: Option<usize>,
}

/// The shapes of a page of the active document that leave it as they become a master.
struct Taking {
    page: u32,
    /// What the call named, for an Undo to select again.
    selected: Selected,
    split: Deletable,
}

// ---------------------------------------------------------------------------------------------------------------------------------- copy to

/// A master of a stencil, in a document of its own that holds it.
struct Source {
    doc: Document,
    position: usize,
}

#[expect(clippy::too_many_lines, reason = "command table")]
pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "master.new",
            "New Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, the id of the stencil that gets the master. It is `document` or left out for the drawing's own masters (the Document \
             Stencil). It may also be a stencil open for editing (stencil.new, stencil.edit), and no other stencil; name: text, optional, 1 to 255 characters \
             with no control character. No other master of the stencil holds it in any case (default: Master.n, the first of Master.0, Master.1 and so on \
             that no master holds); prompt: text, optional. At most 512 characters with no control character, the tile's tooltip; keywords: text, optional, \
             at most 1000 characters with no control character. They are the words a shape search finds the master by (its ShapeKeywords cell); icon_size: \
             whole number from 0 to 4, optional. The size of the master's icon as the file keeps it: 1 normal, 2 tall, 3 wide, 4 double; align_name: whole \
             number from 0 to 3, optional. Where the master's name stands under its icon as the file keeps it: 1 left, 2 centre, 3 right; match_by_name: true \
             or false, optional, whether a shape is matched to the master by name. The master has no shapes and a page sheet with the size and the scale of \
             the stencil's page, goes last, and is one undo step of the drawing named `New Master`. The answer is {stencil, id, name}",
            has_document,
            new
        ),
        cmd!(
            "master.from_shapes",
            "Add Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; page: whole number. The id of the page the shapes are on, in the document that is \
             active; shapes: array of whole numbers, one or more ids of the shapes, as many as a page holds, each a group with its members; name: text, optional, as \
             master.new takes it. The default is the name of the master the first shape stands for, else Master.n; at: whole number, optional. \
             The place among the stencil's masters counted from 0, past the end is last (default: last). The shapes are copied into one master \
             made for them, plain (a master's shapes name no master). The lower-left corner of their joint box is at the origin of the master's \
             page and the page is the size of that box, and the styles, colours and faces they use are brought into the stencil. A table of an \
             OpenDocument drawing is an ordinary group in the master, and the answer's notes say so. One undo step of the drawing named Drop On Stencil. \
             The answer is {stencil, id, name}, and notes when a table was made an ordinary group; take: true or false, optional (default false). \
             With true the shapes leave the page as shape.delete takes them, in the same undo step, and the answer's taken is what shape.delete \
             answers. A shape that may not be deleted then refuses the call, and nothing is changed. With false the shapes on the page stay as they are",
            has_document,
            from_shapes
        ),
        cmd!(
            "master.copy_to",
            "Copy Master",
            ["Home", "Shapes"],
            None,
            "from: text, the id of the stencil the masters are copied from. It is `document` for the drawing's own masters, a built-in or bundled stencil, a stencil file that is open, or a stencil open for editing, which may be the one copied into; \
             masters: array of the masters to copy. They are 1 to 256, each the master's id (a whole number or its text) or its name as shape.drop takes it; \
             stencil: text, optional, as master.new takes it; \
             at: whole number, optional. The place of the first copy among the stencil's masters counted from 0, past the end is last (default: last). \
             Each copy is added, whatever the stencil holds, and keeps its name where the stencil holds none like it, else the name with a point and its own number. It keeps its BaseID and has a UniqueID of its own when the stencil holds one that starts as it does. \
             One undo step of the drawing named Drop On Stencil. The answer is {stencil, added: [{id, name}], notes}",
            has_document,
            copy_to
        ),
        cmd!(
            "master.cut",
            "Cut",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; \
             masters: array of the masters to cut, 1 to 256, each the master's id (a whole number or its text) or its name. \
             The masters are put on the session's clipboard as stencil.copy puts them, and deleted as master.delete deletes them: the instances of each become plain shapes, and a master that cannot be deleted refuses the call, so that nothing is cut. \
             One undo step of the drawing named Cut. The answer is {stencil, cut: [{id, name}]}",
            has_document,
            cut
        ),
        cmd!(
            "master.paste",
            "Paste",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; at: whole number, optional, the place of the first master among the stencil's masters counted from 0, past \
             the end is last (default: last). When every shape on the clipboard is an instance of a master that holds nothing of its own but its place, as stencil.copy \
             leaves them, the masters they stand for are added. That is one for each, in order, as master.copy_to adds them. Any other copy of shapes becomes one master \
             made for it, as master.from_shapes makes it. One undo step of the drawing named Paste. The answer is {stencil, added: [{id, name}]}",
            can_paste,
            paste
        ),
        cmd!(
            "master.move",
            "Move Master",
            ["Home", "Shapes"],
            None,
            "stencil: text, optional, as master.new takes it; \
             masters: array of the masters to move, 1 to 256. Each is the master's id (a whole number or its text) or its name; \
             to: whole number, the place the first of them is put at among the stencil's other masters counted from 0, past the end is last. \
             The masters keep their order in the stencil, whatever order they are named in. A move that changes nothing is no undo step, and a move is one of the drawing named Move Master. The answer is {stencil, moved, changed}",
            has_document,
            move_masters
        ),
    ]
}

// ---------------------------------------------------------------------------------------------------------------------------------- shared

/// The list's place for a number a call gives: a number too large for the platform is the end.
fn place_of(n: Option<u32>) -> Option<usize> {
    n.map(|n| usize::try_from(n).unwrap_or(usize::MAX))
}

/// The title of the list of masters, as a refusal names it.
fn title_of(s: &Session, target: &Target) -> String {
    match target {
        Target::Drawing => document_stencil::TITLE.to_owned(),
        Target::Stencil(id) => s.side_info(&DocId::Stencil(id.clone())).map_or_else(|| id.clone(), |info| info.title),
    }
}

/// Refuses in words when `adding` masters would take the list past what it may hold (section 11 of the design: 4,096 in a stencil).
pub(in crate::cmd) fn room(s: &Session, doc: &Document, target: &Target, adding: usize, cmd: &str) -> Result<()> {
    let (most, words) = most_of(s, target);
    if doc.masters.len().saturating_add(adding) > most { Err(failed(cmd, words)) } else { Ok(()) }
}

/// The most masters the list of `target` may hold, and the words of a refusal of one more.
fn most_of(s: &Session, target: &Target) -> (usize, String) {
    match target {
        Target::Drawing => (MAX_MASTERS, format!(crate::said!("The drawing holds {most} masters, the most it may hold."), most = &MAX_MASTERS)),
        Target::Stencil(_) => {
            let name = shown(&title_of(s, target));
            (MAX_STENCIL_MASTERS, format!(crate::said!("{name} holds 4,096 masters, the most a stencil may hold here."), name = &name))
        }
    }
}

/// The name a master has when the call gives none: the first of Master.0, Master.1 and so on that no master of `doc` holds.
fn free_name(doc: &Document) -> String {
    let held = masters::held_names(doc, usize::MAX, format!("master.{}", doc.masters.len()).len());
    let free = (0..=doc.masters.len()).find(|n| !held.contains(&format!("master.{n}")));
    format!("Master.{}", free.unwrap_or(doc.masters.len()))
}

/// The text a new master's identity is made from: the name, how many masters there are, the time, and a number the process makes at random where it can, so that two stencils made on one second
/// give their first master two identities.
fn seed(s: &Session, name: &str, doc: &Document) -> String {
    let random = RandomState::new().build_hasher().finish();
    format!("{name}|{}|{}|{random:016x}", doc.masters.len(), s.now().unwrap_or(0))
}

/// The masters named in `ids` as `{id, name}`, for an answer.
fn listed(doc: &Document, ids: &[u32]) -> Vec<Value> {
    ids.iter().filter_map(|id| doc.master(*id)).map(|master| json!({ "id": master.id, "name": masters::named(master) })).collect()
}

// ---------------------------------------------------------------------------------------------------------------------------------- new

/// Adds an empty master → `{stencil, id, name}`.
fn new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.new";
    let mut change = Change::read(p, ID, false)?;
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let given = change.name.take();
    s.in_document(ID, &target.owner(), |s| {
        let doc = s.document_or(ID)?;
        room(s, doc, &target, 1, ID)?;
        let name = match given {
            Some(name) if masters::taken(doc, usize::MAX, &name) => return Err(bad(ID, format!("{} is taken in this stencil", shown(&name)))),
            Some(name) => name,
            None => free_name(doc),
        };
        let id = add_blank(s, &name, (ID, undo_label::NEW_MASTER), |master| change.write(master, &masters::Universal::Follow).map(|_| ()))?;
        Ok(json!({ "stencil": target.id(), "id": id, "name": name }))
    })
}

/// Adds a master with no shapes called `name` to the active document, as `dress` leaves it, in the step `label` of the command `cmd`. → its `ID`.
pub(in crate::cmd) fn add_blank(
    s: &mut Session,
    name: &str,
    (cmd, label): (&'static str, &'static str),
    dress: impl FnOnce(&mut Master) -> Result<()>,
) -> Result<u32> {
    let seed = seed(s, name, s.document_or(cmd)?);
    s.edit(label, |doc| {
        let mut master = master_add::blank(doc, &seed).map_err(|problem| problem.into_engine(cmd))?;
        dress(&mut master)?;
        masters::write_name(&mut master, name, &masters::Universal::Follow);
        master_add::add(doc, master, None).map_err(|problem| problem.into_engine(cmd))
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------- from shapes

/// Adds one master made of page shapes → `{stencil, id, name}`, and `taken`, what `shape.delete` answers, when the shapes leave their page.
fn from_shapes(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.from_shapes";
    let page = required_u32(p, "page", ID)?;
    let shapes = required_ids(p, "shapes", ID)?;
    let given = optional_text(p, "name", ID)?.map(str::to_owned);
    if let Some(name) = &given {
        masters::check_name(name).map_err(|rule| bad(ID, rule))?;
    }
    let at = place_of(optional_whole(p, "at", ID)?);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let take = optional_bool(p, "take", ID)?.unwrap_or(false);
    // The shapes are on a page of the document that is active, which is not the stencil's when the stencil is another document.
    let taking = if take { Some(takeable(s, page, &shapes, ID)?) } else { None };
    let source = s.document_or(ID)?.clone();
    // A list of lanes takes its frame and its phases off the page with it, and the master gets them as a cut does.
    let copied: Vec<u32> = shapes.iter().chain(taking.iter().flat_map(|taking| &taking.split.frames)).copied().collect();
    let clip = draw::copy_shapes(&source, page, &copied).map_err(|problem| problem.into_engine(ID))?;
    let scratch = master_add::paste_apart(&source, &clip, Some(page)).map_err(|problem| problem.into_engine(ID))?;
    let adding = Adding { cmd: ID, label: undo_label::DROP_ON_STENCIL, target: &target, at };
    match taking {
        Some(taking) => made_of_taken(s, &scratch, given, &adding, taking),
        None => s.in_document(ID, &target.owner(), |s| made_of_shapes(s, &scratch, given, &adding)),
    }
}

/// The shapes `ids` of `page`, to take off it, or the refusal in words when a lock keeps one of them: all go or none.
fn takeable(s: &Session, page: u32, ids: &[u32], cmd: &str) -> Result<Taking> {
    let split = crate::cmd::shape::deletable(s, page, ids, cmd, "deleted")?;
    protect::refused_whole(cmd, false, &split.passed, "deleted")?;
    Ok(Taking { page, selected: Selected::of(page, ids), split })
}

/// Adds the master the shapes of `scratch` make, and takes those shapes off their page as `shape.delete` does. It is one step of the drawing; for the shapes of a master window it is a step of the
/// window and one of the drawing, as a window has steps of its own.
fn made_of_taken(s: &mut Session, scratch: &Scratch, given: Option<String>, adding: &Adding<'_>, taking: Taking) -> Result<Value> {
    let Adding { cmd, label, target, .. } = *adding;
    let Taking { page, selected, split } = taking;
    let take_off = |doc: &mut Document| crate::cmd::shape::take_off(doc, page, &split, true).map_err(|problem| problem.into_engine(cmd));
    let owner = target.owner();
    let (mut made, taken) = if &owner == s.active_document() {
        let (name, seed) = name_and_seed(s, scratch, given, adding)?;
        let (id, taken) = s.edit_selected(label, selected, |doc| Ok((add_made(doc, scratch, &name, &seed, adding)?, take_off(doc)?)))?;
        (made_answer(scratch, target, id, &name), taken)
    } else {
        let taken = s.edit_selected(label, selected, take_off)?;
        (s.in_document_joined(cmd, &owner, |s| made_of_shapes(s, scratch, given, adding))?, taken)
    };
    made["taken"] = taken;
    Ok(made)
}

/// Adds the master the shapes of `scratch` make to the active document.
fn made_of_shapes(s: &mut Session, scratch: &Scratch, given: Option<String>, adding: &Adding<'_>) -> Result<Value> {
    let (name, seed) = name_and_seed(s, scratch, given, adding)?;
    let id = s.edit(adding.label, |doc| add_made(doc, scratch, &name, &seed, adding))?;
    Ok(made_answer(scratch, adding.target, id, &name))
}

/// The name of the master the shapes of `scratch` make in the active document, `given` or worked out, and the text its identity is made from. A name that is taken is refused, and a full list.
fn name_and_seed(s: &Session, scratch: &Scratch, given: Option<String>, adding: &Adding<'_>) -> Result<(String, String)> {
    let Adding { cmd, target, .. } = *adding;
    let doc = s.document_or(cmd)?;
    room(s, doc, target, 1, cmd)?;
    let name = match given {
        Some(name) if masters::taken(doc, usize::MAX, &name) => return Err(bad(cmd, format!("{} is taken in this stencil", shown(&name)))),
        Some(name) => name,
        None => scratch.first_master_name().map_or_else(|| free_name(doc), |first| apart(doc, &first)),
    };
    let seed = seed(s, &name, doc);
    Ok((name, seed))
}

/// Adds the master the shapes of `scratch` make to `doc`, called `name` → its `ID`.
fn add_made(doc: &mut Document, scratch: &Scratch, name: &str, seed: &str, adding: &Adding<'_>) -> Result<u32> {
    let Adding { cmd, at, .. } = *adding;
    let mut master = scratch.master_for(doc, seed).map_err(|problem| problem.into_engine(cmd))?;
    masters::write_name(&mut master, name, &masters::Universal::Follow);
    master_add::add(doc, master, at).map_err(|problem| problem.into_engine(cmd))
}

/// The answer for the master `id` made of the shapes of `scratch`.
fn made_answer(scratch: &Scratch, target: &Target, id: u32, name: &str) -> Value {
    let mut out = json!({ "stencil": target.id(), "id": id, "name": name });
    if let (Some(out), Some(note)) = (out.as_object_mut(), scratch.tables_note()) {
        out.insert("notes".to_owned(), json!([note]));
    }
    out
}

/// The master `key` of the stencil `from`, as a copy takes it: where it is in a document that holds it.
fn source_master(s: &mut Session, from: &str, key: &str, units: Units) -> Result<Source> {
    const ID: &str = "master.copy_to";
    if from == document_stencil::ID {
        let doc = s.document_of(&DocId::Drawing).ok_or_else(|| failed(ID, "no document open"))?;
        let position = document_stencil::opened(&doc).find(key).map(|entry| entry.position);
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        let position = position.ok_or_else(|| bad(ID, format!("no master `{}` in the Document Stencil (see stencil.list)", shown(key))))?;
        return Ok(Source { doc: Document::clone(&doc), position });
    }
    if let Some(built_in) = stencil::named_stencil(from) {
        let spec = stencil::find_master_in(built_in, key)
            // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
            .ok_or_else(|| bad(ID, format!("no master `{}` in the built-in stencil `{}` (see stencil.list)", shown(key), shown(from))))?;
        if stencil::editable::is_code(spec) {
            return Err(failed(ID, format!("{} is made by code and has no master to copy", shown(spec.name))));
        }
        let mut scratch = Document::new_blank();
        let id = stencil::ensure_master_in(&mut scratch, spec, units).map_err(|why| draw::Problem::from(why).into_engine(ID))?;
        let position = scratch.masters.iter().position(|m| m.id == id).ok_or_else(|| failed(ID, "the master could not be had"))?;
        return Ok(Source { doc: scratch, position });
    }
    let opened = crate::cmd::stencils::stencil_for_use(s, from, ID)?
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        .ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(from))))?;
    let entry = opened
        .find(key)
        .cloned()
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        .ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(key), shown(opened.id()))))?;
    let (doc, position) = opened.source(&entry).map_err(|why| failed(ID, why))?;
    Ok(Source { doc: doc.into_owned(), position })
}

/// Copies masters of other stencils → `{stencil, added: [{id, name}], notes}`, and `brought_with` for the masters that a `USE()` of them named.
fn copy_to(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.copy_to";
    let from = required_text(p, "from", ID)?.to_owned();
    let keys = masters::master_keys(p, ID)?;
    let at = place_of(optional_whole(p, "at", ID)?);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let units = Units::of_drawing(s.document_of(&target.owner()).as_deref());
    let sources = keys.iter().map(|key| source_master(s, &from, key, units)).collect::<Result<Vec<Source>>>()?;
    let adding = Adding { cmd: ID, label: undo_label::DROP_ON_STENCIL, target: &target, at };
    s.in_document(ID, &target.owner(), |s| copies_in_active(s, &sources, &adding))
}

/// Adds a copy of each of `sources` to the active document, in order, from the place the step names.
fn copies_in_active(s: &mut Session, sources: &[Source], adding: &Adding<'_>) -> Result<Value> {
    let Adding { cmd, label, target, at } = *adding;
    let doc = s.document_or(cmd)?;
    room(s, doc, target, sources.len(), cmd)?;
    let (most, full) = most_of(s, target);
    let (added, notes, with) = s.edit(label, |doc| {
        let (mut ids, mut notes, mut with) = (Vec::with_capacity(sources.len()), Vec::new(), Vec::new());
        let mut copying = stencil::Copying::of_picked();
        for (k, source) in sources.iter().enumerate() {
            let brought = copying.add(doc, &source.doc, source.position).map_err(|why| failed(cmd, format!("the master cannot be copied: {why}")))?;
            if let Some(at) = at {
                master_add::put_at(doc, brought.id, at.saturating_add(k));
            }
            ids.push(brought.id);
            notes.extend(brought.notes);
            with.extend(brought.with);
        }
        // The masters a copy names by `USE()` came with it, and the list holds them too.
        if doc.masters.len() > most {
            return Err(failed(cmd, full));
        }
        Ok((listed(doc, &ids), notes, with))
    })?;
    let mut out = json!({ "stencil": target.id(), "added": added, "notes": notes });
    stencil::add_brought_with(&mut out, &with);
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------------------------- cut and paste

/// Cuts masters → `{stencil, cut: [{id, name}]}`.
fn cut(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.cut";
    let keys = masters::master_keys(p, ID)?;
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let before = s.clipboard().cloned();
    let entries: Vec<Value> = keys.iter().map(|key| json!({ "master": key, "stencil": target.id() })).collect();
    crate::cmd::stencil_copy::copy(s, &json!({ "masters": entries }))?;
    let done = s.in_document(ID, &target.owner(), |s| master_delete::delete_in_active(s, &keys, &target, undo_label::CUT_MASTER));
    match done {
        Ok(deleted) => Ok(json!({ "stencil": target.id(), "cut": deleted["deleted"] })),
        Err(refused) => {
            // A cut that is refused leaves the clipboard as it was.
            s.set_clipboard(before);
            Err(refused)
        }
    }
}

/// Pastes the clipboard as masters → `{stencil, added: [{id, name}]}`.
fn paste(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.paste";
    let at = place_of(optional_whole(p, "at", ID)?);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    let clip = s.clipboard().filter(|clip| !clip.is_empty()).cloned().ok_or_else(|| failed(ID, "The clipboard holds no shapes."))?;
    let base = s.document_or(ID)?.clone();
    let page = (!clip.is_foreign()).then(|| clip.source_page());
    let scratch = master_add::paste_apart(&base, &clip, page).map_err(|problem| problem.into_engine(ID))?;
    let adding = Adding { cmd: ID, label: undo_label::PASTE_MASTER, target: &target, at };
    s.in_document(ID, &target.owner(), |s| match scratch.plain_masters() {
        Some(places) => {
            let sources: Vec<Source> = places.iter().map(|position| Source { doc: scratch.document().clone(), position: *position }).collect();
            copies_in_active(s, &sources, &adding)
        }
        None => made_of_shapes(s, &scratch, None, &adding).map(|made| {
            let mut out = json!({ "stencil": target.id(), "added": [{ "id": made["id"], "name": made["name"] }] });
            if let (Some(out), Some(notes)) = (out.as_object_mut(), made.get("notes")) {
                out.insert("notes".to_owned(), notes.clone());
            }
            out
        }),
    })
}

// ---------------------------------------------------------------------------------------------------------------------------------- move

/// Moves masters → `{stencil, moved, changed}`.
fn move_masters(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "master.move";
    let keys = masters::master_keys(p, ID)?;
    let to = place_of(Some(required_u32(p, "to", ID)?)).unwrap_or(usize::MAX);
    let target = masters::resolve(s, optional_text(p, "stencil", ID)?, ID)?;
    s.in_document(ID, &target.owner(), |s| {
        let doc = s.document_or(ID)?;
        let listed = document_stencil::opened(doc);
        let places = keys.iter().map(|key| masters::position(&listed, key, ID, &target)).collect::<Result<Vec<usize>>>()?;
        let changed = s.edit_if(undo_label::MOVE_MASTER, |doc| {
            let changed = master_add::move_masters(doc, &places, to);
            Ok((changed, changed))
        })?;
        Ok(json!({ "stencil": target.id(), "moved": if changed { keys.len() } else { 0 }, "changed": changed }))
    })
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/stencils/master_add/tests.rs"]
mod tests;
