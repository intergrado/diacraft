//! What the shapes of a page paint where words lie on them: the figure of one shape ([`Figure`]), and those of a shape and all its members from the lowest up ([`Figures`]).
//!
//! The words of a group lie on its members, which are looked at from the topmost down until one hides the rest. The words of a member, or of an item of a container, lie on what is painted before them.
//! A thousand members of one group ask that of the same group, so the answer is found once for the group and kept for the reading ([`KeptFigures`]).
//!
//! **Cost.** At most [`MAX_MEMBERS`] members and [`MAX_ROWS`] rows of their outlines are looked at for one shape. What lies past them is not known, and a reading finds no more than `MAX_FOUND`
//! members and rows in all.

mod figure;
mod kept_figures;
mod painted;

pub(crate) use figure::{Figure, Seen, TooLong, frame_of};
pub(crate) use kept_figures::KeptFigures;
pub(crate) use painted::Painted;

use std::collections::HashMap;

use diacraft_doc::{MAX_SHAPE_DEPTH, Member, ShapeRef, ShapeType};
use kurbo::Affine;

use crate::cells::own_drawing::OwnDrawing;
use crate::cells::read::{Cx, sheet_of};
use crate::frames::frame::local_transform;

/// The most members of a shape, at any depth, that are looked at.
pub(crate) const MAX_MEMBERS: usize = 4_096;

/// The most rows of outlines that are built for one shape and its members.
pub(crate) const MAX_ROWS: usize = 65_536;

/// A part of what a shape draws.
pub(crate) enum Part {
    /// Its own figure.
    Figure,
    Member(ShapeRef),
}

/// What a shape of a page and its members paint, from the lowest up.
#[derive(Default)]
pub(crate) struct Figures {
    painted: Vec<Painted>,
    /// How many are painted before each of the shapes.
    before: HashMap<ShapeRef, usize>,
    /// Whether there is more than is looked at.
    is_cut: bool,
    /// The members and the rows that it took.
    weight: usize,
}

impl Figures {
    fn of(cx: &Cx<'_, '_>, outermost: &ShapeRef) -> Figures {
        let mut found = Figures::default();
        let mut rows_left = MAX_ROWS;
        // The last is looked at first.
        let mut next = vec![(Part::Member(outermost.clone()), outermost.clone(), Affine::IDENTITY)];
        while let Some((part, of, frame)) = next.pop() {
            match part {
                Part::Member(at) if found.before.len() < MAX_MEMBERS => {
                    found.before.insert(at.clone(), found.painted.len());
                    if is_drawn(cx, &at) {
                        let frame = frame * local_transform(cx, &sheet_of(&at));
                        next.extend(parts_of(cx, &at).into_iter().rev().map(|part| (part, at.clone(), frame)));
                    }
                }
                Part::Member(_) => found.is_cut = true,
                Part::Figure => match Figure::of(cx, outermost.owner, &of, &mut rows_left) {
                    Ok(figure) => found.painted.extend(figure.map(|figure| Painted::new(figure, frame))),
                    Err(TooLong) => found.is_cut = true,
                },
            }
            if found.is_cut {
                break;
            }
        }
        found.weight = found.before.len() + (MAX_ROWS - rows_left);
        found
    }

    /// What is painted before the shape at `at`, one of them. `None` where it is not known.
    pub(crate) fn before(&self, at: &ShapeRef) -> Option<&[Painted]> {
        self.painted.get(..*self.before.get(at)?)
    }

    /// All that is painted. `None` where it is not known.
    pub(crate) fn all(&self) -> Option<&[Painted]> {
        (!self.is_cut).then_some(&self.painted)
    }
}

/// What the shape at `at` draws, from the lowest up: its members, and its own figure where its `DisplayMode` puts it.
pub(crate) fn parts_of(cx: &Cx<'_, '_>, at: &ShapeRef) -> Vec<Part> {
    let Some(shape) = cx.res.shape(at) else { return Vec::new() };
    let may_have_members = !shape.children.is_empty() || shape.master.is_some() || shape.master_shape.is_some();
    if !may_have_members {
        return vec![Part::Figure];
    }
    let members = if at.path.len() < MAX_SHAPE_DEPTH { cx.res.effective_members(at).unwrap_or_default() } else { Vec::new() };
    let members = members.into_iter().map(|member| match member {
        Member::Local(at) | Member::Omitted(at) => Part::Member(at),
    });
    let (behind, in_front) = OwnDrawing::of(cx.num_or(&sheet_of(at), "DisplayMode", 2.0)).behind_and_in_front();
    let figure = |is_there: bool| is_there.then_some(Part::Figure);
    figure(behind).into_iter().chain(members).chain(figure(in_front)).collect()
}

/// Whether the shape at `at` is one that is drawn: no deleted one and no guide.
pub(crate) fn is_drawn(cx: &Cx<'_, '_>, at: &ShapeRef) -> bool {
    cx.res.shape(at).is_some_and(|shape| !shape.del && shape.kind != ShapeType::Guide)
}
