//! Group and ungroup. The rules are in `draw/group.rs` and `docs/commands/shapes.md`.

pub(in crate::cmd) mod in_group;
pub(in crate::cmd) mod members;

use std::collections::HashMap;

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_bool, optional_whole, required_ids, target_page};
use crate::cmd::{CommandSpec, has_document};
use crate::draw;
use crate::draw::from_master::{TakeApart, break_links};
use crate::error::{Result, bad};
use crate::undo_label;

/// The undo labels of the two commands, the menu items' names (the specifications give none of their own).
const ADD_TO_GROUP: &str = "Add to Group";
const REMOVE_FROM_GROUP: &str = "Remove from Group";

/// What `shape.ungroup` takes apart: the shapes named, and the pictures among them.
struct Apart {
    page: u32,
    ids: Vec<u32>,
    pictures: Vec<u32>,
    /// The `ID` above which the shapes of the pictures are given.
    above: u32,
    break_master: bool,
}

impl Apart {
    /// Makes the pictures into groups and takes every group apart → the answer, the highest `ID` given and whether anything changed.
    fn take(&self, doc: &mut Document) -> Result<(Value, u32, bool)> {
        const ID: &str = "shape.ungroup";
        let made = if self.pictures.is_empty() {
            None
        } else {
            let made = draw::convert_group::convert_for_ungroup(doc, self.page, &self.pictures, self.above, self.break_master);
            Some(made.map_err(|problem| problem.into_engine(ID))?)
        };
        let group_of: HashMap<u32, u32> = made.iter().flat_map(|made| &made.outcome.converted).map(|c| (c.picture, c.group)).collect();
        let ids: Vec<u32> = self.ids.iter().map(|id| group_of.get(id).copied().unwrap_or(*id)).collect();
        if self.break_master {
            break_links(doc, self.page, &ids, TakeApart::Ungroup).map_err(|problem| problem.into_engine(ID))?;
        }
        let taken = draw::ungroup_shapes(doc, self.page, &ids).map_err(|problem| problem.into_engine(ID))?;
        let mut out = json!({ "page": self.page, "ungrouped": taken.groups, "ids": taken.members });
        let mut highest = 0;
        if let Some(made) = made {
            // Nothing taken apart: the words of the first picture left as it is, as Convert to Group refuses.
            if taken.groups == 0
                && let Some(refusal) = made.refusal
            {
                return Err(refusal.into_engine(ID));
            }
            highest = made.outcome.highest;
            tell(&mut out, &made.outcome);
        }
        Ok((out, highest, taken.groups > 0))
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.group",
            "Group Shapes",
            ["Home", "Arrange"],
            Some("Cmd+Shift+G"),
            "ids: array of whole numbers, the shapes to group, one at least, all in the page's drawing or all members of one group (not of a group with LockGroup, which is \
             refused in words). A container or a list takes what it holds along, at every depth, and a member of a locked container that stays on the page is refused in words. \
             The group is an added shape whose frame is the box that holds them, in the place of the topmost. An instance among them is given a local copy of \
             its master's geometry and holds its width, height and pin as formulas of the group, as a file's nested instance does. One shape alone makes a group that holds it, \
             and is refused in words when it is a group or a guide (a shape named with the group it is in counts once). One member of a group named alone is taken out of its \
             group as shape.remove_from_group takes it, with the same refusals. A group that holds it alone is then made one level up, in front of everything there (a group left \
             with no member goes with it, but not a shape made from a master), in one undo step named Group. One part of a shape made from a master leaves it with no question, as the shape keeps its master and the part takes its own cells; break_master: true or false, optional (default false), taken and not needed; page: whole number, optional. The id of the page (default: the first page holding all the shapes)",
            has_document,
            group
        ),
        cmd!(
            "shape.ungroup",
            "Ungroup Shapes",
            ["Home", "Arrange"],
            Some("Cmd+Shift+U"),
            "ids: array of whole numbers, the shapes to ungroup. Each one that holds members is taken apart, one level, and its members take its place and draw \
             where they did. One that has words or a figure of its own stays as a plain shape with them, whose box fits the figure, and is listed in ids. A group with no members is made a plain shape again, with the same id and nothing else changed, counts as a group taken apart, is listed in \
             ids and makes the undo step Ungroup. One with no members, no words and no figure of its own is deleted, and not listed in ids. Each SVG, EMF, WMF and StarView picture among them, and each object of another program that shows one, is taken apart too, in the same undo step named Ungroup: the shapes Convert to Group makes of it stand where \
             the picture showed them, and are listed in ids. A picture that does not convert is listed in skipped, in the words of shape.convert_to_group, and with nothing taken apart the call is refused \
             in the words of the first. What a metafile holds that shapes cannot show is counted in notes. Any other shape with no members is left alone. A shape whose only members are its data graphic's is left as it is, with nothing taken apart, and makes one undo step named Ungroup. One that \
             holds members of its own besides the graphic's is taken apart with them. The members of its graphic stay shapes of the page, each an instance of its \
             style's master that shows what it showed and is on the Data Graphic layer. The shape's Shape Data and its graphic go with it, and the step is named \
             Ungroup. A group with LockGroup, and a group inside one, is not taken apart and is listed in the answer's locked, with says, the words of why. So are a list, a frame, a lane \
             and a phase of a flowchart, a pool, and a callout of the Insert tab. An ungroup of only such shapes is refused in words. A container that is a group leaves the shapes that drew it, and what it held is in it no more, as after container.disband, which refuses the same ones; break_master: true or false, optional (default false). True takes apart a shape or a picture made from a master too and breaks its link to it: what the master gave is written on the shapes, and none names a master. A call that names such a shape is otherwise refused in words, and a picture that \
             comes from a master is listed in skipped; page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            ungroup
        ),
        cmd!(
            "shape.add_to_group",
            "Add to Group",
            ["Home", "Arrange"],
            None,
            "group: whole number, the id of the group that takes the shapes; ids: array of whole numbers, the shapes to add. They are all in the same \
             list as the group (the page's drawing, or the members of the group that holds both). They become its front members in their drawing order \
             and draw where they did, and the group keeps its place and its frame is fitted to its members. An instance among them is given a local \
             copy of its master's geometry and holds its width, height and pin as formulas of the group. A container or a list takes what it holds along, at every depth. It refuses in words a group with LockGroup or \
             inside one, a container of a design, and a member of a locked container that stays on the page. It also refuses a shape or a member of the group \
             on a locked layer; page: whole number, optional. The id of the page (default: the first page holding the group and the shapes)",
            has_document,
            add_to_group
        ),
        cmd!(
            "shape.remove_from_group",
            "Remove from Group",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the members to take out of their groups: each goes one level up, just above the group it left, and draws where it did, \
             and the group's frame is fitted to the members left. A container or a list takes what it holds along, at every depth. A group that loses every member it has is deleted in the same undo step, as shape.ungroup takes \
             it away. Its own text, geometry and cells go, and a connector glued to it keeps a plain point where its end was. Its members stand in its place in \
             their order, and the answer's deleted lists it. A member of a group with LockGroup, or of a group inside one, is not taken out and is listed in the \
             answer's locked, with says, the words of why. A call of only such members is refused in words. It refuses in words a shape in no group and a member \
             of a container of a design. It also refuses a group \
             holding a shape on a locked layer; break_master: true or false, optional (default false). True takes a part out of a shape made from a master too, which breaks the link of the whole shape to it: neither the part nor the group left names a master. The call is otherwise refused in words; page: whole number, optional. The id of the page (default: the first page holding all the shapes)",
            has_document,
            remove_from_group
        ),
        cmd!(
            "shape.convert_to_group",
            "Convert to Group",
            ["Home", "Arrange"],
            None,
            "ids: array of whole numbers, the shapes to convert, one at least. Each SVG, EMF, WMF and StarView picture among them is replaced by one group of the shapes it draws, where the picture showed them. The group takes the \
             picture's place, layers, Shape Data, user and hyperlink rows, tooltip, text and locks, and what reached the picture (glue, formulas, containers, callouts, comments) reaches it. An object is converted by the picture of such a kind it shows, and goes with it, and notes says so. With no such picture among them, each plain shape becomes a group with no members of its own in place, keeping its id, name, place, cells, \
             geometry, text and style. A plain shape is no picture and no group, and a line drawn with a drawing tool among them stays one-dimensional. A connector is one too: it keeps its ends and its glue, and is still routed. A plain member of a group is converted where it stands in it. A part of a shape of a stencil is converted where it stands and keeps its link, as the whole shape keeps its master. A member that is part of a table, a data graphic or a container, or of a group locked against changes to its parts, is left as it is. It is listed in converted with its own id as \
             picture and group and 0 shapes. A whole shape made from a master is such a shape only with break_master, as converting it breaks its link to the master (it keeps what the master gave it). Any other shape that is no \
             such picture, one locked against deletion and one in a group locked against changes to its parts are left as they are, and a picture on a locked layer is passed over. Each is listed in skipped, and with nothing converted the call is refused in the words of the first. An SVG with content that has no editable form, a file its reader does not read and a picture that draws nothing refuse the whole call, and nothing \
             changes. What a metafile holds that shapes cannot show is counted in notes; break_master: true or false, optional (default false). True converts a whole shape made from a master and breaks its link to it. A part of such a shape needs it not; page: whole number, optional. The id of the page (default: the first page holding all the shapes). One undo step, Convert to Group. Answers {page, converted: [{picture, group, shapes}], skipped: [{id, says}], notes}",
            has_document,
            convert_to_group
        ),
    ]
}

/// Puts shapes into a group → `{page, group, added, ids}`: how many were added and their `ID`s, in drawing order.
fn add_to_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.add_to_group";
    let group = optional_whole(p, "group", ID)?.ok_or_else(|| bad(ID, "missing `group`, the id of the group"))?;
    let ids = required_ids(p, "ids", ID)?;
    let every: Vec<u32> = ids.iter().copied().chain([group]).collect();
    let page = target_page(s, p, &every, ID)?;
    // A group whose LockGroup is on, and a group inside one, take no member.
    let doc = s.document_or(ID)?;
    let (free, passed) = draw::protect::split_ungroup(doc, page, &[group]).map_err(|problem| problem.into_engine(ID))?;
    if free.is_empty() && !passed.is_empty() {
        return Err(crate::cmd::protect::refuse(ID, &passed, "changed"));
    }
    s.edit(ADD_TO_GROUP, |doc| {
        let added = draw::add_to_group(doc, page, group, &ids).map_err(|problem| problem.into_engine(ID))?;
        Ok(json!({ "page": page, "group": group, "added": added.len(), "ids": added }))
    })
}

/// Takes members out of their groups → `{page, removed, ids}`, with `locked` and `says` for the members a `LockGroup` kept.
fn remove_from_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.remove_from_group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let break_master = optional_bool(p, "break_master", ID)?.unwrap_or(false);
    // A member of a group whose LockGroup is on is passed over and listed, and a call of only such members is refused.
    let doc = s.document_or(ID)?;
    let (ids, passed) = draw::protect::split_members(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
    if ids.is_empty() && !passed.is_empty() {
        return Err(crate::cmd::protect::refuse(ID, &passed, "removed"));
    }
    let mut out = s.edit_if(REMOVE_FROM_GROUP, |doc| {
        if break_master {
            break_links(doc, page, &ids, TakeApart::RemoveFromGroup).map_err(|problem| problem.into_engine(ID))?;
        }
        let done = draw::remove_from_group(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        let changed = !done.ids.is_empty();
        let mut out = json!({ "page": page, "removed": done.ids.len(), "ids": done.ids });
        // The groups that went with their last members.
        if !done.groups.is_empty()
            && let Some(map) = out.as_object_mut()
        {
            map.insert("deleted".to_owned(), json!(done.groups));
        }
        Ok((out, changed))
    })?;
    crate::cmd::protect::note(&passed, "removed", &mut out);
    Ok(out)
}

/// Turns the SVG and metafile pictures among the shapes into groups of their shapes (`draw/group/convert_group.rs`) → `{page, converted: [{picture, group, shapes}], skipped:
/// [{id, says}], notes}`.
fn convert_to_group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.convert_to_group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let break_master = optional_bool(p, "break_master", ID)?.unwrap_or(false);
    let above = s.id_floor(page);
    let done = s.edit("Convert to Group", |doc| {
        draw::convert_group::convert_to_group(doc, page, &ids, above, break_master).map_err(|problem| problem.into_engine(ID))
    })?;
    s.note_id(page, done.highest);
    let converted: Vec<Value> = done.converted.iter().map(|c| json!({ "picture": c.picture, "group": c.group, "shapes": c.shapes })).collect();
    let skipped: Vec<Value> = done.skipped.iter().map(|(id, says)| json!({ "id": id, "says": says })).collect();
    Ok(json!({ "page": page, "converted": converted, "skipped": skipped, "notes": done.notes }))
}

/// Makes a group of the shapes → `{page, id, members}`: the new group's `ID`, and how many shapes it holds.
fn group(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.group";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    // Members of a group whose LockGroup is on are not grouped apart: that would take them out of it. The call is refused whole, a group being one act.
    if let Some(doc) = s.document()
        && let Some(refusal) = draw::protect::grouping_refusal(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?
    {
        return Err(refusal.into_engine(ID));
    }
    // The `ID` is above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    // Group breaks no link a person or a program is asked about: `break_master` is taken and changes nothing.
    optional_bool(p, "break_master", ID)?;
    // Every group is one step named "Group": the reference application's name for a group made of one member taken out of its group and for one shape,
    // and the same name for a group of several.
    let made = s.edit_named(
        undo_label::GROUP_SHAPES,
        |doc| draw::group_shapes(doc, page, &ids, above).map(|made| (made, true)).map_err(|problem| problem.into_engine(ID)),
        |_, made| made.out_of_group.then_some(undo_label::GROUP),
    )?;
    s.note_id(page, made.id);
    Ok(json!({ "page": page, "id": made.id, "members": made.members }))
}

/// Takes the groups apart, and the pictures that hold shapes → `{page, ungrouped, ids}`: how many groups and pictures were taken apart, and the `ID`s of the shapes they leave. With pictures, `skipped`
/// lists those left as they are and `notes` what their shapes do not show. When nothing was a group the call is no undo step.
fn ungroup(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.ungroup";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let break_master = optional_bool(p, "break_master", ID)?.unwrap_or(false);
    // A group whose LockGroup is on, and a group inside one, are not taken apart: passed over and listed, and a call of only such groups is refused. So are a callout, a list
    // and a part of a flowchart.
    let (ids, passed) = {
        let doc = s.document_or(ID)?;
        let (free, passed) = draw::split_apart(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        if free.is_empty() && !passed.is_empty() {
            return Err(crate::cmd::protect::refuse(ID, &passed, "ungrouped"));
        }
        (free, passed)
    };
    // Every Ungroup makes the step "Ungroup". A shape whose only members are its data graphic's takes nothing apart and still makes one step; one that holds members of
    // its own besides them is taken apart in a step of the same name, and so is a call that makes a group with no members a plain shape, takes a picture apart,
    // or a grouped shape of a stencil or a container.
    let (takes_nothing_apart, pictures) = {
        let doc = s.document_or(ID)?;
        let nothing = draw::ungroup_takes_nothing_apart(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?;
        (nothing, draw::convert_group::pictures_among(doc, page, &ids).map_err(|problem| problem.into_engine(ID))?)
    };
    let apart = Apart { page, ids, pictures, above: s.id_floor(page), break_master };
    let take = |doc: &mut Document| apart.take(doc).map(|(out, highest, changed)| ((out, highest), changed));
    let label = undo_label::UNGROUP;
    let (mut out, highest) = if takes_nothing_apart { s.edit_always(label, |doc| take(doc).map(|(out, _)| out))? } else { s.edit_if(label, take)? };
    s.note_id(page, highest);
    skip_locked_pictures(s, page, &passed, &mut out)?;
    crate::cmd::protect::note(&passed, "ungrouped", &mut out);
    Ok(out)
}

/// Lists in `skipped` the pictures among the shapes a group lock kept, as the other pictures left as they are.
fn skip_locked_pictures(s: &Session, page: u32, passed: &[draw::protect::Passed], out: &mut Value) -> Result<()> {
    const ID: &str = "shape.ungroup";
    let Some(map) = out.as_object_mut() else { return Ok(()) };
    let locked: Vec<u32> = passed.iter().map(|one| one.id).collect();
    let pictures = draw::convert_group::pictures_among(s.document_or(ID)?, page, &locked).map_err(|problem| problem.into_engine(ID))?;
    let skipped: Vec<Value> = passed
        .iter()
        .filter(|one| pictures.contains(&one.id))
        .filter_map(|one| Some(json!({ "id": one.id, "says": draw::protect::passed_words(std::slice::from_ref(one), "ungrouped")? })))
        .collect();
    if !skipped.is_empty()
        && let Some(rows) = map.entry("skipped").or_insert_with(|| json!([])).as_array_mut()
    {
        rows.extend(skipped);
    }
    Ok(())
}

/// Adds to the answer the pictures left as they are and what the shapes of the others do not show.
fn tell(out: &mut Value, made: &draw::convert_group::Outcome) {
    let Some(map) = out.as_object_mut() else { return };
    if !made.skipped.is_empty() {
        let skipped: Vec<Value> = made.skipped.iter().map(|(id, says)| json!({ "id": id, "says": says })).collect();
        map.insert("skipped".to_owned(), json!(skipped));
    }
    if !made.notes.is_empty() {
        map.insert("notes".to_owned(), json!(made.notes));
    }
}
