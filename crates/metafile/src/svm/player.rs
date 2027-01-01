//! The player of one metafile: its state, its place in the frame and the canvas it draws on.

use crate::canvas::Canvas;
use crate::clip::{self, Clip};
use crate::geom::{self, Op};
use crate::limits::MAX_SAVE_DEPTH;
use crate::model::{Cap, Detail, Drawn, Fill, Join, Paint, PathItem, Stroke};
use crate::xf::Xf;

use super::header::Header;
use super::state::State;

/// The raster operations that combine with what is there, which the picture model cannot do.
const XOR: u16 = 1;
const INVERT: u16 = 4;
/// The raster operation that paints in black.
const BLACK: u16 = 2;

/// One metafile being played.
pub(super) struct Player<'c, 'b> {
    pub cv: &'c mut Canvas<'b>,
    pub state: State,
    /// The metafiles around this one.
    pub depth: u32,
    /// The character set of the last font action, which says how texts are stored: a push does not change it.
    pub charset: u16,
    /// The states that wait for their pop, with the flags of the push.
    saved: Vec<(u16, State)>,
    /// Pushes past the cap, so that their pops stay paired.
    unsaved: usize,
    /// The header's corner, and the frame pixels of one header unit.
    origin: [f64; 2],
    scale: [f64; 2],
    /// Where the header's corner lies in the frame.
    offset: [f64; 2],
    /// The frame pixels the metafile's own frame covers.
    frame: [f64; 2],
    /// The clip of everything around this metafile.
    bound: Clip,
}

impl<'c, 'b> Player<'c, 'b> {
    /// The player of the metafile a picture is.
    pub fn new(cv: &'c mut Canvas<'b>, header: &Header, depth: u32) -> Player<'c, 'b> {
        Player {
            cv,
            state: State::new(),
            depth,
            charset: 0,
            saved: Vec::new(),
            unsaved: 0,
            origin: header.origin,
            scale: header.scale,
            offset: [0.0, 0.0],
            frame: [header.size[0] * header.scale[0], header.size[1] * header.scale[1]],
            bound: clip::unbounded(),
        }
    }

    /// The player of a metafile inside this one, whose header's frame is laid on the frame pixels from `at` over `size`.
    pub fn inner(&mut self, header: &Header, at: [f64; 2], size: [f64; 2], bound: Clip) -> Player<'_, 'b> {
        Player {
            cv: &mut *self.cv,
            state: State::new(),
            depth: self.depth + 1,
            charset: 0,
            saved: Vec::new(),
            unsaved: 0,
            origin: header.origin,
            scale: [size[0] / header.size[0], size[1] / header.size[1]],
            offset: at,
            frame: size,
            bound,
        }
    }

    /// The map from the units of the actions to frame pixels.
    pub fn to_frame(&self) -> Xf {
        let header = Xf::translate(-self.origin[0], -self.origin[1]).then(Xf::scale(self.scale[0], self.scale[1]));
        self.state.map.then(header).then(Xf::translate(self.offset[0], self.offset[1]))
    }

    /// The box of the metafile's frame in frame pixels, `[left, top, right, bottom]`.
    pub fn frame_box(&self) -> [f64; 4] {
        let [x, y] = self.offset;
        [x, y, x + self.frame[0], y + self.frame[1]]
    }

    /// The length of the diagonal of the metafile's frame in pixels: no line that shows is longer than about that.
    pub fn diagonal(&self) -> f64 {
        self.frame[0].hypot(self.frame[1])
    }

    /// The frame pixels one unit of the header is, along each axis.
    pub fn header_scale(&self) -> [f64; 2] {
        self.scale
    }

    /// The clip every item of this moment is cut by.
    pub fn clip(&mut self) -> Clip {
        if self.bound.is_unbounded() {
            return self.state.clip.clone();
        }
        if self.state.clip.is_unbounded() {
            return self.bound.clone();
        }
        let both = clip::intersect(&self.bound, &self.state.clip);
        clip::capped(self.cv, both).unwrap_or_else(|_| clip::nothing())
    }

    /// The colour something is painted in under the raster operation of the moment; `None` when it is left out and reported.
    pub fn ink(&mut self, color: [u8; 4]) -> Option<[u8; 4]> {
        match self.state.rop {
            XOR | INVERT => {
                self.cv.note(Detail::RecordSkipped, || "a drawing by a raster operation that combines with what is there".to_owned());
                None
            }
            BLACK => Some([0, 0, 0, color[3]]),
            _ => Some(color),
        }
    }

    /// Keeps an item cut by the clip of the moment.
    pub fn emit(&mut self, drawn: Drawn, points: u64) {
        let clip = self.clip();
        self.cv.emit(&clip, drawn, points);
    }

    /// Fills and strokes a path given in the units of the actions: by the fill colour even-odd, then by a hairline of the line
    /// colour.
    pub fn shape(&mut self, ops: &[Op]) {
        let fill = self.state.fill.and_then(|c| self.ink(c)).map(|c| Fill { paint: Paint::Solid(c), even_odd: true });
        let line = self.state.line.and_then(|c| self.ink(c));
        let stroke = line.map(hairline);
        self.path(ops, fill, stroke);
    }

    /// Keeps a path given in the units of the actions.
    pub fn path(&mut self, ops: &[Op], fill: Option<Fill>, stroke: Option<Stroke>) {
        let frame = geom::transformed(ops, &self.to_frame());
        self.frame_path(&frame, fill, stroke);
    }

    /// Keeps a path given in frame pixels.
    pub fn frame_path(&mut self, ops: &[Op], fill: Option<Fill>, stroke: Option<Stroke>) {
        let points = geom::point_count(ops);
        // A shape with nothing to paint it still costs what it took to read it.
        if (fill.is_none() && stroke.is_none()) || ops.is_empty() {
            self.cv.budget.work(points);
            return;
        }
        if !self.cv.budget.has_points(points) {
            return;
        }
        let Some(path) = clip::path_of(ops) else {
            self.cv.note(Detail::RecordSkipped, || "a shape whose points are not finite".to_owned());
            return;
        };
        self.emit(Drawn::Path(Box::new(PathItem { path, fill, stroke })), points);
    }

    /// Keeps the state for a pop.
    pub fn push(&mut self, flags: u16) {
        if self.unsaved > 0 || self.saved.len() >= MAX_SAVE_DEPTH {
            self.unsaved = self.unsaved.saturating_add(1);
            self.cv.budget.note_cap("pushes");
        } else {
            self.saved.push((flags, self.state.clone()));
        }
    }

    /// Brings back what the last push kept; a pop without a push does nothing.
    pub fn pop(&mut self) {
        if self.unsaved > 0 {
            self.unsaved -= 1;
        } else if let Some((flags, saved)) = self.saved.pop() {
            self.state.restore(saved, flags);
        }
    }
}

/// A line of one device pixel.
pub(super) fn hairline(color: [u8; 4]) -> Stroke {
    Stroke {
        paint: Paint::Solid(color),
        width: 1.0,
        cap: Cap::Butt,
        join: Join::Round,
        miter_limit: 10.0,
        dashes: Vec::new(),
        dash_offset: 0.0,
        dash_caps_inside: false,
    }
}
