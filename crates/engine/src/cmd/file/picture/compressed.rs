//! A picture compressed: `.emz`, `.wmz` and `.svgz`, the plain EMF, WMF or SVG in one gzip stream.

use std::path::Path;

use diacraft_container::zip::deflate;

use super::Picture;
use crate::Result;
use crate::error::failed;

/// What a compressed name asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Compressed {
    /// The extension of the file, and the `format` of the answer.
    pub(super) word: &'static str,
    /// The plain picture that is compressed.
    pub(super) plain: Picture,
}

impl Compressed {
    /// What `path` names, by its ending in any case; `None` for a file that is no compressed picture. A diagram inside a picture has no compressed form, so
    /// `.drawio.svgz` and `.excalidraw.svgz` are none.
    pub(super) fn of(path: &Path) -> Option<Compressed> {
        let (word, plain) = match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "emz" => ("emz", Picture::Emf),
            "wmz" => ("wmz", Picture::Wmf),
            "svgz" => ("svgz", Picture::Svg),
            _ => return None,
        };
        let stem = path.file_stem()?.to_string_lossy().to_ascii_lowercase();
        let diagram = plain == Picture::Svg && [".drawio", ".excalidraw"].iter().any(|end| stem.ends_with(end));
        (!diagram).then_some(Compressed { word, plain })
    }

    /// The bytes of the file of the plain picture `bytes`.
    pub(super) fn pack(self, cmd: &str, bytes: &[u8]) -> Result<Vec<u8>> {
        deflate::gzip(bytes).map_err(|e| failed(cmd, format!("the picture could not be compressed: {e}")))
    }
}
