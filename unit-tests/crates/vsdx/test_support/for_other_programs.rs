//! What a test of another crate asks of the cells that a VSDX save adds for other programs.

use diacraft_doc::{Document, Resolver, SheetRef};

/// Whether the `Geometry` section `ix` of the sheet at `at` says no `NoFill` and is an open path with nothing to fill: what a save asks before it adds `NoFill` 1 there.
pub fn is_open_with_nothing_to_fill(doc: &Document, at: &SheetRef, ix: Option<u32>) -> bool {
    let resolver = Resolver::new(doc);
    let sections = resolver.effective_sections(at, "Geometry").unwrap_or_default();
    sections.iter().any(|key| key.ix == ix && crate::pages::open_paths::is_left_open(&resolver, at, key))
}
