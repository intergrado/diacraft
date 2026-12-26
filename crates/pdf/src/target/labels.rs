//! What the walk of a page says of its shapes: the boxes of the linked ones, each as large as what the shape and its members draw, and the marks of all of them
//! where the file has a structure tree.

use std::collections::BTreeSet;

use diacraft_render::{ShapeLabel, TextRun};
use kurbo::{Affine, BezPath, Rect, Shape as _};

use super::PdfTarget;
use super::marks::Marks;
use crate::publish::tags::PageTree;
use crate::publish::{LinkTo, Links};

/// What a link annotation costs in the file besides its address, in bytes.
const BYTES_PER_LINK: u64 = 256;

/// How far the box of a line of text reaches below and above its baseline, in ems.
const BELOW_BASELINE: f64 = 0.25;
const ABOVE_BASELINE: f64 = 1.0;

/// What the walk of a page says of its shapes while there are links or marks: which shape is being drawn and how far what it draws reaches.
pub(super) struct Labels<'a> {
    links: &'a Links,
    /// The linked shapes whose box is that of the words drawn in them, their own and their members'.
    words_alone: Option<&'a BTreeSet<(u32, u32)>>,
    /// Whether a text block is being drawn.
    in_words: bool,
    /// The shapes being drawn, the outermost first.
    open: Vec<Open<'a>>,
    /// The boxes of the clips in force, each inside the one before, in the target's units.
    clips: Vec<Rect>,
    found: Vec<LinkBox>,
    /// How many shapes have begun: a shape's place in the order they are painted.
    begun: u64,
    /// The marks of what is drawn, where the file has a structure tree.
    marks: Option<Marks>,
}

/// A shape that has begun and not ended.
struct Open<'a> {
    /// The page and the shape, and where its link goes.
    link: Option<((u32, u32), &'a LinkTo)>,
    order: u64,
    drawn: Option<Rect>,
    /// What the words drawn in the shape and its members reach.
    written: Option<Rect>,
    /// Whether the link lies over `written` alone.
    words_alone: bool,
}

/// A linked shape and how far it reaches.
pub(crate) struct LinkBox {
    order: u64,
    /// The `ID` of the page that holds the shape, and the shape's own.
    pub(crate) shape: (u32, u32),
    pub(crate) to: LinkTo,
    /// The box of what the shape drew, in the target's units; `None` when it drew nothing there.
    pub(crate) area: Option<Rect>,
    /// The element of the page's tree that its annotation goes into.
    pub(crate) element: Option<usize>,
}

impl<'a> Labels<'a> {
    fn new(links: &'a Links, marks: Option<Marks>) -> Labels<'a> {
        Labels { links, words_alone: None, in_words: false, open: Vec::new(), clips: Vec::new(), found: Vec::new(), begun: 0, marks }
    }

    /// Whether a drawing would widen a box: a shape with a link, or a member of one, is being drawn.
    fn wants(&self) -> bool {
        self.open.iter().any(|open| open.link.is_some())
    }

    /// Begins a shape inside the innermost. Returns what its element of the structure tree costs in the file, 0 for a shape with none.
    fn begin(&mut self, label: &ShapeLabel<'_>) -> u64 {
        let link = label.page.and_then(|page| self.links.get_key_value(&(page, label.id))).map(|(shape, to)| (*shape, to));
        let words_alone = link.zip(self.words_alone).is_some_and(|((shape, _), alone)| alone.contains(&shape));
        self.open.push(Open { link, order: self.begun, drawn: None, written: None, words_alone });
        self.in_words = false;
        self.begun = self.begun.saturating_add(1);
        self.marks.as_mut().map_or(0, |marks| marks.begin(label))
    }

    /// Ends the innermost shape, which widens the one around it by what it drew. Returns what its link costs in the file, 0 for a shape with none.
    fn end(&mut self) -> u64 {
        let Some(shape) = self.open.pop() else { return 0 };
        self.in_words = false;
        if let Some(around) = self.open.last_mut() {
            around.drawn = shape.drawn.map_or(around.drawn, |drawn| Some(widened(around.drawn, drawn)));
            around.written = shape.written.map_or(around.written, |written| Some(widened(around.written, written)));
        }
        let element = self.marks.as_mut().and_then(|marks| marks.end(shape.link.is_some()));
        let Some((at, to)) = shape.link else { return 0 };
        let area = if shape.words_alone { shape.written } else { shape.drawn };
        self.found.push(LinkBox { order: shape.order, shape: at, to: to.clone(), area, element });
        match to {
            LinkTo::Page(_) => BYTES_PER_LINK,
            LinkTo::Address(address) => BYTES_PER_LINK.saturating_add(address.len() as u64),
            LinkTo::Refused => 0,
        }
    }

    /// Widens the innermost shape by `drawn`, a box of the target's units, as far as the clips in force let it show.
    fn widen(&mut self, drawn: Rect) {
        let shown = self.clips.last().map_or(drawn, |clip| clip.intersect(drawn));
        let in_words = self.in_words;
        let Some(shape) = self.open.last_mut() else { return };
        if shown.width() > 0.0 && shown.height() > 0.0 {
            shape.drawn = Some(widened(shape.drawn, shown));
            if in_words {
                shape.written = Some(widened(shape.written, shown));
            }
        }
    }

    fn push_clip(&mut self, area: Rect) {
        let inside = self.clips.last().map_or(area, |clip| clip.intersect(area));
        self.clips.push(inside);
    }

    /// The linked shapes found, in the order they are painted: a shape before what lies over it, a group before its members, so that the link
    /// of a member lies over its group's.
    fn take(&mut self) -> Vec<LinkBox> {
        let mut found = std::mem::take(&mut self.found);
        found.sort_unstable_by_key(|link| link.order);
        found
    }
}

impl<'a> PdfTarget<'a> {
    /// Keeps the boxes of the shapes that `links` gives a link, for [`PdfTarget::take_link_boxes`], and with `marks` marks what is drawn, for
    /// [`PdfTarget::take_tree`].
    pub(crate) fn with_links(mut self, links: &'a Links, marks: Option<Marks>) -> PdfTarget<'a> {
        self.labels = (!links.is_empty() || marks.is_some()).then(|| Box::new(Labels::new(links, marks)));
        self
    }

    /// Keeps of the box of each shape of `alone` the words alone.
    pub(crate) fn with_words_alone(mut self, alone: &'a BTreeSet<(u32, u32)>) -> PdfTarget<'a> {
        if let Some(labels) = &mut self.labels {
            labels.words_alone = Some(alone);
        }
        self
    }

    /// The linked shapes drawn, with their boxes in the target's units. A shape the walk left open is ended first.
    pub(crate) fn take_link_boxes(&mut self) -> Vec<LinkBox> {
        while self.labels.as_ref().is_some_and(|labels| !labels.open.is_empty()) {
            self.label_end();
        }
        self.labels.as_mut().map_or_else(Vec::new, |labels| labels.take())
    }

    /// The tree of what was drawn; `None` for a page that is not marked. Nothing drawn from now on is in it, so it is taken when the page is whole.
    pub(crate) fn take_tree(&mut self) -> Option<PageTree> {
        self.end_mark();
        self.labels.as_mut()?.marks.take().map(Marks::into_tree)
    }

    /// The marks of what is drawn, where the file has a structure tree.
    pub(crate) fn marks(&mut self) -> Option<&mut Marks> {
        self.labels.as_mut()?.marks.as_mut()
    }

    /// Whether what is drawn is marked.
    pub(super) fn is_marked(&self) -> bool {
        self.labels.as_ref().is_some_and(|labels| labels.marks.is_some())
    }

    /// Begins a shape; its element in the structure tree counts against the bytes the sheet may cost.
    pub(super) fn label_begin(&mut self, label: &ShapeLabel<'_>) {
        let cost = self.labels.as_mut().map_or(0, |labels| labels.begin(label));
        if cost > 0 {
            self.charge(cost);
        }
    }

    /// Ends the innermost shape; its link counts against the bytes the sheet may cost.
    pub(super) fn label_end(&mut self) {
        let cost = self.labels.as_mut().map_or(0, |labels| labels.end());
        if cost > 0 {
            self.charge(cost);
        }
    }

    /// Says that what is drawn from now on is a text block's, or no longer.
    pub(super) fn label_words(&mut self, on: bool) {
        if let Some(labels) = &mut self.labels {
            labels.in_words = on;
        }
    }

    /// Widens the shape being drawn by `area`, which `through` takes to the target's units. `area` is not asked for when no box is kept.
    pub(super) fn widen(&mut self, through: Affine, area: impl FnOnce() -> Rect) {
        if let Some(labels) = self.labels.as_mut().filter(|labels| labels.wants()) {
            labels.widen(through.transform_rect_bbox(area()));
        }
    }

    /// Widens the shape being drawn by a line of text, from its first letter to the end of its last.
    pub(crate) fn widen_run(&mut self, run: &TextRun<'_>) {
        self.widen(self.to_px * run.to_paper, || {
            let left = run.glyphs.iter().map(|g| g.x).fold(f64::INFINITY, f64::min);
            let right = run.glyphs.iter().map(|g| g.x + g.advance).fold(f64::NEG_INFINITY, f64::max);
            let baseline = run.glyphs.first().map_or(0.0, |g| g.y);
            Rect::new(left, baseline - BELOW_BASELINE * run.size, right, baseline + ABOVE_BASELINE * run.size)
        });
    }

    /// Keeps the box of a clip that has been pushed on the surface.
    pub(super) fn label_clip(&mut self, path: &BezPath) {
        let to_px = self.to_px;
        if let Some(labels) = &mut self.labels {
            labels.push_clip(to_px.transform_rect_bbox(path.bounding_box()));
        }
    }

    /// Takes the innermost clip off the surface.
    pub(super) fn pop_clip_scope(&mut self) {
        self.end_mark();
        self.surface.pop();
        if let Some(labels) = &mut self.labels {
            labels.clips.pop();
        }
    }
}

fn widened(so_far: Option<Rect>, more: Rect) -> Rect {
    so_far.map_or(more, |area| area.union(more))
}
