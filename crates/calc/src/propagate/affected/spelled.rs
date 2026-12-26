//! How a reference names a sheet by a plain `Sheet.<id>`, which says what an edit to the page can change of its answer.

use crate::eval::Env;

/// The `ID` a reference names when it is a plain `Sheet.<id>` of the part its formula is in (`Sheet.12!Width`, no other qualifier, not found on a master): the one
/// spelling whose answer a shape taken out from the page decides by its `ID` alone. `None` for any other.
pub(crate) fn plain_sheet_id(r: &diacraft_formula::CellRef, env: &Env) -> Option<u32> {
    if env.rebind.is_some() {
        return None;
    }
    let [diacraft_formula::Qualifier::Path(segments)] = r.qualifiers.as_slice() else { return None };
    let [word, id] = segments.as_slice() else { return None };
    if !word.name.eq_ignore_ascii_case("Sheet") || word.index.is_some() || id.index.is_some() {
        return None;
    }
    id.name.parse().ok()
}

/// Whether a reference is a plain `Sheet.<id>` in a formula found on a master and read for an instance: it names the instance or a member of it,
/// found through the instance's own members (`Resolver::rebind`) and never through the page, so **a shape added to the page is not what it names** (one
/// that finds no member goes on finding none, whatever the page gains).
pub(crate) fn through_members(r: &diacraft_formula::CellRef, env: &Env) -> bool {
    if env.rebind.is_none() {
        return false;
    }
    let [diacraft_formula::Qualifier::Path(segments)] = r.qualifiers.as_slice() else { return false };
    let [word, id] = segments.as_slice() else { return false };
    word.index.is_none() && id.index.is_none() && word.name.eq_ignore_ascii_case("Sheet")
}
