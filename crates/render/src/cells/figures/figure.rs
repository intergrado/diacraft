//! What one shape paints itself where words lie on it.

use diacraft_color::{Rgba, colour_between};
use diacraft_doc::{Owner, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::{combined_fill, even_odd_contains};
use kurbo::{BezPath, Point, Rect, Shape as _, Size};

use crate::cells::geometry;
use crate::cells::layers::{LayerRule, Verdict, members_of};
use crate::cells::read::{Cx, sheet_of};
use crate::cells::style::{FillLook, Looks};

/// The outline of a shape has more rows than are looked at.
#[derive(Debug)]
pub(crate) struct TooLong;

/// What is seen of a figure at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Seen {
    /// It paints nothing there.
    Nothing,
    Colour(Rgba),
    /// It paints what is no one colour: a hatch, a master as the pattern or a picture.
    NoOneColour,
}

/// What a shape paints itself, in its own frame.
pub(crate) struct Figure {
    outline: BezPath,
    /// The box round the outline: a small mark in a large frame is asked only for the places in it.
    drawn: Rect,
    /// The frame of a picture.
    picture: Option<Rect>,
    /// The colour that its fill counts as.
    colour: Option<Rgba>,
}

impl Figure {
    /// What the shape at `at` paints, which `owner` shows: `None` for nothing. The rows of its outline are taken from `rows_left`.
    pub(crate) fn of(cx: &Cx<'_, '_>, owner: Owner, at: &ShapeRef, rows_left: &mut usize) -> Result<Option<Figure>, TooLong> {
        let sheet = sheet_of(at);
        let verdict = verdict(cx, owner, &sheet);
        if !verdict.drawn {
            return Ok(None);
        }
        let who = || String::from("a shape under words");
        let fill = Looks::fill(cx, &sheet, verdict.colour.as_ref(), &who);
        let is_picture = cx.res.shape(at).is_some_and(|shape| shape.kind == ShapeType::Foreign);
        if !is_picture && fill == FillLook::None {
            return Ok(None);
        }
        let built = geometry::build(cx, &sheet, size_of(cx, &sheet), *rows_left, &who).ok_or(TooLong)?;
        *rows_left = rows_left.saturating_sub(built.rows);
        let outline = combined_fill(built.sections.iter().map(|section| (&section.fill, section.flags)));
        Ok(Some(Figure { drawn: outline.bounding_box(), outline, picture: is_picture.then(|| frame_of(cx, &sheet)), colour: one_colour(&fill) }))
    }

    /// The box round all of it, in its frame.
    pub(super) fn bounds(&self) -> Rect {
        self.picture.map_or(self.drawn, |frame| frame.union(self.drawn))
    }

    /// What is seen of it at `place` of its frame.
    pub(crate) fn at(&self, place: Point) -> Seen {
        if self.picture.is_some_and(|frame| frame.contains(place)) {
            return Seen::NoOneColour;
        }
        if !self.drawn.contains(place) || !even_odd_contains(&self.outline, place) {
            return Seen::Nothing;
        }
        self.colour.map_or(Seen::NoOneColour, Seen::Colour)
    }
}

/// The frame of the shape with the cells `sheet`, in itself.
pub(crate) fn frame_of(cx: &Cx<'_, '_>, sheet: &SheetRef) -> Rect {
    Rect::from_origin_size(Point::ORIGIN, size_of(cx, sheet)).abs()
}

fn size_of(cx: &Cx<'_, '_>, sheet: &SheetRef) -> Size {
    Size::new(cx.num(sheet, "Width"), cx.num(sheet, "Height"))
}

/// What the layers of the page make of a shape, as the screen shows it.
fn verdict(cx: &Cx<'_, '_>, owner: Owner, sheet: &SheetRef) -> Verdict {
    let members = members_of(cx, sheet);
    match owner {
        Owner::Page(page) if !members.is_empty() => cx.layers_of(page).verdict(&members, LayerRule::Visible),
        _ => Verdict::PLAIN,
    }
}

/// The colour that a fill counts as: a gradient as the one at its middle, as for the words of any other shape. `None` for a hatch and for a master as the pattern, which are no one colour.
fn one_colour(fill: &FillLook) -> Option<Rgba> {
    match fill {
        FillLook::None => Some(Rgba::TRANSPARENT),
        FillLook::Solid(colour) => Some(*colour),
        FillLook::Gradient(spec) => {
            let mut stops = spec.stops.clone();
            stops.sort_by(|a, b| a.pos.total_cmp(&b.pos));
            Some(colour_between(&stops, |stop| (stop.pos, stop.color), 0.5))
        }
        FillLook::Pattern { .. } | FillLook::Custom { .. } => None,
    }
}
