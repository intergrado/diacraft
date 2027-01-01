//! One look at what lies under words: the members of a group from the topmost down, and what is painted before a member of a group or an item of a container.

use diacraft_calc::Rgb;
use diacraft_doc::{Owner, ShapeRef};
use kurbo::{Affine, Point, Rect};

use super::Place;
use crate::cells::figures::{Figure, MAX_MEMBERS, MAX_ROWS, Painted, Part, TooLong, frame_of, is_drawn, parts_of};
use crate::cells::own_drawing::OwnDrawing;
use crate::cells::read::{Cx, sheet_of};
use crate::frames::frame::local_transform;

/// The most containers of one shape, each in the next or beside it, that are looked at.
const MAX_HOLDERS: usize = 16;

/// One look at what lies under the words of a shape.
pub(super) struct Look<'l, 'a, 'c> {
    cx: &'l Cx<'a, 'c>,
    owner: Owner,
    places: Vec<Place>,
    members_left: usize,
    rows_left: usize,
}

/// What is still to be looked at, the last first: a part of the shape named, with the way from the shape's frame to that of the words.
type Next = (Part, ShapeRef, Affine);

impl<'l, 'a, 'c> Look<'l, 'a, 'c> {
    pub(super) fn new(cx: &'l Cx<'a, 'c>, owner: Owner, places: Vec<Place>) -> Look<'l, 'a, 'c> {
        Look { cx, owner, places, members_left: MAX_MEMBERS, rows_left: MAX_ROWS }
    }

    /// Looks at the group at `at`, whose own figure is painted where `drawing` says: over its members or, with the words, behind them.
    pub(super) fn at(&mut self, at: &ShapeRef, drawing: OwnDrawing) {
        let mut next: Vec<Next> = Vec::new();
        if drawing == OwnDrawing::InFront {
            self.queue(&mut next, at, Affine::IDENTITY);
        } else {
            next.push((Part::Figure, at.clone(), Affine::IDENTITY));
        }
        while let Some((part, of, frame)) = next.pop() {
            if self.places.iter().all(Place::settled) {
                return;
            }
            match part {
                Part::Member(at) => self.enter(&mut next, &at, frame),
                Part::Figure => self.figure(&of, Some(frame)),
            }
        }
    }

    /// Looks at what the shape at `at` paints itself. Whether that hides what lies behind it from the larger part of its words, or is no one colour there.
    pub(super) fn stands_on_its_own_figure(&mut self, at: &ShapeRef, whole_outline: bool) -> bool {
        self.figure(at, (!whole_outline).then_some(Affine::IDENTITY));
        self.places.iter().filter(|place| place.settled()).count() * 2 >= self.places.len()
    }

    /// Whether the shape paints at least half the places, or the places under the words could not be found.
    pub(super) fn lies_on_its_own_figure(&mut self, at: &ShapeRef) -> bool {
        self.figure(at, None);
        self.places.iter().filter(|place| place.covered()).count() * 2 >= self.places.len()
    }

    /// Looks at what is painted before the shape at `at`, which was looked at itself: in the outermost group it is in, and by the lists and the containers that hold it or that group. Whether the words
    /// lie on any of it, or `None` if that is not known.
    pub(super) fn behind(&mut self, at: &ShapeRef) -> Option<bool> {
        let cx = self.cx;
        let outermost = outermost_of(at)?;
        let above = (1..=at.path.len()).rev().filter_map(|depth| Some(ShapeRef { owner: at.owner, path: at.path.get(..depth)?.to_vec() }));
        let to_page = above.fold(Affine::IDENTITY, |way, shape| local_transform(cx, &sheet_of(&shape)) * way);
        let mut found = false;
        if at.path.len() > 1 {
            let figures = cx.figures.of(cx, &outermost);
            let painted = figures.as_ref().and_then(|figures| figures.before(at))?;
            found |= self.lay(painted, to_page);
        }
        for holder in self.holders(at, &outermost) {
            let figures = cx.figures.of(cx, &holder);
            let painted = figures.as_ref().and_then(|figures| figures.all())?;
            found |= self.lay(painted, to_page);
        }
        Some(found)
    }

    /// The shapes of the page that hold the shape at `at`, or `outermost`, which it is in, as a list or a container, and those that hold these: such as are painted before it, the topmost first.
    fn holders(&self, at: &ShapeRef, outermost: &ShapeRef) -> Vec<ShapeRef> {
        let mut found: Vec<ShapeRef> = Vec::new();
        let mut asked = vec![at.clone(), outermost.clone()];
        while let Some(held) = asked.pop() {
            for holder in self.cx.holders(&sheet_of(&held)) {
                let Some(whole) = outermost_of(&holder).filter(|whole| whole.owner == at.owner && whole.path < outermost.path) else { continue };
                if found.len() < MAX_HOLDERS && !found.contains(&whole) {
                    found.push(whole.clone());
                    asked.extend([holder, whole]);
                }
            }
        }
        found.sort_by(|a, b| b.path.cmp(&a.path));
        found
    }

    /// Lays what is `painted`, the lowest first, behind what is seen at each place. Whether any of it is seen there.
    fn lay(&mut self, painted: &[Painted], to_page: Affine) -> bool {
        let on_page: Vec<Point> = self.places.iter().map(|place| to_page * place.at).collect();
        let Some(area) = on_page.iter().map(|at| Rect::from_points(*at, *at)).reduce(|area, at| area.union(at)) else { return false };
        let mut found = false;
        for one in painted.iter().rev().filter(|one| one.is_near(area)) {
            for (place, at) in self.places.iter_mut().zip(&on_page).filter(|(place, _)| !place.settled()) {
                found |= place.see(one.at(*at));
            }
            if self.places.iter().all(Place::settled) {
                break;
            }
        }
        found
    }

    /// Puts the parts of the shape at `at` before what is still to be looked at, the topmost first. Of very many a few more than the limit are put there, for the look to find that it is past it.
    fn queue(&self, next: &mut Vec<Next>, at: &ShapeRef, frame: Affine) {
        let parts = parts_of(self.cx, at);
        let past = parts.len().saturating_sub(self.members_left.saturating_add(2));
        next.extend(parts.into_iter().skip(past).map(|part| (part, at.clone(), frame)));
    }

    fn enter(&mut self, next: &mut Vec<Next>, at: &ShapeRef, parent: Affine) {
        if self.members_left == 0 {
            self.lose_sight();
            return;
        }
        self.members_left -= 1;
        if is_drawn(self.cx, at) {
            self.queue(next, at, parent * local_transform(self.cx, &sheet_of(at)));
        }
    }

    /// Lays what the shape at `at` paints itself behind what is seen at each place it covers.
    fn figure(&mut self, at: &ShapeRef, frame: Option<Affine>) {
        let under = match frame {
            Some(frame) => self.places_near(frame_of(self.cx, &sheet_of(at)), frame.inverse()),
            // An arrow's body can reach beyond a zero-height frame.
            None => self.places.iter().map(|place| place.at).enumerate().collect(),
        };
        if under.is_empty() {
            return;
        }
        match Figure::of(self.cx, self.owner, at, &mut self.rows_left) {
            Ok(Some(figure)) => {
                for (n, local) in under {
                    if let Some(place) = self.places.get_mut(n) {
                        place.see(figure.at(local));
                    }
                }
            }
            Ok(None) => {}
            Err(TooLong) => self.lose_sight(),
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

/// The shape of the page that the shape at `at` is in, or is.
fn outermost_of(at: &ShapeRef) -> Option<ShapeRef> {
    Some(ShapeRef { owner: at.owner, path: at.path.get(..1)?.to_vec() })
}
