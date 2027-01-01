//! Test entry points of the file commands.

use std::path::Path;

use diacraft_native::Kind as NativeKind;
use serde_json::Value;

use super::made::write_file;
use super::save_plan::{save_time, stamp_of_target};
use super::{Form, Options, SaveAsk, SaveJob, in_a_row, make_native};
use crate::error::{failed, internal};
use crate::{Result, Session};

/// A save to `path` in one call, for the tests that call it by name: its three calls in a row, as the commands that save make them.
pub(crate) fn save_to(s: &mut Session, cmd: &str, path: &Path, by_extension: bool, force: bool, options: Options) -> Result<Value> {
    let job = SaveJob::begin(s, cmd, path, SaveAsk { by_extension, force, options, form: Form::default() })?;
    in_a_row(s, job)
}

/// A save as a `.diacraft` file made, written and told to the session in one call, for the tests that call its writer by name: [`make_native`], and then what a save does with what it made.
pub(crate) fn save_native(s: &mut Session, cmd: &str, path: &Path, target: std::path::PathBuf, kind: NativeKind) -> Result<Value> {
    let taken = s.save_inputs().ok_or_else(|| internal(cmd, "no document is open"))?;
    let time = save_time(&taken, true);
    let made = make_native(&taken, cmd, path, target, kind, time)?;
    let landed = write_file(s, &made.target, &made.bytes).map_err(|words| failed(cmd, words))?;
    let stamp = stamp_of_target(s, &made.target);
    let (answer, saved) = made.written(landed, stamp);
    s.take_saved(&taken.doc, saved);
    Ok(answer)
}
