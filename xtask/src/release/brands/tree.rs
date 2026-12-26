//! The walk of the files that `cargo xtask brands` reads for vendor names.

use std::path::Path;

use super::catalog::WordList;
use super::{Hit, Kind, kind_of, scan_text};

/// Every hit in `files` (paths relative to `root`). A file of a scanned kind that cannot be read is an error, not a pass: a gate must not skip what it cannot see. Text files (packaging, docs) may be in
/// another encoding or be binary, and are scanned lossily; Rust sources and manifests must be UTF-8. A row of a catalog of the window's words has no hit in its context and its English when the list the
/// words are translated from holds both ([`WordList`]).
pub fn scan(root: &Path, files: &[String]) -> Result<Vec<Hit>, String> {
    let words = WordList::of(root)?;
    let mut hits = vec![];
    for path in files {
        let Some(kind) = kind_of(path) else { continue };
        let bytes = std::fs::read(root.join(path)).map_err(|e| format!("{path}: cannot read: {e}"))?;
        let text = match String::from_utf8(bytes) {
            Ok(text) => text,
            Err(e) if kind == Kind::Text => String::from_utf8_lossy(e.as_bytes()).into_owned(),
            Err(_) => return Err(format!("{path}: is not valid UTF-8, which Rust sources, manifests and data files must be")),
        };
        hits.extend(words.judged(path, &text, scan_text(path, &text)));
    }
    Ok(hits)
}
