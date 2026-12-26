//! A save into a drawing's own file follows the drawing for what a command took out of it by hand ([`diacraft_doc::package::TakenOut`]): an entry or a fill's picture that the drawing holds again,
//! after an undo, is written into the package that lacks it, and one the drawing no longer holds is taken out of the package that has it. No shape names these, so nothing else asks for them.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{DefFamily, Definition, Document, Format, Part};

use super::super::WriteError;
use super::super::markup::kept::element_text;
use super::objects::structural;
use crate::package::Opened;
use crate::unshown::{named_entries, names_of};

/// The words of the refusal of an entry that came back under a name another entry has taken since.
const TAKEN: &str =
    "an object or a picture that came back while the file has another of its name (save the drawing as a .diacraft drawing, which holds both)";

/// What the save does to the package for the things a command took out by hand.
#[derive(Debug, Default)]
pub(crate) struct Followed {
    /// The entries to leave out.
    pub remove: Vec<String>,
    /// The entries to put in, with their bytes and the media types of their manifest rows.
    pub add: Vec<(String, Arc<[u8]>, String)>,
    /// The manifest rows of the folders to put in, each with its media type.
    pub rows_new: Vec<(String, String)>,
    /// The manifest rows to take out, those of a folder left empty among them.
    pub rows_gone: Vec<String>,
    /// The `draw:name` of each fill-picture definition to take out of `office:styles`.
    pub fills_gone: Vec<String>,
    /// The elements of the fill-picture definitions to put into `office:styles`.
    pub fills_new: Vec<String>,
}

impl Followed {
    pub(crate) fn any(&self) -> bool {
        !(self.remove.is_empty() && self.add.is_empty() && self.fills_gone.is_empty() && self.fills_new.is_empty())
    }
}

/// What of the things a command took out of `doc` is to be done to the file that `opened` is and that `baseline` was read from.
pub(crate) fn plan(doc: &Document, baseline: &Document, opened: &Opened<'_>) -> Result<Followed, WriteError> {
    let taken = doc.named_leads.taken_out();
    let mut out = Followed::default();
    for part in &taken.entries {
        follow_entry(part, (doc, baseline, opened), &mut out)?;
    }
    for definition in &taken.fills {
        follow_fill(definition, (doc, baseline, opened), &mut out)?;
    }
    rows_of_folders(doc, &mut out);
    Ok(out)
}

fn holds(doc: &Document, part: &Part) -> bool {
    doc.parts.iter().any(|held| held.format == Format::Odf && held.name == part.name && held.bytes == part.bytes)
}

fn follow_entry(part: &Part, (doc, baseline, opened): (&Document, &Document, &Opened<'_>), out: &mut Followed) -> Result<(), WriteError> {
    // A folder's own entry says nothing: the entries under it make the folder.
    if part.name.ends_with('/') {
        return Ok(());
    }
    let name = part.name.to_string();
    if !holds(doc, part) {
        if holds(baseline, part) {
            out.remove.push(name);
        }
    } else if !holds(baseline, part) {
        if opened.archive.position(&name).is_some() {
            return Err(WriteError::Unsupported(TAKEN));
        }
        out.add.push((name, Arc::clone(&part.bytes), part.media_type.to_string()));
    }
    Ok(())
}

fn fill_of<'d>(doc: &'d Document, definition: &Definition) -> Option<&'d Definition> {
    let all = doc.ext.get().into_iter().flat_map(|data| data.odf.definitions.iter());
    all.filter(|held| held.family == DefFamily::FillImage).find(|held| held.name == definition.name)
}

fn follow_fill(definition: &Definition, (doc, baseline, opened): (&Document, &Document, &Opened<'_>), out: &mut Followed) -> Result<(), WriteError> {
    // The names an `href` of the definition says, but none that makes the package.
    let names: Vec<String> = names_of(definition).into_iter().filter(|name| !structural(name)).collect();
    let held_as = names.iter().find(|name| opened.archive.position(name).is_some());
    match (fill_of(doc, definition), fill_of(baseline, definition)) {
        (None, Some(held)) if held.bytes == definition.bytes => {
            out.fills_gone.push(definition.name.to_string());
            // The picture goes too when nothing else of the drawing names its entry; a drawing that cannot be walked keeps it.
            if let Some(entry) = held_as
                && named_entries(doc).is_some_and(|named| !names.iter().any(|name| named.contains(name)))
            {
                out.remove.push(entry.clone());
            }
        }
        (Some(_), None) => {
            let Some(text) = element_text(&definition.element, &[]) else {
                return Err(WriteError::Unsupported("a fill picture that XML cannot hold"));
            };
            out.fills_new.push(text);
            if let (None, Some(entry), Some(bytes)) = (held_as, names.first(), definition.bytes.as_ref()) {
                let media = crate::package::picturetype::picture_kind(bytes).map_or_else(|| crate::write::media_for(entry), |kind| kind.media);
                out.add.push((entry.clone(), Arc::clone(bytes), media.to_owned()));
            }
        }
        _ => {}
    }
    Ok(())
}

/// Adds the rows of each folder that no entry of the drawing is left in.
fn rows_of_folders(doc: &Document, out: &mut Followed) {
    let folders: HashSet<String> = out.remove.iter().filter_map(|name| name.split_once('/').map(|(folder, _)| folder.to_owned())).collect();
    let left = |folder: &str| {
        doc.parts
            .iter()
            .any(|part| part.format == Format::Odf && part.name.strip_prefix(folder).is_some_and(|rest| rest.len() > 1 && rest.starts_with('/')))
    };
    out.rows_gone = out.remove.clone();
    for folder in folders.into_iter().filter(|folder| folder != "Pictures" && folder != "ObjectReplacements" && !left(folder)) {
        out.rows_gone.push(format!("{folder}/"));
        out.rows_gone.push(folder);
    }
}
