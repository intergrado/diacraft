//! The rows of the stencils' masters as the one file the web app fetches (`stencil-masters`): the whole stencil index as text, which the web module does not
//! carry. The file is written by the source the engine's build script packs the index with (`stencil/catalogue/index/packing.rs`), so that the module
//! knows it by the mark that script gave it.

#[path = "../../../crates/engine/src/stencil/catalogue/index/format.rs"]
#[expect(dead_code, reason = "the engine reads the records, and this only puts the files together")]
mod format;
#[path = "../../../crates/engine/src/stencil/catalogue/index/packing.rs"]
#[expect(dead_code, reason = "the pack of the first lines and the marks are the engine's build script's")]
mod packing;

use std::path::Path;

/// The files of the index in `folder`, in the order it gives, as one text of at most `limit` bytes.
pub(super) fn file(folder: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let read = |name: &str| {
        let path = folder.join(name);
        let bytes = super::parts::read_bounded(&path, limit)?;
        String::from_utf8(bytes).map_err(|e| format!("{}: {e}", path.display()))
    };
    let order = packing::parse_order(&read(format::ORDER_FILE)?).map_err(|why| format!("{}: {why}", folder.join(format::ORDER_FILE).display()))?;
    if order.is_empty() {
        return Err(format!("{}: no stencil", folder.display()));
    }
    let files = order
        .into_iter()
        .map(|id| read(&format!("{id}{}", format::EXTENSION)).map(|text| (id, text)))
        .collect::<Result<Vec<(String, String)>, String>>()?;
    let packed = packing::pack(&files);
    if packed.len() as u64 > limit {
        return Err(format!("{}: {} bytes packed, and the program takes at most {limit}", folder.display(), packed.len()));
    }
    Ok(packed.into_bytes())
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/stencil_rows/tests.rs"]
mod tests;
