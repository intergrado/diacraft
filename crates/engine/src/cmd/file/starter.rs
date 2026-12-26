//! A new drawing from a built-in template whose content is drawn by commands: a variant of the cross-functional flowchart, or a finished BPMN process.

use diacraft_i18n::Lang;
use serde_json::json;

use super::{Started, begin_from_template, listed_warnings};
use crate::error::{EngineError, failed, internal, not_loaded, stencil_unavailable};
use crate::stencil::Units;
use crate::stencil::store::{self, LoadState};
use crate::template::{self, Starter, TemplateSpec, TemplateVariant};
use crate::{Result, Session};

/// A built-in template's variant as a new drawing: the variant's lanes and sample drawn on the template's page, the lanes' and phase's titles in `lang`.
pub(super) fn start_variant(s: &mut Session, cmd: &str, spec: &TemplateSpec, units: Units, kind: TemplateVariant, lang: Lang) -> Result<Started> {
    let mut started = start_drawn(s, cmd, spec, units, |drawing, units| template::draw_variant(cmd, drawing, kind.id, units, lang))?;
    started.template["variant"] = json!(kind.id);
    Ok(started)
}

/// A finished BPMN process as a new drawing: its content drawn on the template's page. One that cannot be made is refused by the template's name and the
/// reason, and is never opened half made.
pub(super) fn start_starter(s: &mut Session, cmd: &str, spec: &TemplateSpec, units: Units, starter: &Starter, lang: Lang) -> Result<Started> {
    // Every shape of the content is of a stencil the template opens. A file the browser could not get is said at once: the drop of a master would ask for it again and wait.
    for id in spec.start(units).stencils {
        if let LoadState::Failed(failure) = store::load_state(id) {
            return Err(not_made(cmd, spec.id, stencil_unavailable(cmd, failure.stencil, failure.to_string())));
        }
    }
    start_drawn(s, cmd, spec, units, |drawing, units| template::draw_starter(cmd, drawing, starter, units, lang))
        .map_err(|e| not_made(cmd, spec.id, e))
}

/// The template's page with nothing on it, its content drawn by `draw` in a session of its own beside this one, and only a drawing that was finished installed, so that a failure leaves the
/// drawing on view as it was.
fn start_drawn(
    s: &mut Session,
    cmd: &str,
    spec: &TemplateSpec,
    units: Units,
    draw: impl FnOnce(&mut Session, Units) -> Result<()>,
) -> Result<Started> {
    let start = spec.start(units);
    let built = template::build_variant(cmd, &TemplateSpec { seed: None, ..*spec }, start)?;
    drop(built.bytes);
    let mut empty = built.document;
    // The page grows with what is put past it, as the template's own drawing's does.
    if let Some(page) = empty.first_foreground_page().map(|p| p.id) {
        crate::draw::set_auto_size(&mut empty, page, true).map_err(|e| e.into_engine(cmd))?;
    }
    let mut drawing = s.beside();
    begin_from_template(&mut drawing, cmd, empty, None)?;
    draw(&mut drawing, start.units)?;
    let doc = drawing.document().ok_or_else(|| failed(cmd, "the template's content left no drawing"))?.clone();
    let told = begin_from_template(s, cmd, doc, None)?;
    let warnings = listed_warnings(None, &built.warnings, told.words());
    let template = json!({ "id": spec.id, "name": spec.name, "builtin": true, "units": start.units.word() });
    Ok(Started { template, told, warnings, file: None })
}

/// The error of the template `id` whose content could not be drawn, in the words of the step that failed. A stencil's file that has not come yet is no failure: the window waits for it and asks
/// again.
fn not_made(cmd: &str, id: &str, error: EngineError) -> EngineError {
    let told = |why: &str| format!(crate::said!("the template `{id}` was not made: {why}"), id = &id, why = &why);
    match error {
        EngineError::NotLoaded { stencil, msg, .. } => not_loaded(cmd, &stencil, msg),
        EngineError::StencilUnavailable { stencil, msg, .. } => stencil_unavailable(cmd, &stencil, told(&msg)),
        EngineError::Internal { msg, .. } => internal(cmd, told(&msg)),
        EngineError::BadParams { msg, .. }
        | EngineError::Failed { msg, .. }
        | EngineError::PastSteps { msg, .. }
        | EngineError::FlowForbidden { msg, .. } => failed(cmd, told(&msg)),
        other => failed(cmd, told(&other.to_string())),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/file/starter/tests.rs"]
mod tests;
