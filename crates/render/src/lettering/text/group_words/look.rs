//! One look at the members of a group, from the topmost down.

use diacraft_calc::Rgb;
use diacraft_color::{Rgba, colour_between};
use diacraft_doc::{MAX_SHAPE_DEPTH, Member, Owner, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::{combined_fill, even_odd_contains};
use kurbo::{Affine, Point, Rect, Shape as _, Size};

use super::Place;
use crate::cells::geometry;
use crate::cells::layers::{Verdict, members_of};
use crate::cells::own_drawing::OwnDrawing;
use crate::cells::read::{Cx, sheet_of};
use crate::cells::style::{FillLook, Looks};
use crate::frames::frame::local_transform;

/// The most members of a group, at any depth, that are looked at from the topmost down. What lies under the words behind them is not known.
pub(super) const MAX_MEMBERS: usize = 4_096;

/// The most rows of outlines that are built for the words of one group.
pub(super) const MAX_ROWS: usize = 65_536;

/// One look at the members of a group.
pub(super) struct Look<'l, 'a, 'c> {
    cx: &'l Cx<'a, 'c>,
    owner: Owner,
    places: Vec<Place>,
    members_left: usize,
    rows_left: usize,
}

/// What is still to be looked at, the last first: a shape with its members, or a shape's own figure. Each has the frame's way to the group's.
enum Next {
    Shape(ShapeRef, Affine),
    Figure(ShapeRef, Affine),
}

impl<'l, 'a, 'c> Look<'l, 'a, 'c> {
    pub(super) fn new(cx: &'l Cx<'a, 'c>, owner: Owner, places: Vec<Place>) -> Look<'l, 'a, 'c> {
        Look { cx, owner, places, members_left: MAX_MEMBERS, rows_left: MAX_ROWS }
    }

    /// Looks at the group at `at`, whose own figure is painted where `drawing` says: over its members or, with the words, behind them.
    pub(super) fn at(&mut self, at: &ShapeRef, drawing: OwnDrawing) {
        let mut next = Vec::new();
        if drawing == OwnDrawing::InFront {
            self.queue_members(&mut next, at, Affine::IDENTITY);
        }
        next.push(Next::Figure(at.clone(), Affine::IDENTITY));
        while let Some(step) = next.pop() {
            if self.places.iter().all(Place::settled) {
                return;
            }
            match step {
                Next::Shape(at, parent) => self.enter(&mut next, at, parent),
                Next::Figure(at, frame) => self.figure(&at, frame),
            }
        }
    }

    /// Puts the members of the shape at `at` before what is still to be looked at, the topmost first. One more than the limit is put there, for the look to find that it is past it.
    fn queue_members(&mut self, next: &mut Vec<Next>, at: &ShapeRef, frame: Affine) {
        let Some(shape) = self.cx.res.shape(at) else { return };
        if at.path.len() >= MAX_SHAPE_DEPTH || (shape.children.is_empty() && shape.master.is_none() && shape.master_shape.is_none()) {
            return;
        }
        let members = self.cx.res.effective_members(at).unwrap_or_default();
        let past = members.len().saturating_sub(self.members_left.saturating_add(1));
        next.extend(members.into_iter().skip(past).map(|member| match member {
            Member::Local(at) | Member::Omitted(at) => Next::Shape(at, frame),
        }));
    }

    fn enter(&mut self, next: &mut Vec<Next>, at: ShapeRef, parent: Affine) {
        if self.members_left == 0 {
            self.lose_sight();
            return;
        }
        self.members_left -= 1;
        let cx = self.cx;
        let Some(shape) = cx.res.shape(&at).filter(|shape| !shape.del && shape.kind != ShapeType::Guide) else { return };
        let sheet = sheet_of(&at);
        let frame = parent * local_transform(cx, &sheet);
        let has_members = !shape.children.is_empty() || shape.master.is_some() || shape.master_shape.is_some();
        let drawing = if has_members { OwnDrawing::of(cx.num_or(&sheet, "DisplayMode", 2.0)) } else { OwnDrawing::InFront };
        // What is queued last is looked at first.
        match drawing {
            OwnDrawing::InFront => {
                self.queue_members(next, &at, frame);
                next.push(Next::Figure(at, frame));
            }
            OwnDrawing::Behind => {
                next.push(Next::Figure(at.clone(), frame));
                self.queue_members(next, &at, frame);
            }
            OwnDrawing::Hidden => self.queue_members(next, &at, frame),
        }
    }

    /// Lays what the shape at `at` paints itself behind what is seen at each place it covers.
    fn figure(&mut self, at: &ShapeRef, frame: Affine) {
        let cx = self.cx;
        let sheet = sheet_of(at);
        let size = Size::new(cx.num(&sheet, "Width"), cx.num(&sheet, "Height"));
        let own = Rect::from_origin_size(Point::ORIGIN, size).abs();
        let under = self.places_near(own, frame.inverse());
        if under.is_empty() {
            return;
        }
        let verdict = self.verdict(&sheet);
        if !verdict.drawn {
            return;
        }
        let who = || String::from("a member under the words of its group");
        let fill = Looks::fill(cx, &sheet, verdict.colour.as_ref(), &who);
        let is_picture = cx.res.shape(at).is_some_and(|shape| shape.kind == ShapeType::Foreign);
        if !is_picture && fill == FillLook::None {
            return;
        }
        let Some(built) = geometry::build(cx, &sheet, size, self.rows_left, &who) else {
            self.lose_sight();
            return;
        };
        self.rows_left = self.rows_left.saturating_sub(built.rows);
        let outline = combined_fill(built.sections.iter().map(|section| (&section.fill, section.flags)));
        let colour = one_colour(&fill);
        // A small mark in a large frame is asked only for the places in its own box.
        let drawn = outline.bounding_box();
        for (n, local) in under {
            let in_the_picture = is_picture && own.contains(local);
            if !in_the_picture && !(drawn.contains(local) && even_odd_contains(&outline, local)) {
                continue;
            }
            let Some(place) = self.places.get_mut(n) else { continue };
            match colour.filter(|_| !in_the_picture) {
                Some(colour) => place.lay(colour),
                None => place.unknown = true,
            }
        }
    }

    /// The places that are not settled and lie in the frame `own` of a shape or near it, each with its number and where `to_shape` puts it. A figure may reach past its frame by half the frame's
    /// size and still be found.
    fn places_near(&self, own: Rect, to_shape: Affine) -> Vec<(usize, Point)> {
        let near = own.inflate(own.width() / 2.0, own.height() / 2.0);
        (0..)
            .zip(&self.places)
            .filter(|(_, place)| !place.settled())
            .map(|(n, place)| (n, to_shape * place.at))
            .filter(|(_, at)| at.is_finite() && near.contains(*at))
            .collect()
    }

    /// What the layers of the page make of the shape, as the screen shows it.
    fn verdict(&self, sheet: &SheetRef) -> Verdict {
        let members = members_of(self.cx, sheet);
        match self.owner {
            Owner::Page(page) if !members.is_empty() => self.cx.layers_of(page).verdict(&members, false),
            _ => Verdict::PLAIN,
        }
    }

    /// What is not settled yet stays unknown.
    fn lose_sight(&mut self) {
        for place in self.places.iter_mut().filter(|place| !place.settled()) {
            place.unknown = true;
        }
    }

    /// The colours seen at the places, or none where more than half of them are not known.
    pub(super) fn grounds(&self) -> Vec<Rgb> {
        let known: Vec<Rgb> = self.places.iter().filter_map(Place::ground).collect();
        if known.len() * 2 < self.places.len() { Vec::new() } else { known }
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
