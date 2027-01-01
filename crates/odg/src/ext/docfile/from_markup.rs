//! Which data of the groups that have no key of their own is what the markup of the file gives them, so that no entry of the document file has to say it.

use std::collections::HashSet;

use diacraft_container::xml::El;
use diacraft_doc::{Document, Page, Resolver};

use super::groups_write::{face_says, usual_block::UsualBlock};
use super::{
    Elements, Gate, KEY, Sc, Steps, group_entries_of, groups_write, holds_a_frame_alone, is_group_entry, number_alone, own, page_nths,
    same_in_any_unit,
};
use crate::ext::units;
use crate::write::WriteError;

/// The `group` entries of a page's groups, by the `ID`s of the groups, and the groups with words on their faces.
type EntriesOfAPage = (Vec<(u32, El)>, HashSet<u32>);

/// The entries with no key of their own (`nth`) that `doc` makes for groups whose data is **what the file's markup gives them**: the drawing as it was read
/// (`base`) has the group on the page that is the model's, in the same element of the page ([`Elements`]), the entry `base` makes for it carries what this one does (its attributes but the key, `page`, `page-nth`,
/// `name` and `nth`, and its children), and no entry of the file as it is (`old`) has the group's name, the one it has now or had there, so none gave it data on the read. Such data is no data of DiaCraft's: the
/// graphic style of a group's `draw:style-name` and the glue points of its own `draw:glue-point`s, which are no frame and no standard `Connection` row ([`super::group_native`]). The reader
/// builds it again from the markup, so the group needs no entry, and [`super::tree`] leaves its entry out where it would refuse a new entry with no key: a save that rewrites the file for
/// something else (a window setting turned) is no refusal. A group whose data was changed in DiaCraft is none of these, and its entry is refused as before.
///
/// **What the face of a group says of its words is no data either** ([`face_says`]), whether the drawing or the file has the words: a read gives the group the margins that the style of the face says,
/// which a drawing that was only saved does not hold. When the words are deleted they are gone from the file and stay on the drawing's group: they are no data there either while they are what the group has
/// without them ([`UsualBlock`]). Nor is the unit of a length, for which no save is refused.
///
/// **No markup says a number**: each entry comes with whether the save gives the group its `ID`, which an entry of the number alone then holds ([`number_alone`]).
///
/// **Only `group` entries are looked at**: the item of a group's VSDX data, paired with the group's `ID` as its entry is, holds what no markup
/// says, and is never one of these, so a save never leaves it out.
pub(super) fn from_markup(
    doc: &Document,
    base: &Document,
    elements: &Elements<'_>,
    old: Option<&El>,
    steps: &mut Steps,
    gate: &mut Gate<'_>,
) -> Result<Vec<(El, bool)>, WriteError> {
    // The `group` entries of a page's groups, with the groups that have words on their faces: the items beside them are left alone.
    gate.worded.clear();
    let entries_of = |page: &Page, nth: u32, steps: &mut Steps, gate: &mut Gate<'_>| -> Result<EntriesOfAPage, WriteError> {
        let mut entries = group_entries_of(page, nth, steps, gate)?;
        entries.retain(|(_, entry)| is_group_entry(entry));
        Ok((entries, std::mem::take(&mut gate.worded)))
    };
    let mut out: Vec<(El, bool)> = Vec::new();
    // A drawing with no group has no entry to look at.
    if doc.pages.iter().all(|page| page.shapes.iter().all(|s| !own::is_drawn_group(s))) {
        return Ok(out);
    }
    let sc = Sc::empty();
    // The names the file's own entries are for: a group of such a name may have had its data from the file. An entry of a number, a frame or units alone gave none.
    let taken: HashSet<&str> = old.map_or_else(Default::default, |o| {
        let sc = sc.enter(o);
        let gives = |e: &&El| **e != number_alone(e) && !holds_a_frame_alone(e);
        o.elements().filter(|e| sc.enter(e).is(e, "group") && gives(e)).filter_map(|e| e.attr("name")).collect()
    });
    // The `ID` an entry holds is data only where both drawings ask for it: a group that nothing names is the file's under the number the reader gives it.
    let data = |e: &El, asked: bool| -> Vec<(String, String)> {
        e.attrs.iter().filter(|(k, _)| !KEY.contains(&k.as_str()) && k != units::ATTR && (asked || k != "id")).cloned().collect()
    };
    let (nths, base_nths) = (page_nths(doc), page_nths(base));
    let resolver = Resolver::new(doc);
    for (at, page) in doc.pages.iter().enumerate() {
        if !steps.take(1) {
            return Ok(out);
        }
        let Some((place, held, fresh)) = elements.page(at) else { continue };
        let Some(base_page) = base.pages.get(place) else { continue };
        let usual = UsualBlock::new(&resolver, page);
        let (made, worded) = entries_of(page, nths.get(at).copied().unwrap_or(1), steps, gate)?;
        if made.iter().all(|(_, entry)| entry.attr("nth").is_none()) {
            continue;
        }
        let (read, worded_there) = gate.of_base(|gate| entries_of(base_page, base_nths.get(place).copied().unwrap_or(1), steps, gate))?;
        let asked = groups_write::asked_ids(page, steps, gate);
        let asked_there = gate.of_base(|gate| groups_write::asked_ids(base_page, steps, gate));
        for (id, entry) in made {
            if entry.attr("nth").is_none() || entry.attr("name").is_some_and(|name| taken.contains(name)) {
                continue;
            }
            if !steps.take(1 + read.len() as u64) {
                return Ok(out);
            }
            // A group the model added has no element in the file, and is no group of it.
            let Some(element) = held.ordinal(id) else { continue };
            let mut is_the_markups = |r: &El, was: Option<&u32>| {
                let both = asked.contains(&id) && was.is_some_and(|was| asked_there.contains(was));
                let (on_a_face, had_one) = (worded.contains(&id), was.is_some_and(|was| worded_there.contains(was)));
                let r = face_says::without_a_lost_face(r, had_one && !on_a_face);
                let r = face_says::beside_the_model(&r, &entry, on_a_face);
                let now = face_says::without_the_usual(&entry, &r, (id, &usual), steps);
                data(&r, both) == data(&now, both) && (r.children == now.children || same_in_any_unit(&r.children, &now.children, steps))
            };
            let mut same_element = read.iter().filter(|(was, _)| fresh.ordinal(*was) == Some(element)).peekable();
            // (The markup of a group with no entry there gives it nothing.)
            let is_the_markups = match same_element.peek() {
                None => is_the_markups(&El { attrs: Vec::new(), children: Vec::new(), ..entry.clone() }, None),
                // (A group whose name was changed or taken away had its data from the entry of the name that the file has it under.)
                Some(_) => same_element.any(|(was, r)| r.attr("name").is_none_or(|name| !taken.contains(name)) && is_the_markups(r, Some(was))),
            };
            if is_the_markups {
                out.push((entry, gate.stamped.contains(&(page.id, id))));
            }
        }
    }
    Ok(out)
}
