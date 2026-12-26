//! Which rows of the drawing are of a page or a master that it has no more. The drawing keeps no word of such a page: what is left is the name of its part, on the rows.

use std::collections::HashSet;

use diacraft_doc::{Document, Format, VsdxHeld};
use diacraft_opc::name::{fold, resolve};

/// What tells a row whose page or master is gone from a row of another part: the names are all that is left to go by.
pub(super) struct Gone {
    /// The folders of the lists of the pages and of the masters, where the parts of the pages and masters are too.
    folders: HashSet<String>,
    /// The folded names of the lists, and of every part that the drawing holds as a part.
    taken: HashSet<String>,
}

impl Gone {
    pub(super) fn of(doc: &Document, held: &VsdxHeld) -> Gone {
        let lists = held.rels.iter().filter(|row| !row.external && ["/pages", "/masters"].iter().any(|kind| row.kind.ends_with(kind)));
        let mut taken: HashSet<String> = lists.filter_map(|row| resolve(&row.source, &row.target)).map(|name| fold(&name)).collect();
        let folders = taken.iter().map(|name| folder(name).to_owned()).collect();
        taken.extend(doc.parts.iter().filter(|part| part.format == Format::Vsdx).map(|part| fold(&part.name)));
        Gone { folders, taken }
    }

    /// Whether the part `source`, a folded name that no page and no master has, was one's. In doubt it was not.
    pub(super) fn was_a_sheet(&self, source: &str) -> bool {
        self.folders.contains(folder(source)) && !self.taken.contains(source)
    }
}

/// The folder of a part, with the slash after it.
fn folder(name: &str) -> &str {
    name.rfind('/').and_then(|at| name.get(..=at)).unwrap_or_default()
}
