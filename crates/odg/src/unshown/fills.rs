//! The pictures of fills that no shape, master, style of a shape or background uses.

use std::collections::HashSet;

use diacraft_doc::package::TakenOut;
use diacraft_doc::{DefFamily, Definition, Document, local_name};

use super::spellings;
use super::walk::Names;
use crate::write::bookkeeping::objects::structural;

/// The beginning of the names of DiaCraft's own definitions, which a save writes again from the cells: they are no person's.
const OWN: &str = "DiaCraft";

/// The picture of a fill that no shape uses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnshownFill {
    /// The `draw:name` the styles know the fill by.
    pub name: String,
    /// The name a person reads: `draw:display-name`, else the `draw:name`.
    pub label: String,
    /// The bytes of the picture.
    pub bytes: u64,
    /// The named styles of the file that use the fill; empty when none does. A fill that one uses stays, unless a person asks.
    pub styles: Vec<String>,
}

/// The fill-picture definitions of `doc` that could be asked about.
fn definitions(doc: &Document) -> impl Iterator<Item = &Definition> {
    let all = doc.ext.get().into_iter().flat_map(|data| data.odf.definitions.iter());
    all.filter(|definition| definition.family == DefFamily::FillImage && definition.bytes.is_some() && !definition.name.starts_with(OWN))
        // A picture that says a part that makes the package is never taken: its `href` is the file's to say.
        .filter(|definition| !names_of(definition).iter().any(|name| structural(name)))
}

pub(super) fn candidates(doc: &Document) -> bool {
    definitions(doc).next().is_some()
}

/// The fills of `doc` that the names of `names` leave unused, each once, in the order of the definitions.
pub(super) fn unshown(doc: &Document, names: &Names) -> Vec<UnshownFill> {
    let mut seen: HashSet<&str> = HashSet::new();
    definitions(doc)
        .filter(|definition| !names.fills.contains(&*definition.name) && seen.insert(&definition.name))
        .map(|definition| {
            let display = definition.element.attrs.iter().find(|(name, _)| local_name(name) == "display-name").map(|(_, value)| value);
            UnshownFill {
                name: definition.name.to_string(),
                label: display.unwrap_or(&definition.name).to_owned(),
                bytes: definition.bytes.as_ref().map_or(0, |bytes| bytes.len() as u64),
                styles: names.style_fills.get(&*definition.name).cloned().unwrap_or_default(),
            }
        })
        .collect()
}

/// Takes the definitions of `fills` out of `doc`, with the manifest rows of the pictures no definition names any more, and records them in `taken`.
pub(super) fn take_out<'f>(doc: &mut Document, fills: impl Iterator<Item = &'f UnshownFill>, taken: &mut TakenOut) {
    let gone: HashSet<&str> = fills.map(|fill| &*fill.name).collect();
    if gone.is_empty() {
        return;
    }
    let goes = |definition: &Definition| definition.family == DefFamily::FillImage && gone.contains(&*definition.name);
    taken.fills.extend(definitions(doc).filter(|definition| goes(definition)).cloned());
    let dropped: HashSet<String> = taken.fills.iter().flat_map(names_of).collect();
    let kept: HashSet<String> = definitions(doc).filter(|definition| !goes(definition)).flat_map(names_of).collect();
    let row_goes = |name: &str| dropped.contains(name) && !kept.contains(name);
    let data = doc.ext.make_mut();
    data.odf.definitions.retain(|definition| !goes(definition));
    data.odf.manifest_rows.retain(|(name, _)| !row_goes(name));
}

/// The names of the entry of the package that the definition's picture may be read from, none when it names none.
pub(crate) fn names_of(definition: &Definition) -> Vec<String> {
    let href = definition.element.attrs.iter().find(|(name, _)| local_name(name) == "href").map(|(_, value)| value);
    href.map_or_else(Vec::new, |href| spellings(href).into())
}
