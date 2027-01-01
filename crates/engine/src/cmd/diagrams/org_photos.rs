//! Pictures for a whole chart from one folder: `orgchart.pictures_from_folder` (`docs/commands/diagrams.md` "Pictures from a folder"). Each position takes the
//! picture of the file that bears its name, in one undo step, and the answer says who has none. The files are read by [`photo_folder`], which a program may run beside the session.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::{Value, json};

use super::orgchart::{has_org_chart, target_page};
use crate::Session;
use crate::cmd::{CommandSpec, ReadHalf, required_text};
use crate::draw;
use crate::draw::pictures::{Format, MediaIndex};
use crate::draw::relayout::org::{self, Position};
use crate::draw::relayout::{org_group, org_picture};
use crate::error::{Result, bad, failed, shown};
use crate::import::photo_folder::{self, Photo, Photos, Unlisted};
use crate::undo_label;

const ID: &str = "orgchart.pictures_from_folder";

/// The most names that a list of the answer gives.
const LISTED: usize = 50;

/// What a call asks: the folder, the page, and the names of the page's positions as they are written ([`photo_folder::spelling`]).
pub(in crate::cmd) struct Asked {
    pub folder: String,
    pub page: u32,
    pub names: HashSet<String>,
}

/// A position of the page that has a name.
struct Named {
    position: Position,
    name: String,
    /// The name as it is written ([`photo_folder::spelling`]): what a file is looked up by.
    spelled: String,
}

/// What putting the pictures on did.
#[derive(Default)]
struct Done {
    /// The positions of the page.
    positions: usize,
    /// The positions that took a picture.
    given: usize,
    /// Those of them whose frame has no size, so that the picture is kept and not drawn.
    held: usize,
    /// The files whose picture was put on a position.
    files: HashSet<String>,
    /// The names of the positions of the page, as they are matched.
    keys: HashSet<String>,
    /// The names of the people that have no picture from the folder.
    without_picture: Vec<String>,
    /// The positions that could not take their picture, with the reason.
    refused: Vec<(u32, String)>,
}

pub(in crate::cmd) fn spec() -> CommandSpec {
    cmd!(
        "orgchart.pictures_from_folder",
        "Multiple Pictures",
        ["Org Chart", "Picture"],
        None,
        "folder: text, the folder that holds the pictures, each file named after a person as the chart names them (`Jane Doe.jpg`); page: whole number, optional, the id of the page, default the first page with a position",
        has_org_chart,
        pictures_from_folder
    )
}

/// What the call asks, or its refusal: what a program learns before a file is read.
pub(in crate::cmd) fn asked(s: &Session, p: &Value) -> Result<Asked> {
    let folder = required_text(p, "folder", ID)?;
    if folder.is_empty() {
        return Err(bad(ID, "`folder` must name the folder that holds the pictures"));
    }
    let page = target_page(s, p, None, ID)?;
    let doc = s.document_or(ID)?;
    let (_, named) = named(doc, page)?;
    let names = named.into_iter().map(|one| one.spelled).collect();
    Ok(Asked { folder: folder.to_owned(), page, names })
}

/// Reads the pictures that `names` want from `folder`: the half of the command that may run beside the session.
pub(in crate::cmd) fn read_folder(folder: &str, names: &HashSet<String>) -> Result<Photos> {
    match photo_folder::list(Path::new(folder)) {
        Ok(listing) => Ok(photo_folder::read(listing, names)),
        Err(Unlisted::Asked(words)) => Err(bad(ID, words)),
        Err(Unlisted::Failed(words)) => Err(failed(ID, words)),
    }
}

fn pictures_from_folder(s: &mut Session, p: &Value) -> Result<Value> {
    let asked = asked(s, p)?;
    let photos = match s.data_files_mut().take_held(ID, p) {
        Some(ReadHalf::Photos(read)) => read?,
        _ => read_folder(&asked.folder, &asked.names)?,
    };
    s.edit_if(undo_label::INSERT_PICTURE, |doc| {
        let done = put_all(doc, asked.page, &photos)?;
        let changed = done.given > 0;
        Ok((answer(asked.page, &photos, &done), changed))
    })
}

/// How many positions page `page` has, and those that have a name, in the order the page holds them.
fn named(doc: &Document, page: u32) -> Result<(usize, Vec<Named>)> {
    let positions = org::positions(doc, page).map_err(|p| p.into_engine(ID))?;
    let count = positions.len();
    let of = |position: Position| {
        let name = org_group::data_text(doc, &position.at, "Name")?;
        let spelled = photo_folder::spelling(&name);
        (!spelled.is_empty()).then_some(Named { position, name, spelled })
    };
    Ok((count, positions.into_iter().filter_map(of).collect()))
}

/// Puts the pictures of `photos` on the positions of page `page` that bear their names. A position that cannot take its own stays as it is, with its reason, and the rest go on.
fn put_all(doc: &mut Document, page: u32, photos: &Photos) -> Result<Done> {
    let (positions, named) = named(doc, page)?;
    let mut done = Done { positions, ..Done::default() };
    let locked = locked_positions(doc, page, &named, photos)?;
    let mut index = MediaIndex::of(doc).map_err(|p| p.into_engine(ID))?;
    for Named { position, name, spelled } in named {
        let put = photos.found.get(&spelled).map(|photo| {
            let put = match locked.get(&position.id) {
                Some(why) => Err(why.clone()),
                None => put_one(doc, page, position.id, photo, &mut index),
            };
            (photo, put)
        });
        match put {
            Some((photo, Ok(held))) => {
                done.given += 1;
                done.held += usize::from(held);
                done.files.insert(photo.file.clone());
            }
            Some((_, Err(why))) => {
                done.refused.push((position.id, why));
                done.without_picture.push(name);
            }
            None => done.without_picture.push(name),
        }
        done.keys.insert(photo_folder::key(&spelled));
    }
    Ok(done)
}

/// Why each position that would take a picture cannot, when it or its frame is on a locked layer (the registry asks about the shapes a call names, and this call names none).
fn locked_positions(doc: &Document, page: u32, named: &[Named], photos: &Photos) -> Result<HashMap<u32, String>> {
    let mut owners: HashMap<u32, u32> = HashMap::new();
    let mut ids = Vec::new();
    for Named { position, spelled, .. } in named {
        if photos.found.contains_key(spelled) {
            let frame = org_group::parts(doc, &position.at).frame().map(|member| member.id);
            for id in [Some(position.id), frame].into_iter().flatten() {
                owners.insert(id, position.id);
                ids.push(id);
            }
        }
    }
    let found = draw::layers::locked_of(doc, page, &ids, ids.len()).map_err(|p| p.into_engine(ID))?;
    let mut out = HashMap::new();
    for (id, layer) in found {
        if let Some(&position) = owners.get(&id) {
            out.entry(position).or_insert_with(|| draw::layers::locked_words(id, &layer));
        }
    }
    Ok(out)
}

/// Puts `photo` on position `id`. → whether its frame has no size. A position that fails is left as it was, and `Err` says why.
fn put_one(doc: &mut Document, page: u32, id: u32, photo: &Photo, index: &mut MediaIndex) -> std::result::Result<bool, String> {
    let position = org_picture::framed_position(doc, page, id).map_err(|p| p.message)?;
    let replaced = org_picture::picture_of(doc, &position.at);
    let (media, _) = index.media_for(&photo.info, Arc::clone(&photo.bytes), replaced.as_ref()).map_err(|p| p.message)?;
    let before = doc.clone();
    match org_picture::set_media(doc, page, &position.at, &photo.info, Arc::clone(&media)) {
        Ok(held) => {
            index.record(&media, replaced.as_ref());
            Ok(held)
        }
        Err(problem) => {
            *doc = before;
            Err(problem.message)
        }
    }
}

/// The answer of the call.
fn answer(page: u32, photos: &Photos, done: &Done) -> Value {
    let without_position = photos.listed.iter().filter(|(_, key)| !done.keys.contains(key)).map(|(file, _)| json!(shown(file))).collect();
    let files: Vec<Value> = photos.passed_over.iter().map(|one| json!({"file": shown(&one.what), "why": one.why})).collect();
    let positions: Vec<Value> = done.refused.iter().map(|(id, why)| json!({"id": id, "why": why})).collect();
    let (file_count, position_count) = (files.len(), positions.len());
    let mut passed_over: Vec<Value> = files.into_iter().chain(positions).collect();
    let passed_count = passed_over.len();
    passed_over.truncate(LISTED);
    let notes = notes(photos, done);
    json!({
        "page": page,
        "positions": done.positions,
        "given": done.given,
        "held": done.held,
        "files": done.files.len(),
        "without_picture": capped(done.without_picture.iter().map(|name| json!(shown(name))).collect()),
        "without_position": capped(without_position),
        "passed_over": {"count": passed_count, "files": file_count, "positions": position_count, "first": passed_over},
        "notes": notes,
    })
}

fn capped(mut all: Vec<Value>) -> Value {
    let count = all.len();
    all.truncate(LISTED);
    json!({"count": count, "first": all})
}

fn notes(photos: &Photos, done: &Done) -> Vec<String> {
    let mut notes = Vec::new();
    if done.held > 0 {
        notes.push(crate::counted!(
            done.held,
            "{n} picture is kept and not drawn: its position's picture frame has no size, as the Vacancy's",
            "{n} pictures are kept and not drawn: their positions' picture frames have no size, as the Vacancy's"
        ));
    }
    if photos.not_used > 0 {
        notes.push(crate::counted!(
            photos.not_used,
            "{n} file was not used: another file of the same name was",
            "{n} files were not used: other files of the same names were"
        ));
    }
    if photos.not_read > 0 {
        notes.push(crate::said!("the call stopped reading at its limit, and the files it did not read are among those passed over").to_owned());
    }
    let undrawn = |format: Format| {
        let mut put = photos.found.values().filter(|photo| photo.info.format == format && done.files.contains(&photo.file));
        put.any(|photo| !format.drawn(&photo.bytes))
    };
    notes.extend([Format::Tiff, Format::Bmp].into_iter().filter(|&format| undrawn(format)).map(|format| format.undrawn_note().to_owned()));
    notes
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/diagrams/org_photos/tests.rs"]
mod tests;
