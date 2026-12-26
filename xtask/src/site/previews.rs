//! The template pictures of the New screen as the one file the web app fetches (`template-previews`): every `.png` of `crates/ui-egui/previews/`, which the web module
//! does not carry. The file is written by the source the window reads it with (`template_previews/pack.rs`).

#[path = "../../../crates/ui-egui/src/backstage/template_previews/pack.rs"]
#[cfg_attr(not(test), expect(dead_code, reason = "the window reads the file, and this writes it"))]
mod pack;

use std::path::Path;

/// The pictures of the folder `folder` in the order of their names, packed into one file of at most `limit` bytes. A folder with no picture is an error (the New screen
/// of the web app would have none), and so are a name that is no template's, more pictures than the window reads and a file over the limit.
pub(super) fn file(folder: &Path, limit: u64) -> Result<Vec<u8>, String> {
    let names = names(folder)?;
    let mut pictures = Vec::with_capacity(names.len());
    for name in &names {
        pictures.push((name.as_str(), super::parts::read_bounded(&folder.join(format!("{name}.png")), limit)?));
    }
    let listed: Vec<(&str, &[u8])> = pictures.iter().map(|(name, png)| (*name, png.as_slice())).collect();
    let packed = pack::pack(&listed);
    if packed.len() as u64 > limit {
        return Err(format!("{}: {} bytes packed, and the program takes at most {limit}", folder.display(), packed.len()));
    }
    Ok(packed)
}

/// The templates the folder has a picture of, sorted.
fn names(folder: &Path) -> Result<Vec<String>, String> {
    let shown = folder.display();
    let mut names = Vec::new();
    for entry in folder.read_dir().map_err(|e| format!("{shown}: {e}"))? {
        let path = entry.map_err(|e| format!("{shown}: {e}"))?.path();
        if path.extension().is_none_or(|e| e != "png") {
            continue;
        }
        let name = path
            .file_stem()
            .and_then(|stem| stem.to_str())
            .filter(|stem| stem.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_'));
        names.push(name.ok_or_else(|| format!("{}: not the name of a template's picture", path.display()))?.to_owned());
        if names.len() > pack::MAX_PICTURES {
            return Err(format!("{shown}: more than {} pictures", pack::MAX_PICTURES));
        }
    }
    if names.is_empty() {
        return Err(format!("{shown}: no picture"));
    }
    names.sort();
    Ok(names)
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/previews/tests.rs"]
mod tests;
