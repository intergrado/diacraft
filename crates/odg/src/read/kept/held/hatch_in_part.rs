//! **A style that says a property of a hatch and no `draw:fill`, below styles that fill with a hatch, holds a hatch**: the hatch's name, the switch of its ground and the colour of it, as the
//! style says them. A fill that names a hatch is held with all of them but the colour, and a style that says the switch or the colour alone names nothing else that would make it held.

use diacraft_doc::{Held, HeldGroup, RawAttrs, Sheet};

use super::{Value, value_of_fill};
use crate::error::OdgError;
use crate::read::styling::styles::{Kind, OdfStyle, P};
use crate::read::{Reader, cost};

/// The properties of a hatch that a held value says beside its kind, with the attribute each is written as.
const SAID: [(&str, P); 3] =
    [("draw:fill-hatch-name", P::FillHatchName), ("draw:fill-hatch-solid", P::FillHatchSolid), ("draw:fill-color", P::FillColor)];

/// Whether `style` says a property of a hatch and no `draw:fill`.
pub(crate) fn says_a_hatch_in_part(style: &OdfStyle) -> bool {
    style.own(Kind::Graphic, P::Fill).is_none() && SAID.iter().any(|(_, p)| style.own(Kind::Graphic, *p).is_some())
}

/// Makes the fill that `style` holds a hatch's, where the style says a property of a hatch in part and `kind`, what its chain fills with, is a hatch. The values of this style start at `from` in `out`. The value made is charged
/// before it is made.
pub(super) fn hold(r: &mut Reader, style: &OdfStyle, kind: Option<&str>, sheet: &Sheet, out: &mut Vec<Held>, from: usize) -> Result<(), OdgError> {
    if !says_a_hatch_in_part(style) || value_of_fill(kind) != Value::HatchFill {
        return Ok(());
    }
    let is_the_fill = |held: &Held| held.group == HeldGroup::Fill && held.attrs.get("draw:opacity-name").is_none();
    let at = out.iter().skip(from).position(is_the_fill).map(|at| from + at);
    let mut pairs: Vec<(&str, &str)> = at.and_then(|at| out.get(at)).map(|held| held.attrs.iter().collect()).unwrap_or_default();
    let held = pairs.len();
    for (name, p) in SAID {
        if let Some(text) = style.own(Kind::Graphic, p)
            && !pairs.iter().any(|(have, _)| *have == name)
        {
            pairs.push((name, text));
        }
    }
    let added = pairs.get(held..).unwrap_or_default();
    r.take_items(2usize.saturating_mul(added.len()).saturating_add(if at.is_some() { 0 } else { cost::HELD }))?;
    r.take_bytes(added.iter().map(|(name, value)| name.len() + value.len()).fold(0usize, usize::saturating_add))?;
    let attrs = RawAttrs::from_pairs(pairs);
    let stamp = Value::HatchFill.stamp(sheet);
    match at.and_then(|at| out.get_mut(at)) {
        Some(found) => (found.attrs, found.stamp) = (attrs, stamp),
        None => out.push(Held { group: HeldGroup::Fill, stamp, attrs, kept: diacraft_doc::Passthrough::new() }),
    }
    Ok(())
}
