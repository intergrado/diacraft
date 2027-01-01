//! A theme or a colour set on pages, in one edit: the refusal of the locks, and the new sketch seeds of the pages that come to another theme.

use diacraft_doc::Document;

use crate::error::{Result, failed};
use crate::session::clocks::SketchSeeds;
use crate::theme::{self, Applied, Base, Choice, renew_seeds, seeded_shapes, selection_of};

/// What a command that needs a theme says when no page has one.
pub(super) const NO_THEME: &str = crate::said!("no page has a theme");
/// What a command that gives a variant says when no page has a theme.
pub(super) const NO_VARIANT: &str = crate::said!("no page has a theme to give a variant");

/// A theme command that a lock refused whole, so that nothing at all changed, fails: the locked layer's words and the theme locks'.
pub(super) fn refuse_if_all_locked(cmd: &str, applied: &Applied) -> Result<()> {
    let (layer, theme) = (applied.locked, applied.theme_locked);
    if applied.changed() || (layer == 0 && theme == 0) {
        return Ok(());
    }
    let words = match (layer, theme) {
        (_, 0) => crate::counted!(
            layer,
            "{n} shape is on a locked layer, so nothing was changed: unlock the layer first",
            "{n} shapes are on a locked layer, so nothing was changed: unlock the layer first"
        ),
        (0, _) => crate::counted!(
            theme,
            "{n} shape keeps its own look, as its theme locks say, so nothing was changed; a lock is cleared in the Protection dialog or the ShapeSheet",
            "{n} shapes keep their own look, as their theme locks say, so nothing was changed; a lock is cleared in the Protection dialog or the ShapeSheet"
        ),
        (_, 1) => crate::counted!(
            layer,
            "{n} shape is on a locked layer and 1 shape keeps its own look, as its theme locks say, so nothing was changed: unlock the layer first; a lock is cleared in the Protection dialog or the ShapeSheet",
            "{n} shapes are on a locked layer and 1 shape keeps its own look, as its theme locks say, so nothing was changed: unlock the layer first; a lock is cleared in the Protection dialog or the ShapeSheet"
        ),
        _ => crate::counted!(
            layer,
            "{n} shape is on a locked layer and {kept} shapes keep their own look, as their theme locks say, so nothing was changed: unlock the layer first; a lock is cleared in the Protection dialog or the ShapeSheet",
            "{n} shapes are on a locked layer and {kept} shapes keep their own look, as their theme locks say, so nothing was changed: unlock the layer first; a lock is cleared in the Protection dialog or the ShapeSheet",
            kept = &theme
        ),
    };
    Err(failed(cmd, words))
}

/// [`theme::apply`] for the commands of the Design tab, with the refusal of the locks: each page that comes to another theme gives its sketched shapes new seeds, in the same edit.
pub(super) fn apply_choice(doc: &mut Document, pages: &[u32], choice: Choice, base: Base, seeds: &mut SketchSeeds, cmd: &str) -> Result<Applied> {
    let themes = |doc: &Document| -> Vec<Option<u32>> { pages.iter().map(|&page| selection_of(doc, page).map(|now| now.theme)).collect() };
    let was = themes(doc);
    // What is sketched is read before the theme changes it.
    let seeded = pages.iter().map(|&page| seeded_shapes(doc, page)).collect::<std::result::Result<Vec<_>, _>>().map_err(|e| e.into_engine(cmd))?;
    let mut applied = theme::apply(doc, pages, choice, base).map_err(|e| e.into_engine(cmd))?;
    refuse_if_all_locked(cmd, &applied)?;
    for (((&page, was), now), seeded) in pages.iter().zip(was).zip(themes(doc)).zip(seeded) {
        if was != now {
            applied.seeds_renewed = applied.seeds_renewed.saturating_add(renew_seeds(doc, page, &seeded, seeds).map_err(|e| e.into_engine(cmd))?);
        }
    }
    Ok(applied)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/theme/choice/tests.rs"]
mod tests;
