//! What shapes and masters of a document use outside themselves: the styles, colour numbers and face names that a copy to another drawing carries with them.

use std::collections::BTreeSet;
use std::sync::Arc;

use diacraft_doc::{Document, Master, ShapeList, Style};

use super::{MAX_PASTE_NODES, Refusal, Styles, Survey};

/// What shapes and masters of `from` use outside themselves: the styles they reach (dependencies first), and the colour numbers and faces their cells and those styles name.
pub(crate) struct Used {
    pub(crate) styles: Vec<Arc<Style>>,
    pub(crate) colours: BTreeSet<u32>,
    pub(crate) faces: BTreeSet<String>,
}

/// What `shapes` (with their members) and `masters` use of `from`: what a copy that crosses to another drawing carries of its styles, colour table and face names.
pub(crate) fn used_by(from: &Document, shapes: &ShapeList, masters: &[Arc<Master>]) -> Result<Used, Refusal> {
    let mut sv = Survey::new(MAX_PASTE_NODES, true);
    sv.shapes(shapes)?;
    for master in masters {
        sv.sheet(&master.sheet, &master.raw, true)?;
        sv.shapes(&master.shapes)?;
    }
    let roots = sv.links.clone();
    let mut copied = Styles::default();
    let reached = copied.reach(from, &roots, &mut sv)?;
    let styles = copied.sources(&reached);
    Ok(Used { styles, colours: sv.colours, faces: sv.faces })
}
