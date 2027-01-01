//! The pictures of the shapes of the stencils that pages of the help show, `/shapes/<stencil id>.png`. They are not in `site/`: `cargo xtask stencils
//! --sheets` draws them and `cargo xtask site --web` puts them into the pages' folder. The check of the pages takes the picture of a stencil that
//! shows a shape, which the folder lacks, as held at the most a picture may take.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use diacraft_help::sheet;

use super::links::{self, Origins};
use super::settings::Settings;
use super::{File, parts};

/// The folder of the drawn pictures, in the stencil generator's folder.
pub(super) const DRAWN: &str = "sheets";

/// The folder of the pictures, from the root of the site.
const FOLDER: &str = "shapes/";

/// What stands before the id of a stencil in the address of its picture, as the pages say it.
const ADDRESS: &str = "src=\"/shapes/";

/// The first bytes of every PNG file, and the name of the chunk of its size that follows.
const PNG_START: &[u8] = b"\x89PNG\r\n\x1a\n";
const SIZE_CHUNK: &[u8] = b"IHDR";

/// What [`copy`] put in the pages' folder.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct Summary {
    pub(super) pictures: usize,
    pub(super) bytes: u64,
    pub(super) largest: u64,
}

impl Summary {
    /// The line `cargo xtask site --web` prints.
    pub(super) fn line(&self) -> String {
        format!(
            "site: pages: shapes/ holds the {} pictures of the shapes of the stencils the pages name, {} bytes in all, the largest {} (each is held to {})",
            self.pictures,
            self.bytes,
            self.largest,
            sheet::MAX_BYTES
        )
    }
}

/// Adds to `files`, for each picture that a page names and the folder lacks, a file of the most bytes a picture may take, where the stencil index of
/// the repository `root` has a stencil of that name that shows a shape. A name that is none stays missing, and the check says so.
pub(super) fn hold(files: &mut BTreeMap<String, File>, root: &Path, origins: &Origins) -> Result<(), String> {
    let mut lacking = BTreeSet::new();
    for (name, file) in files.iter() {
        for url in &file.assets {
            let Ok(Some((local, _))) = links::resolve(name, url, origins) else { continue };
            if stencil_of(&local).is_some() && !files.contains_key(&local) {
                lacking.insert(local);
            }
        }
    }
    if lacking.is_empty() {
        return Ok(());
    }
    let index = root.join(xtask::generators::stencils::INDEX);
    let shown = xtask::generators::stencils::shown_stencils(&index)?;
    for local in lacking {
        if stencil_of(&local).is_some_and(|id| shown.contains(id)) {
            files.insert(local, File { bytes: sheet::MAX_BYTES as u64, ..File::default() });
        }
    }
    Ok(())
}

/// Puts the pictures of the stencils' shapes that the pages of `out` name into that folder, from the generator's folder `stencils`, and holds the
/// pages to their sizes.
pub(super) fn bring(stencils: &Path, out: &Path, root: &Path, pages: &Settings) -> Result<(), String> {
    let names = super::inventory(out)?.into_iter().filter(|name| name.ends_with(".html")).collect::<Vec<_>>();
    println!("{}", copy(&stencils.join(DRAWN), out, &names)?.line());
    super::check_pages(out, root, pages)?;
    Ok(())
}

/// Copies into `shapes/` of the pages' folder `out` (whose pages are `pages`) the picture of each stencil a page names, from the folder `from`, and
/// gives each page the size of the picture there is. Fails on a picture a page names and `from` lacks, on one of `from` that no page names and on one
/// past its limit, and writes nothing into `out` then.
pub(super) fn copy(from: &Path, out: &Path, pages: &[String]) -> Result<Summary, String> {
    let into = out.join(FOLDER);
    if fs::symlink_metadata(&into).is_ok() {
        return Err(format!("{}: the pages already have a file or folder of that name", into.display()));
    }
    let mut named = BTreeSet::new();
    let mut texts = Vec::new();
    for page in pages {
        let path = out.join(page);
        let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        let found = named_in(&text);
        if !found.is_empty() {
            named.extend(found.iter().map(|(id, _)| id.clone()));
            texts.push((path, text));
        }
    }
    let held = pictures_in(from)?;
    if let Some(id) = held.iter().find(|id| !named.contains(*id)) {
        return Err(format!("{}: no page names this picture", from.join(format!("{id}.png")).display()));
    }
    let mut summary = Summary::default();
    let mut read = BTreeMap::new();
    for id in &named {
        let path = from.join(format!("{id}.png"));
        if !held.contains(id) {
            return Err(format!(
                "{}: a page names this picture, and the folder does not hold it (run `cargo xtask stencils --sheets {}`)",
                path.display(),
                from.display()
            ));
        }
        let bytes = parts::read_bounded(&path, sheet::MAX_BYTES as u64)?;
        let size = size_of(&bytes).ok_or_else(|| format!("{}: not a PNG picture", path.display()))?;
        read.insert(id.clone(), (bytes, size));
    }
    if !read.is_empty() {
        fs::create_dir_all(&into).map_err(|e| format!("{}: {e}", into.display()))?;
    }
    for (id, (bytes, _)) in &read {
        let target = into.join(format!("{id}.png"));
        fs::write(&target, bytes).map_err(|e| format!("{}: {e}", target.display()))?;
        let length = bytes.len() as u64;
        summary.pictures += 1;
        summary.bytes += length;
        summary.largest = summary.largest.max(length);
    }
    for (path, text) in texts {
        let sized = sized(&text, &read);
        if sized != text {
            fs::write(&path, sized).map_err(|e| format!("{}: {e}", path.display()))?;
        }
    }
    Ok(summary)
}

/// The id of the stencil whose picture the site's file `name` is.
fn stencil_of(name: &str) -> Option<&str> {
    name.strip_prefix(FOLDER)?.strip_suffix(".png").filter(|id| !id.is_empty() && !id.contains('/'))
}

/// Each picture a page's text names: the stencil's id and where its address starts in the text.
fn named_in(text: &str) -> Vec<(String, usize)> {
    text.match_indices(ADDRESS)
        .filter_map(|(at, _)| {
            let (id, _) = text.get(at + ADDRESS.len()..)?.split_once(".png\"")?;
            (!id.is_empty() && !id.contains(['/', '"', '<', '>'])).then(|| (id.to_owned(), at))
        })
        .collect()
}

/// The page's `text` with the width and height of each picture's tag set to those of the picture in `read`.
fn sized(text: &str, read: &BTreeMap<String, (Vec<u8>, (u32, u32))>) -> String {
    let mut out = text.to_owned();
    // From the last picture to the first: a change after a place does not move it.
    for (id, at) in named_in(text).into_iter().rev() {
        let Some(&(_, (width, height))) = read.get(&id) else { continue };
        let start = out.get(..at).and_then(|before| before.rfind('<')).unwrap_or(at);
        let end = out.get(at..).and_then(|after| after.find('>')).map_or(out.len(), |found| at + found);
        let Some(tag) = out.get(start..end) else { continue };
        let tag = with_value(&with_value(tag, "width", width), "height", height);
        out.replace_range(start..end, &tag);
    }
    out
}

/// `tag` with the value of its attribute `name` set to `value`, where it has one.
fn with_value(tag: &str, name: &str, value: u32) -> String {
    let opening = format!(" {name}=\"");
    let Some((before, rest)) = tag.split_once(&opening) else { return tag.to_owned() };
    let Some((_, after)) = rest.split_once('"') else { return tag.to_owned() };
    format!("{before}{opening}{value}\"{after}")
}

/// The ids of the stencils whose pictures the folder `from` holds; none where there is no such folder.
fn pictures_in(from: &Path) -> Result<BTreeSet<String>, String> {
    if !from.is_dir() {
        return Ok(BTreeSet::new());
    }
    let mut found = BTreeSet::new();
    for entry in fs::read_dir(from).map_err(|e| format!("{}: {e}", from.display()))? {
        let name = entry.map_err(|e| format!("{}: {e}", from.display()))?.file_name().to_string_lossy().into_owned();
        if let Some(id) = name.strip_suffix(".png") {
            found.insert(id.to_owned());
        }
    }
    Ok(found)
}

/// The width and height of a PNG picture, from the first bytes of its file.
fn size_of(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.get(..8)? != PNG_START || bytes.get(12..16)? != SIZE_CHUNK {
        return None;
    }
    let number = |at: usize| Some(u32::from_be_bytes(bytes.get(at..at + 4)?.try_into().ok()?));
    Some((number(16)?, number(20)?))
}

#[cfg(test)]
#[path = "../../../unit-tests/xtask/src/site/sheets/tests.rs"]
mod tests;
