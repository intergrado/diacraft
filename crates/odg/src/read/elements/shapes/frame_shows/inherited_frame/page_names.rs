//! A formula of a master, as a shape of the page holds it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_formula::{Formula, rename_sheets};

use crate::error::OdgError;
use crate::read::Reader;

/// The longest formula that is copied to a shape: a small file can name one long formula of a master from thousands of shapes.
const MOST_COPIED: usize = 1024;

/// What a formula that asks the theme names.
const THEME: &[u8] = b"theme";

/// The formula of a master as a shape of the page holds it: `ids`, the shapes of the master that it names, are those of the page that `names` gives for them, and the rest is as it is. `None` for one that
/// no shape of the page may hold: it asks the theme, is longer than [`MOST_COPIED`], or names a shape that none stands for.
pub(super) fn by_page_names(
    r: &mut Reader,
    formula: &Arc<Formula>,
    ids: &[u32],
    names: &HashMap<u32, u32>,
) -> Result<Option<Arc<Formula>>, OdgError> {
    let source: &str = &formula.source;
    if source.len() > MOST_COPIED {
        return Ok(None);
    }
    r.take_bytes(source.len())?;
    let asks_the_theme = source.as_bytes().windows(THEME.len()).any(|word| word.eq_ignore_ascii_case(THEME));
    if asks_the_theme || !ids.iter().all(|id| names.contains_key(id)) {
        return Ok(None);
    }
    let Some(named) = rename_sheets(source, |id| names.get(&id).copied()) else { return Ok(Some(Arc::clone(formula))) };
    let copy = r.forms.formula(&named);
    // The next items that are taken pay for the copy.
    r.take_items(1)?;
    Ok(Some(copy))
}
