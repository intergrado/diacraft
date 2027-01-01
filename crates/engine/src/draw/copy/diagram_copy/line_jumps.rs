//! The line jumps of a page as draw.io's keys, backwards. draw.io draws a jump only on a connector with a `jumpStyle`, over the connectors drawn before it. A connector that draws a
//! jump says so, and on a page whose rule is draw.io's own ("the connector drawn later jumps") so does one that has none now but would.

use diacraft_doc::Owner;

use super::PX;
use super::shape::{Mapper, Place};
use crate::draw::{CrossedJumps, JumpSettings, crossed_jumps};

/// The `LineJumpCode` that is draw.io's rule.
const LATER_JUMPS: u32 = 4;
/// The `jumpSize` draw.io has with no key.
const USUAL_SIZE: f64 = 6.0;
/// The `ConLineRouteExt` of a curved connector.
const CURVED: f64 = 2.0;

/// A page's rule for its jumps and the jumps its routes carry, found once for a page.
pub(super) struct PageJumps {
    settings: JumpSettings,
    crossed: CrossedJumps,
}

/// What the writer knows of one connector of a page whose jumps are on.
struct Said {
    jump_style: Option<&'static str>,
    size: f64,
    no_jump: bool,
    /// It carries a jump over a connector drawn after it, which the file cannot say.
    lost: bool,
}

impl PageJumps {
    fn of(mapper: &Mapper<'_, '_>, page: u32) -> PageJumps {
        let reader = mapper.reader;
        PageJumps { settings: JumpSettings::of_page(reader, page), crossed: crossed_jumps(reader.doc(), reader, page) }
    }

    /// The jumps are off and no connector chooses one: draw.io is told nothing.
    fn off(&self) -> bool {
        self.settings.code == 0 && !self.crossed.chosen
    }
}

/// Puts the jump keys of the connector of `place` on `style`; `glued` says whether an end of it is glued.
pub(super) fn keys(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, glued: bool, style: &mut Vec<(&'static str, String)>) {
    let Some(said) = said(mapper, place, glued) else { return };
    if said.lost {
        mapper.count("drawio_write_jump_dropped", place.shape);
    }
    if let Some(word) = said.jump_style {
        style.push(("jumpStyle", word.to_owned()));
        if (said.size - USUAL_SIZE).abs() > 0.5 {
            style.push(("jumpSize", mapper.page.paper.number(said.size)));
        }
    }
    if said.no_jump {
        style.push(("noJump", "1".to_owned()));
    }
}

fn said(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, glued: bool) -> Option<Said> {
    let Owner::Page(page) = place.node.at().owner else { return None };
    if mapper.line_jumps.is_none() {
        mapper.line_jumps = Some(PageJumps::of(mapper, page));
    }
    let jumps = mapper.line_jumps.as_ref()?;
    if jumps.off() {
        return None;
    }
    let settings = jumps.settings;
    let jumped = jumps.crossed.jumped.get(&place.shape.id).copied();
    let own = mapper.n(&place.sheet, "ConLineJumpCode").round();
    let takes_part = glued || mapper.reader.is_routed(&place.sheet);
    let would = settings.code == LATER_JUMPS && takes_part && jumped.is_none() && ![1.0, 3.0, 4.0].contains(&own);
    let writes = jumped.map_or(would, |jumped| jumped.earlier);
    let curved = mapper.n(&place.sheet, "ConLineRouteExt") == CURVED;
    Some(Said {
        jump_style: writes.then(|| word(mapper.n(&place.sheet, "ConLineJumpStyle"), settings.style)),
        size: size(mapper, place, settings, jumped.is_some_and(|jumped| jumped.upright)),
        no_jump: settings.code == LATER_JUMPS && takes_part && own == 4.0 && !curved,
        lost: jumped.is_some_and(|jumped| jumped.later),
    })
}

/// draw.io's word for the look of a jump: the connector's own `ConLineJumpStyle`, or the page's where it has none.
fn word(own: f64, page: u32) -> &'static str {
    let style = if own.round() == 0.0 { f64::from(page) } else { own.round() };
    if style == 2.0 {
        "gap"
    } else if style == 3.0 {
        "sharp"
    } else {
        "arc"
    }
}

/// The `jumpSize` that gives the page's chord on the connector's line (S-R70: the chord is the size less 2 and the width twice), a whole number and 1 at the least.
fn size(mapper: &Mapper<'_, '_>, place: &Place<'_, '_>, settings: JumpSettings, upright: bool) -> f64 {
    let (spacing, factor) = if upright { (settings.spacing.1, settings.factor.1) } else { (settings.spacing.0, settings.factor.0) };
    let weight = mapper.n(&place.sheet, "LineWeight");
    let width = mapper.page.paper.px(weight.max(0.0));
    (spacing * factor * PX + 2.0 - 2.0 * width).round().max(1.0)
}
