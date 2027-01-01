//! The style elements that an `.odg` reader kept whole, listed once for a command that asks about many shapes.

use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use super::local;
use crate::{OdfDoc, RawElement};

/// The style elements that an `.odg` reader kept whole, by family and name. They are listed when they are first asked for, so that a command walks them once
/// however many shapes it asks about: **keep one value for one command**, over one drawing.
#[derive(Debug, Default)]
pub struct KeptStyles(OnceLock<ByName>);

/// The style elements by their family and then their name.
type ByName = HashMap<Arc<str>, HashMap<Arc<str>, Arc<RawElement>>>;

impl KeptStyles {
    /// The style `name` of `odf` in the first of the `families` that has one.
    pub(super) fn find(&self, odf: &OdfDoc, families: &[&str], name: &str) -> Option<&Arc<RawElement>> {
        let listed = self.0.get_or_init(|| list(odf));
        families.iter().find_map(|family| listed.get(*family)?.get(name))
    }
}

/// The kept styles of `odf` by family and name, the first of a name where a file repeats one. Of the elements with no name, a default style alone is one that is
/// asked for.
fn list(odf: &OdfDoc) -> ByName {
    let mut listed = ByName::new();
    for style in &odf.styles {
        crate::work::asian_style_step();
        if style.name.is_empty() && local(&style.element.name) != "default-style" {
            continue;
        }
        let of_family = listed.entry(Arc::clone(&style.family)).or_default();
        of_family.entry(Arc::clone(&style.name)).or_insert_with(|| Arc::clone(&style.element));
    }
    listed
}
