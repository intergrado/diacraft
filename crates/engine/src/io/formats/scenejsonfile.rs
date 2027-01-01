//! Scene imports become new native drawings, with no retained source bytes or save baseline.
mod finish;
mod room;
pub(crate) mod words;

// What the open of a scene was: the same as the open of a draw.io file, whose types these are.
pub(crate) use crate::drawiofile::{Done, Outcome};
use crate::import::Imported;
use crate::{
    HeldMemory, Session,
    error::{OpenProblem, Result, cannot_open},
    memory::Reservation,
};
use diacraft_doc::Document;
use diacraft_scenejson::{ErrorKind, ImportError, Limits, Read, picture};
use std::{path::Path, sync::Arc};

/// The class of the refusal of a picture whose scene is damaged, which the refusal's words hold in brackets.
pub const PICTURE_DAMAGED: &str = picture::DAMAGED;

/// What a person is told of a PNG that holds no scene and no draw.io diagram.
pub const ONLY_A_PICTURE: &str =
    crate::said!("This picture holds no scene or diagram to open. To use it, open or make a drawing and choose Insert > Pictures.");

fn limits(reserved: u64, input: usize) -> Limits {
    Limits {
        max_live_bytes: reserved.saturating_sub(u64::try_from(input).unwrap_or(u64::MAX)).min(Limits::default().max_live_bytes),
        ..Default::default()
    }
}
/// The kind of trouble a refusal of the reader is, for a read made beside `held` bytes that the process holds: a refusal for memory when something is held is that there is not enough
/// memory beside it (the file may open when nothing else is open), and not that the file is too big.
fn problem(e: &ImportError, held: &HeldMemory) -> OpenProblem {
    if e.kind == ErrorKind::OutOfMemory && held.total() > 0 {
        return OpenProblem::OutOfMemory;
    }
    match e.kind {
        ErrorKind::OutOfMemory | ErrorKind::TooLarge | ErrorKind::TooComplex => OpenProblem::TooBig,
        ErrorKind::NotMine => OpenProblem::NotAPackage,
        _ => OpenProblem::Damaged,
    }
}
/// What a person is told when the file is not a scene the reader opens: the reader's own words first, which hold the class, numbers and escaped names and no content, and for a read
/// refused for memory beside what is held, what is held and what to do ([`crate::nativefile::open::memory_beside`]).
fn refused(e: &ImportError, held: &HeldMemory, reads: u64) -> String {
    if e.kind == ErrorKind::OutOfMemory && held.total() > 0 {
        return crate::nativefile::open::memory_beside(e.class, &e.words, held, reads);
    }
    match e.kind {
        // The reader's words are a sentence of their own: a JSON document that is no scene envelope.
        ErrorKind::NotMine => crate::shown(&format!("{} ({})", e.words, e.class), 400),
        ErrorKind::OutOfMemory | ErrorKind::TooLarge | ErrorKind::TooComplex => {
            crate::shown(&format!("this file is too big to open safely ({}): {}", e.class, e.words), 400)
        }
        _ => crate::shown(&format!("this file is damaged ({}): {}", e.class, e.words), 400),
    }
}

/// Whether `bytes` are a scene, or a picture that may carry one, which [`read`] looks for: the first bytes say so.
pub(crate) fn recognises(bytes: &[u8]) -> bool {
    is_picture(bytes) || diacraft_scenejson::sniff(bytes).is_some()
}

/// Whether `bytes` are a PNG or an SVG, as the draw.io reader tells its own.
fn is_picture(bytes: &[u8]) -> bool {
    use diacraft_mxfile::Kind;
    matches!(diacraft_mxfile::sniff(bytes), Some(Kind::Png | Kind::Svg))
}

/// Whether `bytes` are a PNG.
pub fn is_png(bytes: &[u8]) -> bool {
    diacraft_mxfile::sniff(bytes) == Some(diacraft_mxfile::Kind::Png)
}

/// Reads a scene, or the scene inside a picture. `None` for another format, and for a picture without a scene.
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<Option<(Document, Imported, &'static str)>, ImportError> {
    let within = limits(reserved, bytes.len());
    if !is_picture(bytes) {
        return read_within(bytes, name, &within, reserved);
    }
    let Some(picture) = picture::find(bytes) else { return Ok(None) };
    let scene = picture.decode(&within)?;
    // The picture stays in memory beside its scene.
    let room = reserved.saturating_sub((bytes.len() + scene.capacity() - scene.len()) as u64);
    let read = read_within(&scene, name, &limits(room, scene.len()), room).map_err(in_picture)?;
    let (doc, mut imported, _) = read.ok_or_else(picture::damaged)?;
    words::say_from_picture(&mut imported);
    Ok(Some((doc, imported, picture.form())))
}

/// The refusal of a scene read out of a picture: one that is damaged says that the scene is, and not the picture.
fn in_picture(e: ImportError) -> ImportError {
    if problem(&e, &HeldMemory::default()) == OpenProblem::Damaged { picture::damaged() } else { e }
}

fn read_within(
    bytes: &[u8],
    name: &str,
    limits: &Limits,
    reserved: u64,
) -> std::result::Result<Option<(Document, Imported, &'static str)>, ImportError> {
    if diacraft_scenejson::sniff(bytes).is_none() {
        return Ok(None);
    }
    let Read { mut doc, mut report } = diacraft_scenejson::read(bytes, limits)?;
    crate::drawiofile::show_in(&mut doc, &[], crate::template::system_units());
    let available = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    crate::draw::give_letter_languages(&mut doc, |_, _| true);
    finish::finish(&mut doc, &mut report, available)?;
    let file_name = Path::new(name).file_name().and_then(|s| s.to_str()).unwrap_or_default();
    let stem = Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or(file_name);
    // A picture with its scene is called `plan.excalidraw.png`.
    let stem = stem.strip_suffix(".excalidraw").unwrap_or(stem);
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, 128));
    }
    let mut imported = words::from_report(file_name, &report);
    crate::import::note_no_visible_pixels(&mut imported, &doc);
    let form = match report.form {
        diacraft_scenejson::Form::Scene => "scene",
        diacraft_scenejson::Form::Clipboard => "clipboard",
    };
    Ok(Some((doc, imported, form)))
}
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Outcome> {
    let size = bytes.len();
    let held = crate::nativefile::open::held_by(s, reservation);
    // Input remains live through finish; its bytes stay subtracted from the same allowance.
    let read =
        read(&bytes, path, reservation.bytes()).map_err(|e| cannot_open(cmd, problem(&e, &held), refused(&e, &held, reservation.beside_reads())));
    let Some((doc, imported, form)) = read? else {
        return Ok(Outcome::NotMine(bytes));
    };
    drop(bytes);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Outcome::Done(Done { imported, form, pages, bytes: size, diagram: None }))
}
/// Read a scene to be pasted into the drawing that is open, within `reserved` bytes and no more elements than a copy holds shapes. `None` for another format.
pub(crate) fn read_pasted(bytes: &[u8], reserved: u64) -> std::result::Result<Option<(Document, Imported)>, ImportError> {
    let within = limits(reserved, bytes.len());
    let limits = Limits { max_elements: within.max_elements.min(crate::draw::MAX_COPY_SHAPES), ..within };
    read_within(bytes, "", &limits, reserved).map(|v| v.map(|(d, i, _)| (d, i)))
}
/// Read a scene for unattended conversion, within the existing process reservation.
/// Returns `None` for another format or a picture without a scene, and sanitized refusal words for a recognized scene.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    if !recognises(bytes) {
        return Ok(None);
    }
    let reservation = crate::memory::reserve_read();
    read(bytes, name, reservation.bytes()).map(|v| v.map(|(d, i, _)| (d, i))).map_err(|e| refused(&e, &HeldMemory::default(), 0))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/formats/scenejsonfile/tests.rs"]
mod tests;
