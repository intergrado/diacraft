//! The figure of a built-in master, and which of its parts meet: where a theme rounds each path of a figure by itself, a gap shows at a corner beside which another
//! part stands (`docs/commands/themes.md`). A part is a shape of the master, and a shape of several paths meets itself. The edges of a line that is drawn as an area meet across it.
//!
//! The figure is measured at the size that it has on a page with no drawing scale: on a scaled page the radius, which is in drawing units, is too small to see beside it. A `Geometry` section
//! that is hidden draws nothing and is no part. **The UML masters are judged by a wider test** ([`is_square_notation`]), and of a master that stays sharp under every theme (`sharp.rs`) every part
//! is squared, whatever it meets.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Master};

use super::drawn::{Drawn, Gap, Part};
use super::sharp::stays_sharp;
use super::work_left::WorkLeft;
use crate::stencil::catalogue::bundled_identities::is_bundled;
use crate::stencil::known_master;

/// Which parts of a master's figure meet another part, and which are shades of their group.
#[derive(Debug, Default)]
pub(super) struct Figure {
    /// The places among the master's shapes of those that a theme rounds through the master and that hold no `Rounding`.
    pub(super) through_master: BTreeSet<Vec<u32>>,
    /// The places of those whose instance a theme rounds where the instance links the `Theme` style itself: the file's own reader looks at that link before the master's cells, so a 0 that the
    /// master holds does not count there.
    pub(super) by_instance: BTreeSet<Vec<u32>>,
    /// The places of the members whose fill is a shade of their group's, which a gradient of the theme is not to cover (`shades.rs`).
    pub(super) shades: BTreeSet<Vec<u32>>,
}

impl Figure {
    /// The figure of master `master`, whose shapes are to follow the style `theme`: no part of it meets another where the master is no built-in one, and where the figure is past what is measured.
    pub(super) fn of(doc: &Document, master: u32, theme: u32, left: &mut WorkLeft) -> Figure {
        let Some(held) = doc.master(master) else { return Figure::default() };
        let Some(wide) = is_square_notation(held) else { return Figure::default() };
        crate::theme::apply::note_figure();
        left.next_figure();
        if known_master(held).is_some_and(|(_, spec)| stays_sharp(spec.id)) {
            return Drawn::of(doc, master, theme, wide, left).map(|drawn| Figure::of_all(&drawn.parts)).unwrap_or_default();
        }
        Drawn::of(doc, master, theme, wide, left).and_then(|drawn| Figure::of_gaps(&drawn.parts, &drawn.gaps(wide, left)?, left)).unwrap_or_default()
    }

    /// Every part that a theme would round, one that a menu may give a corner too, and those that are shades.
    fn of_all(parts: &[Part]) -> Figure {
        let places = |takes: fn(&Part) -> bool| parts.iter().filter(|part| takes(part)).map(|part| part.path.clone()).collect();
        Figure {
            through_master: places(|part| part.follows),
            by_instance: places(|part| part.may_follow && !part.group),
            shades: places(|part| part.shade),
        }
    }

    /// The parts at which the `gaps` show, and those that are shades; `None` for a figure that is past what is measured.
    fn of_gaps(parts: &[Part], gaps: &[Gap], left: &mut WorkLeft) -> Option<Figure> {
        let shades = parts.iter().filter(|part| part.shade).map(|part| part.path.clone()).collect();
        let mut figure = Figure { shades, ..Figure::default() };
        for gap in gaps {
            let (Some(cut), Some(beside)) = (parts.get(gap.cut), parts.get(gap.beside)) else { continue };
            if cut.follows && !(gap.twins && beside.follows) {
                figure.through_master.extend([cut, beside].into_iter().filter(|part| part.follows).map(|part| part.path.clone()));
            }
            if cut.may_follow && !(gap.twins && beside.may_follow && !beside.group) {
                figure.by_instance.insert(cut.path.clone());
                if beside.may_follow && !cut.group {
                    figure.by_instance.insert(beside.path.clone());
                }
            }
        }
        figure.square_twins(parts, gaps, left)?;
        Some(figure)
    }

    /// Two paths that are one outline drawn twice leave no gap while both are rounded or both are square: where one is squared for another part, the other is too, such as the body that lies behind a
    /// symbol's outline.
    fn square_twins(&mut self, parts: &[Part], gaps: &[Gap], left: &mut WorkLeft) -> Option<()> {
        left.charge(gaps.len())?;
        let mut twins: Vec<(usize, usize)> =
            gaps.iter().filter(|gap| gap.twins && gap.cut != gap.beside).flat_map(|gap| [(gap.cut, gap.beside), (gap.beside, gap.cut)]).collect();
        twins.sort_unstable();
        twins.dedup();
        spread(&mut self.through_master, parts, &twins, |part| part.follows, left)?;
        spread(&mut self.by_instance, parts, &twins, |part| part.may_follow && !part.group, left)
    }
}

/// Squares the twins of the parts that are `squared`, and the twins of those, where a theme `rounds` them. `twins` holds each pair both ways round and in order, so that each part and each pair is
/// looked at once.
fn spread(
    squared: &mut BTreeSet<Vec<u32>>,
    parts: &[Part],
    twins: &[(usize, usize)],
    rounds: impl Fn(&Part) -> bool,
    left: &mut WorkLeft,
) -> Option<()> {
    if twins.is_empty() {
        return Some(());
    }
    left.charge(parts.len())?;
    let mut to_look_at: Vec<usize> = parts.iter().enumerate().filter(|(_, part)| squared.contains(&part.path)).map(|(at, _)| at).collect();
    while let Some(one) = to_look_at.pop() {
        let first = twins.partition_point(|(cut, _)| *cut < one);
        for (_, beside) in twins.iter().skip(first).take_while(|(cut, _)| *cut == one) {
            left.charge(1)?;
            let other = parts.get(*beside)?;
            if rounds(other) && squared.insert(other.path.clone()) {
                to_look_at.push(*beside);
            }
        }
    }
    Some(())
}

/// Whether the notation of the master draws every corner of a figure of parts square, so that parts that touch anywhere are squared: a master of a UML stencil that is no routed connector, whose bends
/// a theme rounds. Its hidden sections count too, since a person may show them. `None` for a master that is not DiaCraft's own.
fn is_square_notation(master: &Master) -> Option<bool> {
    match known_master(master) {
        Some((_, spec)) => Some(spec.id.starts_with("uml-") && (spec.is_fixed_1d() || !spec.is_connector())),
        None => is_bundled(master).then_some(false),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/theme/masters/figure/tests.rs"]
mod tests;
