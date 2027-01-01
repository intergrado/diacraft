//! Autolink After Refresh (`data.autolink_after_refresh`): whether the window's refreshes link the rows they add. The drawing keeps it in the document
//! sheet's User row msvDontApplyLinkAfterRefresh, where 1 is cleared and 0, or no row, is ticked.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::optional_bool;
use crate::cmd::{CommandSpec, has_document};
use crate::draw::data_linking;
use crate::error::{Result, failed};

/// What Undo offers after Autolink After Refresh changes the drawing.
const AUTOLINK_STEP: &str = "Autolink After Refresh";

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "data.autolink_after_refresh",
        "Autolink After Refresh",
        ["Data", "External Data"],
        None,
        "on: true or false, optional. True ticks Autolink After Refresh and false clears it. Without it the command answers what is set and changes nothing. \
         The drawing keeps it in the document sheet's User row msvDontApplyLinkAfterRefresh, where 1 is cleared and 0, or no row, is ticked. \
         Clearing writes 1 and adds the row with an empty prompt where it is missing, and ticking writes 0 where the row is there and adds none where it is not. \
         One undo step called Autolink After Refresh, none when nothing changes. Answers {on} without on, and {on, changed} with it",
        has_document,
        autolink_after_refresh
    )]
}

/// Reads or sets Autolink After Refresh → `{on}` without `on`, else `{on, changed}`.
fn autolink_after_refresh(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.autolink_after_refresh";
    let asked = optional_bool(p, "on", ID)?;
    let was = s.document().map(data_linking::autolink_after_refresh).ok_or_else(|| failed(ID, "no document open"))?;
    let Some(on) = asked else {
        return Ok(json!({"on": was}));
    };
    let changed = s.edit_if(AUTOLINK_STEP, |doc| {
        let changed = data_linking::set_autolink_after_refresh(doc, on).map_err(|e| e.into_engine(ID))?;
        Ok((changed, changed))
    })?;
    Ok(json!({"on": on, "changed": changed}))
}
