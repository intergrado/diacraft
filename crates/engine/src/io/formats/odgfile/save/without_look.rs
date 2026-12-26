//! **A save that the look of a theme makes impossible is made without it.** The look is in the markup for other programs alone, and DiaCraft reads the drawing the same without it.

use crate::said;
use diacraft_doc::Document;

use super::super::flatten::Look;
use super::Saved;
use crate::error::NotMade;

/// What such a save says.
pub(crate) const LEFT_OUT: &str = said!(
    "The colors, lines and fonts that the theme gives the shapes could not be written for other programs, which may show older ones or none. DiaCraft shows the drawing as it is."
);

/// What `make` saves of `doc` with the look, or, **where that is refused and the drawing has a theme's style, what it saves without it**, with the words for it. A drawing that is refused both times is
/// refused in the words of the first.
pub(super) fn where_refused(doc: &Document, make: impl Fn(Look) -> Result<Saved, NotMade>) -> Result<Saved, NotMade> {
    let refused = match make(Look::Said) {
        Err(refused) if crate::theme::theme_style_id(doc).is_some_and(|id| id != 0) => refused,
        made => return made,
    };
    let Ok(mut saved) = make(Look::LeftOut) else { return Err(refused) };
    saved.warnings.push(LEFT_OUT.to_owned());
    Ok(saved)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/save/without_look/tests.rs"]
mod tests;
