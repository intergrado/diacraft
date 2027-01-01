//! The marks of a line: each `marker` it names is drawn as shapes at the vertices of its path, grouped with the line (SVG 2, 13.7).

use std::collections::HashMap;
use std::rc::Rc;

use diacraft_container::xml::El;
use kurbo::Affine;

use crate::read::build::paint::colour_on;
use crate::read::error::{Feature, NoteKind, ReadError};
use crate::read::geometry::Outline;
use crate::read::marker::{Fit, Marker};
use crate::read::scene::{Ink, Item, Paint};
use crate::read::style::{Own, PaintSpec, Style};
use crate::read::tidy;
use crate::read::values::affine;
use crate::read::vertex::{self, Vertex};
use crate::read::walk::{Context, Placed, Walker};
use crate::read::xml::read_cost;

/// The most markers drawn inside one another: a marker whose drawing has marked lines of its own.
const MAX_NESTED: usize = 16;

/// What the walk holds for the marks of the drawing.
#[derive(Default)]
pub(super) struct Marking<'t> {
    /// The element each element is in, made when the first marker is drawn.
    parents: Option<HashMap<*const El, &'t El>>,
    /// The ids of the markers whose drawings are being drawn.
    open: Vec<&'t str>,
    /// What the drawing of a marker starts from, made once for each marker drawn.
    inherited: HashMap<&'t str, Rc<Inherited<'t>>>,
}

/// What a marker's drawing starts from.
struct Inherited<'t> {
    /// The style of the `marker` element, over its parents'.
    style: Style,
    own: Own,
    /// The elements it is in, the outermost first, for the selectors.
    chain: Vec<&'t El>,
}

/// What a line gives the marks on it.
struct OfLine<'a> {
    /// The width of the line as a `strokeWidth` marker has it, in the user units of the line.
    width: f64,
    /// The fill and the stroke of the line, for `context-fill` and `context-stroke`.
    fill: PaintSpec,
    stroke: PaintSpec,
    /// The resolved ink of the line's fill and stroke, for the colour of a gradient at a mark's vertex.
    fill_ink: Option<&'a Ink>,
    line_ink: Option<&'a Ink>,
    /// The opacity each resolved ink was made with.
    fill_alpha: f64,
    stroke_alpha: f64,
}

/// A marker a line names, read.
struct Mark<'t> {
    id: &'t str,
    el: &'t El,
    marker: Marker,
}

impl<'t> Walker<'t> {
    /// The marks of the line element `placed`, whose outline is `outline`, in the order of its vertices.
    pub(super) fn marks(&mut self, placed: &Placed<'t>, outline: &Outline, paint: &Paint) -> Result<Vec<Item>, ReadError> {
        let names = &placed.context.style.markers;
        if names.iter().all(Option::is_none) {
            return Ok(Vec::new());
        }
        let mut found: [Option<Mark<'t>>; 3] = [None, None, None];
        for (slot, name) in found.iter_mut().zip(names) {
            if let Some(target) = name {
                *slot = self.named_marker(placed, target)?;
            }
        }
        let vertices = vertex::vertices(&outline.path, &outline.unmarked);
        let line = &placed.context.style;
        let of_line = OfLine {
            width: self.marked_width(placed),
            fill: line.resolved(&line.fill),
            stroke: line.resolved(&line.stroke),
            fill_ink: paint.fill.as_ref(),
            line_ink: paint.line.as_ref().map(|line| &line.ink),
            fill_alpha: line.fill_opacity * line.opacity,
            stroke_alpha: line.stroke_opacity * line.opacity,
        };
        let last = vertices.len().saturating_sub(1);
        let [start, middle, end] = &found;
        let mut out = Vec::new();
        for (i, vertex) in vertices.iter().enumerate() {
            let here = [(i == 0, start), (i > 0 && i < last, middle), (i == last, end)];
            for (slot, mark) in here.iter().enumerate().filter_map(|(slot, (is, mark))| is.then_some((slot, mark.as_ref()?))) {
                self.mark(placed, mark, vertex, (slot == 0, &of_line), &mut out)?;
            }
        }
        Ok(out)
    }

    /// The marker a line's property names; a name of nothing, of no marker, of an empty one or of one being drawn already is none.
    /// The name and the marker are counted each time a line looks them up.
    fn named_marker(&mut self, placed: &Placed<'t>, target: &str) -> Result<Option<Mark<'t>>, ReadError> {
        self.walked.take(target.len() as u64)?;
        let Some(id) = target.strip_prefix('#') else {
            self.refuse(Feature::ExternalReference);
            return Ok(None);
        };
        let Some((&id, &el)) = self.ids.get_key_value(id) else { return Ok(None) };
        if el.local() != "marker" || self.marking.open.contains(&id) {
            return Ok(None);
        }
        // Counted before the children are looked through, which may be many and no element among them.
        self.walked.take(read_cost(el))?;
        if el.elements().next().is_none() {
            return Ok(None);
        }
        Ok(Marker::read(el, placed.context.frame)?.map(|marker| Mark { id, el, marker }))
    }

    /// The width of the line as a `strokeWidth` marker has it, in the user units of the line.
    fn marked_width(&self, placed: &Placed<'t>) -> f64 {
        let width = placed.context.style.stroke_width;
        if !placed.own.non_scaling {
            return width;
        }
        let [a, b, c, d, ..] = self.unstretched(placed.context.map).as_coeffs();
        width / (a * a + b * b + c * c + d * d).sqrt() * std::f64::consts::SQRT_2
    }

    /// Draws one mark at `vertex` into `out`; `at` says whether `marker-start` names it there, and how wide the line is.
    fn mark(
        &mut self,
        placed: &Placed<'t>,
        mark: &Mark<'t>,
        vertex: &Vertex,
        (start, of_line): (bool, &OfLine),
        out: &mut Vec<Item>,
    ) -> Result<(), ReadError> {
        let scale = mark.marker.scale(of_line.width);
        if scale <= 0.0 {
            return Ok(());
        }
        let placement = mark.marker.placement(vertex.at, mark.marker.turn(vertex, start), scale);
        let Some(map) = affine((placed.context.map * placement).as_coeffs()) else {
            return Err(ReadError::Malformed { element: "marker", what: "a mark that leads too far" });
        };
        if !(map.determinant().is_finite() && map.determinant().abs() > 1.0e-18) {
            return Ok(());
        }
        let inherited = self.inherited(placed, mark)?;
        if inherited.own.clip.is_some() {
            self.refuse(Feature::ClipPath);
        }
        if !self.effects_allowed(&inherited.own) {
            return Ok(());
        }
        let mut style = inherited.style.clone();
        style.opacity *= placed.context.style.opacity;
        let at = placed.context.map * vertex.at;
        let fill = context_paint(&of_line.fill, of_line.fill_ink, at, of_line.fill_alpha);
        let stroke = context_paint(&of_line.stroke, of_line.line_ink, at, of_line.stroke_alpha);
        style.context_paint = Some(Rc::new((fill, stroke)));
        let context = Context { frame: mark.marker.frame(style.font_size), style, map };
        let mut items = self.drawing_of(mark, &inherited.chain, &context)?;
        if !inherited.own.shows_overflow {
            self.cut(&mark.marker, map, &mut items);
        }
        out.append(&mut items);
        Ok(())
    }

    /// The children of the marker, drawn in the context of one mark.
    fn drawing_of(&mut self, mark: &Mark<'t>, chain: &[&'t El], context: &Context) -> Result<Vec<Item>, ReadError> {
        if self.marking.open.len() >= MAX_NESTED {
            return Err(ReadError::TooLarge { what: "markers inside one another", limit: MAX_NESTED as u64 });
        }
        self.walked.take(read_cost(mark.el))?;
        self.enter()?;
        let around = self.scope.enter(self.declared_around.get(mark.id).copied().flatten());
        let declared = self.scope.declare(mark.el)?;
        let path = chain.iter().copied().chain(std::iter::once(mark.el)).collect();
        let outer = std::mem::replace(&mut self.path, path);
        self.marking.open.push(mark.id);
        let mut items = Vec::new();
        let read = self.children(mark.el, context, &mut items);
        self.marking.open.pop();
        self.path = outer;
        self.scope.leave(declared);
        self.scope.leave(around);
        self.leave();
        read?;
        Ok(tidy::merge(items))
    }

    /// Leaves out the drawing of a mark that lies outside its tile, and says when cutting it would have shown.
    fn cut(&mut self, marker: &Marker, map: Affine, items: &mut Vec<Item>) {
        match marker.fit(items, map.inverse()) {
            Fit::Outside => items.clear(),
            Fit::Past => self.note(NoteKind::ViewportClip),
            Fit::Inside => {}
        }
    }

    /// What the drawing of `mark` starts from: the styles of the elements it is in and its own. Each element read for it is counted.
    fn inherited(&mut self, placed: &Placed<'t>, mark: &Mark<'t>) -> Result<Rc<Inherited<'t>>, ReadError> {
        if let Some(known) = self.marking.inherited.get(mark.id) {
            return Ok(Rc::clone(known));
        }
        let chain = self.parents_of(mark.el);
        let mut context = Context { style: Style::default(), map: Affine::IDENTITY, frame: placed.context.frame };
        let outer = std::mem::take(&mut self.path);
        for &parent in &chain {
            self.walked.take(read_cost(parent))?;
            self.path.push(parent);
            context.style = self.style_of(parent, &context)?.0;
        }
        context.style.opacity = 1.0;
        self.walked.take(read_cost(mark.el))?;
        self.path.push(mark.el);
        let read = self.style_of(mark.el, &context);
        self.path = outer;
        let (style, own) = read?;
        let inherited = Rc::new(Inherited { style, own, chain });
        self.marking.inherited.insert(mark.id, Rc::clone(&inherited));
        Ok(inherited)
    }

    /// The elements `el` is in, the outermost first.
    fn parents_of(&mut self, el: &'t El) -> Vec<&'t El> {
        let Some(&root) = self.path.first() else { return Vec::new() };
        let parents = self.marking.parents.get_or_insert_with(|| parents(root));
        let mut chain = Vec::new();
        let mut at = el;
        while let Some(&parent) = parents.get(&std::ptr::from_ref(at)) {
            chain.push(parent);
            at = parent;
        }
        chain.reverse();
        chain
    }
}

/// The line's paint for a `context-fill` or `context-stroke`: a linear gradient gives one colour, the one at `at`.
fn context_paint(spec: &PaintSpec, ink: Option<&Ink>, at: kurbo::Point, alpha: f64) -> PaintSpec {
    let Some(Ink::Linear { normal, offset, stops }) = ink else {
        return spec.clone();
    };
    let colour = colour_on(stops, normal.dot(at.to_vec2()) + offset);
    let share = if alpha > 0.0 { ((1.0 - colour.trans) / alpha).clamp(0.0, 1.0) } else { 1.0 };
    PaintSpec::Colour((colour.rgb, share))
}

/// The element each element under `root` is in.
fn parents(root: &El) -> HashMap<*const El, &El> {
    let mut parents = HashMap::new();
    let mut open = vec![root];
    while let Some(parent) = open.pop() {
        for child in parent.elements() {
            parents.insert(std::ptr::from_ref(child), parent);
            open.push(child);
        }
    }
    parents
}
