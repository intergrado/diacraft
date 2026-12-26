//! Which built-in stencils a `stencil:` link may name: those of the committed stencil index that show a master.

use std::collections::BTreeSet;
use std::path::Path;

use crate::generators::stencils::{INDEX, listing};

/// The ids of the stencils a person can open, from the index of the repository at `root`. A stencil with no master to see is not one.
pub(super) fn openable(root: &Path) -> Result<BTreeSet<String>, String> {
    let listed = listing::read(&root.join(INDEX)).map_err(|e| format!("help: {e}"))?;
    Ok(listed.into_iter().filter(|stencil| stencil.shown > 0).map(|stencil| stencil.id).collect())
}
