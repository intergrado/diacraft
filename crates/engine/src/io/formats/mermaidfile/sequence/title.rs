//! The title of a sequence diagram: a text with no line and no fill, in bold 12 point letters, over everything else and in the middle of the drawing.

use std::sync::Arc;

use diacraft_mermaid::Sequence;
use diacraft_text::style;

use super::maker::Maker;
use super::plan::{HEAD_POINTS, Plan};
use super::rows::FIGURE;
use super::widths;
use crate::graphpage::LABEL_SPACE;
use crate::graphpage::cells::put;
use crate::graphpage::instances::Unmade;
use crate::graphpage::lettering::{Letters, Ruler, keep_lines, paragraphs};
use crate::graphpage::node::pin;
use crate::stencil::plain;

/// The title's lower edge stands this far above everything else.
const GAP: f64 = 0.15;

/// Makes the title of `sequence`, if it has one.
pub(super) fn make(maker: &mut Maker, sequence: &Sequence, plan: &Plan, ruler: &mut Ruler) -> Result<(), Unmade> {
    let Some(title) = &sequence.heading else { return Ok(()) };
    let letters = Letters { size: HEAD_POINTS, style: style::BOLD, ..Letters::USUAL };
    let (width, height) = ruler.size(&paragraphs(title), &letters);
    let size = (width + 2.0 * LABEL_SPACE.0, height + 2.0 * LABEL_SPACE.1);
    let mut shape = maker.boxed(title, &letters, size)?;
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["LinePattern", "FillPattern"] {
        put(sheet, name, plain(0.0));
    }
    keep_lines(&mut shape);
    let mut measure = |text: &str, points: f64| ruler.size(&paragraphs(text), &Letters { size: points, ..Letters::USUAL });
    let (left, right) = widths::extent(sequence, &mut measure, plan);
    // Every head stands in the first row, and an actor's figure over it.
    let figure = if sequence.participants.iter().any(|participant| participant.is_actor) { FIGURE } else { 0.0 };
    pin(&mut shape, maker.at(f64::midpoint(left, right), -(plan.head + figure + GAP + size.1 / 2.0)));
    maker.push(shape);
    Ok(())
}
