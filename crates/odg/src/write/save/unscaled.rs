//! A save in the lengths of the drawing: what no element of the file can say is taken out of the drawing first.

use std::sync::Arc;

use diacraft_doc::Document;

use super::left_out;
use super::thin_read::for_one_save;
use crate::Form;
use crate::index::OriginalPackage;
use crate::write::{SaveNote, WriteError, WriteOptions, WriteWork, Written, write_taken};

/// [`crate::write_with`] in the lengths of the drawing, in the file saved into and in the file made ([`crate::write::write_counted`] puts them on paper), adding what the save cost to `work`.
pub(crate) fn write_unscaled(
    doc: &Document,
    original: Option<&OriginalPackage<'_>>,
    options: &WriteOptions,
    work: &mut WriteWork,
) -> Result<Written, WriteError> {
    // **The shapes of the file for members that a group leaves to its master are put back** (item 5): the file has an element for each, and the drawing no shape.
    let (whole, from_master) = crate::members::from_master::put_back(doc, original.map(|original| original.index), &options.from_master);
    work.from_master = from_master;
    let doc = whole.as_ref().unwrap_or(doc);
    // **A deleted-member marker is given no element**: the markers are taken out before anything is made of the drawing, and ride in DiaCraft's data.
    let split = crate::members::delmarkers::take(doc);
    let (doc, markers) = match &split {
        Some((doc, markers)) => (doc, Arc::new(markers.clone())),
        None => (doc, Arc::default()),
    };
    work.del_markers = Arc::clone(&markers);
    // **A flat drawing has no place for the frame of a group with nothing in it**: such a group is left out, and the save says so.
    let flat = original.is_some_and(|original| Form::of(original.bytes) == Form::Flat) || options.form == Some(Form::Flat);
    let without = if flat { left_out::without_empty(doc) } else { None };
    let doc = without.as_ref().map_or(doc, |(doc, _)| doc);
    // **The groups are written under the names the file has for them**, and their entries say the names they were given.
    let (renamed, given) = crate::members::given::take(doc, original.map(|original| original.index), &options.group_drawn);
    work.given = Arc::new(given);
    let doc = renamed.as_ref().unwrap_or(doc);
    // **A connection that no element says as the drawing has it is taken out too**: the drawing written holds the rows an element says, in the reader's form.
    let split = crate::ext::connects::take_counted(doc, work);
    let doc = split.as_ref().map_or(doc, |(doc, _)| doc);
    (work.kept_glue, work.base_kept_glue, work.flat) = (split.as_ref().map(|(_, glue)| Arc::clone(glue)).unwrap_or_default(), None, false);
    let mut written = for_one_save(work, |work| write_taken(doc, original, options, work))?;
    // A shape that holds markers and whose element is no `draw:g` is a group with no member left: a later save needs to know it.
    written.index.note_once_groups(markers.holders());
    written.notes.extend(crate::ext::connects::notes(doc, work));
    written.notes.extend(without.filter(|_| written.edited).map(|(_, groups)| SaveNote::EmptyGroupsLeftOut { groups }));
    Ok(written)
}
