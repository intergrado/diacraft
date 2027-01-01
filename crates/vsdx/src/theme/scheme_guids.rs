//! The masters a theme part names: a scheme numbered 65535 is what a master holds, and its `schemeGUID` is the `UniqueID` of that master.
//! A master that is given another `UniqueID` is named by the new one.

use diacraft_opc::xml::{El, Node};

use super::compose::{CUSTOM_SCHEME, Parsed, parse, written_over};
use super::write::ThemeWriteError;

/// The theme part `base` with each `schemeGUID` that names a master given the text `renamed` answers for it, and everything else as it is: `None` when `renamed` has none for any of them.
pub fn with_scheme_guids(base: &[u8], renamed: impl Fn(&str) -> Option<String>) -> Result<Option<Vec<u8>>, ThemeWriteError> {
    let Parsed { mut root, .. } = parse(base)?;
    let mut changed = false;
    let mut work: Vec<&mut El> = vec![&mut root];
    while let Some(element) = work.pop() {
        if element.is("schemeID")
            && element.attr("schemeEnum") == Some(CUSTOM_SCHEME)
            && let Some(next) = element.attr("schemeGUID").and_then(&renamed)
        {
            element.set_attr("schemeGUID", &next);
            changed = true;
        }
        work.extend(element.children.iter_mut().filter_map(|node| match node {
            Node::El(child) => Some(child),
            _ => None,
        }));
    }
    if changed { written_over(base, &root).map(Some) } else { Ok(None) }
}
