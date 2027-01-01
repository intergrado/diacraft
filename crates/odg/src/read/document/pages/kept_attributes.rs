//! The attributes that the drawing keeps of the element of a page or of a master page.

use std::collections::HashSet;

use diacraft_container::xml::El;
use diacraft_doc::RawAttrs;

use crate::error::OdgError;
use crate::read::Reader;
use crate::read::values::names::{Attr, Attrs, Names, Ns};
use crate::write::markup::kept::{declaration_ok, declared_by};

/// The attributes `attrs` of `el`, the element that `names` is in, but for the one called `but`, by the names that the writer looks for. **A prefix that the element declares itself is kept with that
/// declaration**, as it is for a shape: nothing else of the drawing says what the prefix stands for. The declarations are charged here, each before it is made, and the attributes by the caller.
pub(super) fn kept_attributes(
    r: &mut Reader,
    names: &Names<'_>,
    (el, attrs): (&El, &Attrs<'_>),
    but: Option<(Ns, &str)>,
) -> Result<RawAttrs, OdgError> {
    let is_kept = |attr: &&Attr<'_>| but != Some((attr.ns, attr.local));
    let mut raw = RawAttrs::new();
    let own = el.attrs.iter().filter(|(name, _)| declared_by(name).is_some()).count();
    if own > 0 || names.has_locals() {
        let above = names.depth().saturating_sub(own);
        let mut seen: HashSet<&str> = HashSet::from(["xml"]);
        for attr in attrs.iter().filter(is_kept).filter(|attr| names.usual_name(attr) == attr.name) {
            let Some((prefix, _)) = attr.name.split_once(':').filter(|(prefix, _)| seen.insert(prefix)) else { continue };
            let uri = names.local_binding(prefix).or_else(|| names.binding_since(prefix, above));
            if let Some(uri) = uri.filter(|uri| declaration_ok(prefix, uri)) {
                r.take_items(2)?;
                r.take_bytes("xmlns:".len().saturating_add(prefix.len()).saturating_add(uri.len()))?;
                raw.push(&format!("xmlns:{prefix}"), uri);
            }
        }
    }
    attrs.iter().filter(is_kept).for_each(|attr| raw.push(&names.usual_name(attr), attr.value));
    Ok(raw)
}
