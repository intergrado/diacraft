//! A gradient turned off, or on again, over one that the markup shows.

use crate::ext::native::gradient;
use crate::write::changes::compare::Pair;
use crate::write::elements::own;
use crate::write::styling::stylemap::{CellVal, StyleEdit};

/// **A gradient turned off, or on again, over a gradient that the markup shows** (the shape's own, or one it takes from above): the 0 of
/// `FillGradientEnabled` writes no attribute by itself, so the change is said by `draw:fill`.
pub(super) fn gradient_switch(pair: &Pair<'_>, style: Option<StyleEdit>, delta: &mut Option<own::Tier2Delta>) -> Option<StyleEdit> {
    const GRADIENT: &str = "FillGradientEnabled";
    const PATTERN: &str = "FillPattern";
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let (was_off, off) = (own::constant_zero(b, GRADIENT), own::constant_zero(d, GRADIENT));
    let turned_off = off && !was_off;
    let turned_back = was_off && d.cells.get(GRADIENT).is_none();
    let group = pair.is_group();
    let Some(at) = (turned_off || turned_back).then(|| pair.places.at(pair.page, pair.doc.shape.id)).flatten().filter(|_| !group) else {
        return style;
    };
    let at = diacraft_doc::SheetRef::Shape(at);
    let own_gradient = turned_off && b.cells.get(GRADIENT).is_some();
    if !own_gradient && !gradient::gradient_above(pair.resolver, &at) {
        return style;
    }
    let (mut edit, mut carried) = (style.unwrap_or_default(), delta.take().unwrap_or_default());
    let pattern =
        pair.resolver.resolve_or_root(&at, &diacraft_doc::CellAddr::direct(PATTERN)).and_then(|found| gradient::number_of(found.value.cell));
    let filled = pattern != Some(0.0);
    if turned_off && filled {
        // (A pattern taken out in the same edit would leave the fill to what is above, whose gradient is the one turned off.)
        edit.changes.retain(|(name, value)| *name != PATTERN || value.is_some());
    }
    let said = edit.changes.iter().any(|(name, _)| *name == PATTERN);
    if turned_off {
        if !edit.changes.iter().any(|(name, _)| *name == GRADIENT) {
            edit.changes.push((GRADIENT, Some(CellVal { text: "0".to_owned(), number: Some(0.0), unit: None, automatic: false })));
        }
        if filled && !said {
            edit.fill_kind = Some("solid");
            // A read gives the constant 1 for that markup: a shape that holds no pattern of its own, and takes no constant 1, is said to hold none.
            if d.cells.get(PATTERN).is_none() && pattern != Some(1.0) {
                carried.removed_cells.push(PATTERN.to_owned());
            }
        } else if !filled {
            own::carry(&mut carried, &diacraft_doc::CellName::new(GRADIENT), d.cells.get(GRADIENT));
        }
    } else if !filled {
        own::carry(&mut carried, &diacraft_doc::CellName::new(GRADIENT), None);
    } else if !said && edit.fill_kind.is_none() {
        // With no `draw:fill` of its own the shape shows what is above it again; its own pattern, if it holds one, then rides. (A shape that shows no gradient of its theme has a kind of fill already: a color that
        // comes back beside it says the plain fill.)
        edit.changes.push((PATTERN, None));
        if let Some(cell) = d.cells.get(PATTERN) {
            own::carry(&mut carried, &diacraft_doc::CellName::new(PATTERN), Some(cell));
        }
    }
    *delta = (!carried.is_empty()).then_some(carried);
    (!edit.is_empty()).then_some(edit)
}
