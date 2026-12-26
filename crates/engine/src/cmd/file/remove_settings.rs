//! `document.remove_bpmn_settings` and `document.remove_bpmn_details`: take the settings of other programs, the technical details of BPMN files, or both out of the drawing.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document};
use crate::error::Result;
use crate::solutions::process::settings;

const SETTINGS: &str = "document.remove_bpmn_settings";
const DETAILS: &str = "document.remove_bpmn_details";

/// The names of the two undo steps.
const SETTINGS_STEP: &str = crate::step!("Remove Settings of Other Programs");
const DETAILS_STEP: &str = crate::step!("Remove Technical Details of BPMN Files");

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "document.remove_bpmn_settings",
            "Remove Settings of Other Programs",
            [],
            None,
            "details: true or false, optional. Whether the technical details of BPMN files go too, in the same undo step (default false: they stay). Answers {holders}, how many elements held \
             settings, and with details true also details, how many held details",
            holds_something,
            remove
        ),
        cmd!("document.remove_bpmn_details", "Remove Technical Details of BPMN Files", [], None, "none", has_document, remove_details),
    ]
}

/// A drawing is open and holds settings or technical details.
fn holds_something(s: &Session) -> std::result::Result<(), String> {
    has_document(s)?;
    let doc = s.document().filter(|doc| settings::holds_any(doc) || settings::holds_conditions(doc));
    doc.map(|_| ()).ok_or_else(|| "This drawing holds none.".to_owned())
}

/// Every setting goes, those inside details too, and with `details` the details with them: the rows and the entries, those of masters too, in one undo step.
fn remove(s: &mut Session, p: &Value) -> Result<Value> {
    let is_both = optional_bool(p, "details", SETTINGS)?.unwrap_or(false);
    let doc = s.document_or(SETTINGS)?;
    let holders = settings::settings_holders(doc);
    let details = if is_both { settings::details_holders(doc) } else { 0 };
    // The step says what went: details alone are not settings.
    let label = if holders == 0 && details > 0 { DETAILS_STEP } else { SETTINGS_STEP };
    s.edit_if(label, |doc| {
        let is_changed = if is_both { settings::remove_everything(doc) } else { settings::remove_settings(doc) };
        Ok(((), is_changed))
    })?;
    let mut answer = json!({ "holders": holders });
    if is_both {
        answer["details"] = json!(details);
    }
    Ok(answer)
}

/// → `{holders}`: how many elements held technical details. With none there is no undo step.
fn remove_details(s: &mut Session, _: &Value) -> Result<Value> {
    let holders = settings::details_holders(s.document_or(DETAILS)?);
    s.edit_if(DETAILS_STEP, |doc| Ok(((), settings::remove_details(doc))))?;
    Ok(json!({ "holders": holders }))
}
