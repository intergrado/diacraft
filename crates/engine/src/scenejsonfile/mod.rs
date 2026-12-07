//! Scene imports become new native drawings, with no retained source bytes or save baseline.
mod finish;
mod room;
pub(crate) mod words;
use crate::import::Imported;
use crate::{
    Session,
    error::{OpenProblem, Result, cannot_open},
    memory::Reservation,
};
use diacraft_doc::Document;
use diacraft_scenejson::{ErrorKind, ImportError, Limits, Read};
use std::{path::Path, sync::Arc};
pub(crate) enum Outcome {
    Done(Done),
    NotMine(Vec<u8>),
}
pub(crate) struct Done {
    pub imported: Imported,
    pub form: &'static str,
    pub pages: usize,
    pub bytes: usize,
}
fn limits(reserved: u64, input: usize) -> Limits {
    Limits {
        max_live_bytes: reserved.saturating_sub(u64::try_from(input).unwrap_or(u64::MAX)).min(Limits::default().max_live_bytes),
        ..Default::default()
    }
}
fn problem(e: &ImportError) -> OpenProblem {
    match e.kind {
        ErrorKind::OutOfMemory => OpenProblem::OutOfMemory,
        ErrorKind::TooLarge | ErrorKind::TooComplex => OpenProblem::TooBig,
        ErrorKind::NotMine | ErrorKind::UnsupportedVersion => OpenProblem::NotAPackage,
        _ => OpenProblem::Damaged,
    }
}
fn read(bytes: &[u8], name: &str, reserved: u64) -> std::result::Result<Option<(Document, Imported, &'static str)>, ImportError> {
    if diacraft_scenejson::sniff(bytes).is_none() {
        return Ok(None);
    }
    let Read { mut doc, mut report } = diacraft_scenejson::read(bytes, &limits(reserved, bytes.len()))?;
    let available = reserved.saturating_sub(u64::try_from(bytes.len()).unwrap_or(u64::MAX));
    finish::finish(&mut doc, &mut report, available)?;
    let file_name = Path::new(name).file_name().and_then(|s| s.to_str()).unwrap_or_default();
    let stem = Path::new(file_name).file_stem().and_then(|s| s.to_str()).unwrap_or(file_name);
    if !stem.is_empty() {
        doc.title = Arc::from(crate::shown(stem, 128));
    }
    let imported = words::from_report(file_name, &report);
    let form = match report.form {
        diacraft_scenejson::Form::Scene => "scene",
        diacraft_scenejson::Form::Clipboard => "clipboard",
    };
    Ok(Some((doc, imported, form)))
}
pub(crate) fn open(s: &mut Session, cmd: &str, path: &str, bytes: Vec<u8>, reservation: &Reservation) -> Result<Outcome> {
    let size = bytes.len();
    // Input remains live through finish; its bytes stay subtracted from the same allowance.
    let Some((doc, imported, form)) = read(&bytes, path, reservation.bytes()).map_err(|e| cannot_open(cmd, problem(&e), e.to_string()))? else {
        return Ok(Outcome::NotMine(bytes));
    };
    drop(bytes);
    let pages = doc.pages.len();
    s.replace_document(cmd, doc)?;
    Ok(Outcome::Done(Done { imported, form, pages, bytes: size }))
}
/// Read a scene for unattended conversion, within the existing process reservation.
/// Returns `None` for another format, and sanitized refusal words for a recognized scene.
pub fn read_unattended(bytes: &[u8], name: &str) -> std::result::Result<Option<(Document, Imported)>, String> {
    let reservation = crate::memory::reserve_read();
    read(bytes, name, reservation.bytes()).map(|v| v.map(|(d, i, _)| (d, i))).map_err(|e| e.to_string())
}
