//! What a start sends to the window that runs: the paths of its files, and nothing that names a command.

use std::path::PathBuf;
use std::time::Duration;

use diacraft_ui_egui::{DocumentOpens, HandedOver};
use serde_json::{Map, Value, json};

use super::token;

/// The longest request, in bytes without its end: as many of the longest paths as the window takes, with room for the signs JSON writes twice.
pub(super) const MOST_BYTES: usize = 2 * DocumentOpens::MOST_WAITING * DocumentOpens::MOST_PATH_BYTES + 4096;

/// The longest activation token that is passed on.
pub(super) const MOST_ACTIVATION: usize = 1024;

/// The keys a request has. One with any other key is no request of ours.
const KEYS: [&str; 4] = ["token", "open", "wait_ms", "activation"];

/// The files a start hands over, and how long it waits for the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Request {
    pub(super) files: HandedOver,
    pub(super) wait: Duration,
}

impl Request {
    /// The line for the window whose token is `token`. `None` for files it would not take: a path that is not valid Unicode, one that is too long, too many of them.
    pub(super) fn line(&self, token: &str) -> Option<Vec<u8>> {
        let paths: Vec<&str> = self.files.paths.iter().filter(|path| DocumentOpens::takes(path)).filter_map(|path| path.to_str()).collect();
        if paths.len() != self.files.paths.len() || !(1..=DocumentOpens::MOST_WAITING).contains(&paths.len()) {
            return None;
        }
        let wait = u64::try_from(self.wait.as_millis()).unwrap_or(u64::MAX);
        let mut said = json!({"token": token, "open": paths, "wait_ms": wait});
        if let (Some(activation), Some(said)) = (&self.files.activation, said.as_object_mut()) {
            said.insert("activation".to_owned(), json!(activation));
        }
        Some(said.to_string().into_bytes()).filter(|line| line.len() <= MOST_BYTES)
    }

    /// Reads the line of a start of this person: it has the token `token`, the keys of a request and no other, and files the window takes. Else `None`, and nobody is told why.
    pub(super) fn read(line: &[u8], token: &str) -> Option<Request> {
        let Value::Object(said) = serde_json::from_slice(line).ok()? else { return None };
        if !token::matches(token, said.get("token")?.as_str()?) || !said.keys().all(|key| KEYS.contains(&key.as_str())) {
            return None;
        }
        let paths = said.get("open")?.as_array().filter(|paths| (1..=DocumentOpens::MOST_WAITING).contains(&paths.len()))?;
        let paths: Vec<PathBuf> =
            paths.iter().map(|path| path.as_str().map(PathBuf::from).filter(|path| DocumentOpens::takes(path))).collect::<Option<_>>()?;
        let wait = Duration::from_millis(said.get("wait_ms")?.as_u64()?);
        Some(Request { files: HandedOver { paths, activation: activation(&said)? }, wait })
    }
}

/// The activation token of a request, `Some(None)` when it has none, and `None` when what stands there is no token.
fn activation(said: &Map<String, Value>) -> Option<Option<String>> {
    match said.get("activation") {
        None => Some(None),
        Some(Value::String(token)) if is_activation(token) => Some(Some(token.clone())),
        Some(_) => None,
    }
}

/// Whether `token` can be an activation token: a window system's are short and printable.
pub(super) fn is_activation(token: &str) -> bool {
    (1..=MOST_ACTIVATION).contains(&token.len()) && !token.chars().any(char::is_control)
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/single_instance/request/tests.rs"]
mod tests;
