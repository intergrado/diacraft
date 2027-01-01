//! The pattern masters a format names: built-in ones, the drawing's own, and those of an open stencil file, which come into the drawing in the step that formats.

use std::sync::Arc;

use diacraft_doc::Document;
use serde_json::Value;

use crate::Session;
use crate::cmd::masters::named;
use crate::cmd::optional_text;
use crate::error::{Result, bad, failed, shown};
use crate::formatting::{PatternMaster, ShapeFormat};
use crate::session::DocId;
use crate::stencil::{MasterEntry, OpenedStencil, Pattern, bring_master, document_stencil, find_master};

/// The keys that name a master, each with the kind of pattern it takes.
const KEYS: [(&str, &str); 4] =
    [("fill_pattern_master", "fill"), ("line_pattern_master", "line"), ("begin_arrow_master", "line_end"), ("end_arrow_master", "line_end")];

/// The masters of an open stencil file that a format names, until they are in the drawing.
#[derive(Default)]
pub(in crate::cmd) struct ComingPatterns {
    stencil: Option<Arc<OpenedStencil>>,
    /// Each with the place of its key in [`KEYS`].
    masters: Vec<(usize, MasterEntry)>,
}

impl ComingPatterns {
    /// Puts the masters that `p` names into `format`. `pattern_stencil` says where they are: left out they are built-in masters, `document` is the drawing, and any other id an open stencil
    /// file. A master that is not there, or that is another kind of pattern, is refused in words before anything changes.
    pub(super) fn read(s: &mut Session, p: &Value, format: &mut ShapeFormat, cmd: &str) -> Result<ComingPatterns> {
        let mut coming = ComingPatterns::default();
        let place = optional_text(p, "pattern_stencil", cmd)?;
        for (at, (key, kind)) in KEYS.into_iter().enumerate() {
            let Some(given) = p.get(key).filter(|v| !v.is_null()) else { continue };
            // The id of a master of a drawing or a file may be given as the whole number it is.
            let number = given.as_u64().filter(|_| place.is_some()).map(|id| id.to_string());
            let text = number.or_else(|| given.as_str().map(str::to_owned));
            let text = text.ok_or_else(|| bad(cmd, format!("`{key}` must be the id or the name of a {kind} pattern master (see stencil.list)")))?;
            let found = match place {
                None => built_in(&text, (key, kind), cmd)?,
                Some(document_stencil::ID) => held(s, &text, (key, kind), cmd)?,
                Some(id) => {
                    let (stencil, entry) = of_file(s, id, &text, (key, kind), cmd)?;
                    coming.stencil = Some(stencil);
                    coming.masters.push((at, entry));
                    PatternMaster::Coming
                }
            };
            put(format, at, found);
        }
        Ok(coming)
    }

    /// `format` with the masters of the stencil file in `doc`: each is the drawing's own where it holds it, as a drop finds it.
    pub(super) fn bring(&self, doc: &mut Document, format: &ShapeFormat, cmd: &str) -> Result<ShapeFormat> {
        let mut format = format.clone();
        let Some(stencil) = &self.stencil else { return Ok(format) };
        for (at, entry) in &self.masters {
            let refused = |why: String| failed(cmd, format!("the pattern {} cannot be used: {why}", shown(&entry.name)));
            let (from, position) = stencil.source(entry).map_err(refused)?;
            let brought = bring_master(doc, &from, position, stencil.identity(entry)).map_err(|why| refused(why.to_string()))?;
            put(&mut format, *at, PatternMaster::Held(brought.id));
        }
        Ok(format)
    }
}

/// Puts `master` where the key at `at` of [`KEYS`] says.
fn put(format: &mut ShapeFormat, at: usize, master: PatternMaster) {
    let slot = match at {
        0 => &mut format.fill_pattern_master,
        1 => &mut format.line_pattern_master,
        2 => &mut format.begin_arrow_master,
        _ => &mut format.end_arrow_master,
    };
    *slot = Some(master);
}

fn is_of(pattern: Option<Pattern>, kind: &str) -> bool {
    pattern.is_some_and(|pattern| pattern.word() == kind)
}

/// The built-in master `text` names, which its family declares as a `kind` pattern.
fn built_in(text: &str, (key, kind): (&str, &str), cmd: &str) -> Result<PatternMaster> {
    // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
    let spec = find_master(text).ok_or_else(|| bad(cmd, format!("`{key}`: no built-in master `{}` (see stencil.list)", shown(text))))?;
    if is_of(spec.pattern(), kind) {
        return Ok(PatternMaster::BuiltIn(spec.id.to_owned()));
    }
    Err(bad(cmd, format!("`{key}`: `{}` is no {kind} pattern master (see stencil.list, whose pattern masters say so)", shown(text))))
}

/// The master of the drawing that `text` names.
fn held(s: &Session, text: &str, (key, kind): (&str, &str), cmd: &str) -> Result<PatternMaster> {
    let doc = s.document_or(cmd)?;
    // The drawing's masters are not in the document of a master window.
    if s.active_document() != &DocId::Drawing {
        return Err(failed(cmd, "A pattern of the drawing cannot be used in the window of a master."));
    }
    let entry = document_stencil::opened(doc).find(text).cloned();
    let entry = entry.ok_or_else(|| bad(cmd, format!("`{key}`: no master `{}` in the drawing (see pattern.list)", shown(text))))?;
    if is_of(entry.pattern, kind) {
        return Ok(PatternMaster::Held(entry.id));
    }
    let name = doc.master(entry.id).map_or_else(|| shown(text), |master| named(master));
    // i18n: kind = fill | line | line_end
    Err(bad(cmd, format!("`{key}`: {name} is no {kind} pattern (see pattern.list)")))
}

/// The master of the open stencil file `id` that `text` names.
fn of_file(s: &mut Session, id: &str, text: &str, (key, kind): (&str, &str), cmd: &str) -> Result<(Arc<OpenedStencil>, MasterEntry)> {
    let opened = crate::cmd::stencils::stencil_for_use(s, id, cmd)?
        // i18n: A word with a dot, such as stencil.list, is the name of a command and stays as it is.
        .ok_or_else(|| bad(cmd, format!("no stencil `{}` is open (see stencil.list)", shown(id))))?;
    let entry = opened.find(text).cloned();
    let entry = entry.ok_or_else(|| bad(cmd, format!("`{key}`: no master `{}` in {} (see pattern.list)", shown(text), shown(opened.name()))))?;
    if !is_of(entry.pattern, kind) {
        // i18n: kind = fill | line | line_end
        return Err(bad(cmd, format!("`{key}`: {} is no {kind} pattern (see pattern.list)", shown(&entry.name))));
    }
    Ok((opened, entry))
}

/// Refuses a format that names a pattern, a line end or a dash style in two ways.
pub(super) fn refuse_both(format: &ShapeFormat, cmd: &str) -> Result<()> {
    let (fill, line) = (format.fill_pattern_master.is_some(), format.line_pattern_master.is_some());
    let (begin, end) = (format.begin_arrow_master.is_some(), format.end_arrow_master.is_some());
    for (own, number, given) in [
        ("begin_marker", "begin_arrow", format.begin_marker.is_some() && format.begin_arrow.is_some()),
        ("end_marker", "end_arrow", format.end_marker.is_some() && format.end_arrow.is_some()),
        ("dash_style", "pattern", format.dash_style.is_some() && format.pattern.is_some()),
        ("fill_pattern_master", "fill_pattern", fill && format.fill_pattern.is_some()),
        ("line_pattern_master", "pattern", line && format.pattern.is_some()),
        ("line_pattern_master", "dash_style", line && format.dash_style.is_some()),
        ("begin_arrow_master", "begin_arrow", begin && format.begin_arrow.is_some()),
        ("begin_arrow_master", "begin_marker", begin && format.begin_marker.is_some()),
        ("end_arrow_master", "end_arrow", end && format.end_arrow.is_some()),
        ("end_arrow_master", "end_marker", end && format.end_marker.is_some()),
    ] {
        if given {
            return Err(bad(cmd, format!("give `{own}` or `{number}`, not both")));
        }
    }
    Ok(())
}
