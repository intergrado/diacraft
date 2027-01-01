//! Which parts of a lane or of a table with a title the fill reaches. draw.io fills the title with `fillColor` and the body with `swimlaneFillColor`, or not at
//! all; a shape here has one fill, and each section says whether it takes it.

use super::{Ctx, Family, Path, figures, orient_all};
use crate::style::{Key, Paints};

/// The parts the fill reaches.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Reach {
    Whole,
    Title,
    Body,
}

/// What the fill of a lane or of a table with a title is, and what it reaches.
#[derive(Clone, Copy, Debug)]
pub(in crate::model) struct Parts {
    pub(in crate::model) reach: Reach,
    /// The paints with the shape's one fill: the title's colour, or the body's, with no gradient, where only the body has one.
    pub(in crate::model) paints: Paints,
    /// The body's colour is another than the title's and is not shown.
    pub(in crate::model) lost: bool,
}

impl Parts {
    /// Of the lane or the table `ctx` whose colours are `paints`; `None` for every other shape.
    pub(in crate::model) fn of(family: Family, ctx: &Ctx<'_>, paints: Paints) -> Option<Parts> {
        let style = ctx.style;
        let lane = family == Family::Swimlane;
        if !lane && style.text(Key::Shape) != Some("table") {
            return None;
        }
        let (w, h) = ctx.frame();
        let across = if style.flag(Key::Horizontal) { h } else { w };
        // A table with no `startSize` has no title.
        let start = if lane { style.header_size() } else { style.num(Key::StartSize).unwrap_or(0.0) }.max(0.0);
        let keep = |reach| Parts { reach, paints, lost: false };
        let body_only = |colour| Parts { reach: Reach::Body, paints: Paints { fill: Some(colour), gradient: None, ..paints }, lost: false };
        // A part that is not there has no say: a table with no title, or with no room below it, is filled whole.
        if !lane && (start == 0.0 || start >= across) {
            return Some(keep(Reach::Whole));
        }
        // A lane with no title is all body, and one with no room below its title is all title.
        if start == 0.0 {
            return Some(paints.swimlane_fill.map_or_else(|| keep(Reach::Title), body_only));
        }
        if start >= across {
            return Some(keep(Reach::Title));
        }
        Some(match (paints.fill, paints.swimlane_fill) {
            (Some(title), Some(body)) if title == body => keep(Reach::Whole),
            (Some(_), Some(_)) => Parts { lost: true, ..keep(Reach::Title) },
            (Some(_), None) => keep(Reach::Title),
            (None, Some(body)) => body_only(body),
            (None, None) => keep(if lane { Reach::Title } else { Reach::Whole }),
        })
    }
}

/// The sections `paths` of the lane or table as the fill reaches them: a lane's header takes none where the body alone has the fill, and a table whose fill reaches one part has that
/// part and the box, in place of the box.
pub(in crate::model) fn reached(mut paths: Vec<Path>, family: Family, ctx: &Ctx<'_>, flip: (bool, bool), reach: Reach) -> Vec<Path> {
    if family == Family::Swimlane {
        if let Some(header) = paths.first_mut().filter(|_| reach == Reach::Body) {
            header.fill = false;
        }
    } else if reach != Reach::Whole {
        paths = figures::lane::table_part(ctx.style, &ctx.sides(), ctx.frame(), reach == Reach::Title);
        orient_all(&mut paths, ctx, flip);
    }
    paths
}
