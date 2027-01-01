//! A new one-dimensional shape of a geometry of its own that is glued at no end, written as the polyline or the path it draws ([`crate::write::splice::shapes::poly`] says which shapes, and how the
//! points are placed). **A glued one is a connector** (a polyline has no glue another program keeps; [`super::Editor::connector_text`]).
//!
//! The element is a `draw:polyline` of `draw:points` (a `draw:path` of `svg:d` when a row is a curve) in a view box of the box of its outline, with the style of the segment as a `draw:line`
//! has it (its stroke, its dash, its line ends: [`super::Editor::line_text`] writes the same style), its layer, its name, its text and its alt text. **What the element cannot say is tier 2**:
//! the reader gives it back as a 2-D shape of its box, and DiaCraft's data carries the segment's frame (its ends, the pose they work out) and its geometry over that shape
//! ([`native::Frame::Segment`]), with the fingerprint of the outline written, so that a polyline another program edits is told and the markup then stands (`ext::tier3`).

use super::connection_points::standard_rows::standard_comes_back_in;
use super::{Editor, Element, LineGlue, NewShape, NewWrote, Parents, TierCtx, WordsIn, WriteError, native};
use crate::ext::fingerprint::{Fp, Outline, OutlineKind, outline_fp};
use crate::ext::names::is_drawn;
use crate::ext::native::Display;
use crate::ext::payload;
use crate::read::styling::words::Holder;
use crate::read::values::names::Ns;
use crate::write::changes::compare::PageDiff;
use crate::write::markup::emit::Pfx;
use crate::write::model::shapes_as_read::{AsRead, HeadAttrs};
use crate::write::splice::shapes::poly::Placed;
use crate::write::styling::stylemap::Op;

/// The arguments of [`Editor::poly_text`].
pub(super) struct PolyText<'a, 't> {
    pub(super) n: &'a NewShape,
    pub(super) diff: &'a PageDiff,
    pub(super) pfx: &'a Pfx,
    pub(super) id: Option<&'a str>,
    pub(super) z: Option<i64>,
    pub(super) tc: &'a TierCtx<'t>,
    pub(super) placed: &'a Placed,
    /// How its connection points are named.
    pub(super) glue: Option<&'a LineGlue>,
}

/// What writing one segment carries from phase to phase.
struct Poly<'a, 'e, 'w, 't> {
    ed: &'a mut Editor<'e, 'w>,
    n: &'a NewShape,
    diff: &'a PageDiff,
    pfx: &'a Pfx,
    id: Option<&'a str>,
    z: Option<i64>,
    tc: &'a TierCtx<'t>,
    placed: &'a Placed,
    points: Option<&'a LineGlue>,
    parents: Parents,
    kept_body: String,
    kept_before: String,
    alt: (String, String),
    asread: Option<AsRead>,
    paragraphs: String,
    read: Vec<(usize, String)>,
    plain: String,
    text_native: bool,
    ops: Vec<Op>,
    /// The top that is written only beside the data of a shape that DiaCraft drew ([`Editor::say_block`]).
    top: Option<Op>,
    style_names: Vec<&'static str>,
    display: Option<Display>,
    layer_text: Option<String>,
    layer_row: Option<u32>,
    outline: Option<Fp>,
    tier2: payload::Tier2,
    dia: Vec<(String, String)>,
    glue: String,
    graphic: Option<String>,
    paragraph: Option<String>,
}

impl Editor<'_, '_> {
    /// A new segment written as its outline: the element `placed` says, in the page's coordinates. See the module documentation.
    pub(super) fn poly_text(&mut self, args: PolyText<'_, '_>) -> Result<Element, WriteError> {
        let PolyText { n, diff, pfx, id, z, tc, placed, glue: points } = args;
        let sheet = &*n.shape.sheet;
        crate::write::splice::names_are_writable(&n.shape)?;
        let parents = self.parents_of(sheet)?;
        let kept_body = std::mem::take(&mut self.kept.body);
        let kept_before = std::mem::take(&mut self.kept.before);
        let alt = std::mem::take(&mut self.kept.alt);
        let asread = self.kept.read.take();
        let mut poly = Poly {
            ed: self,
            n,
            diff,
            pfx,
            id,
            z,
            tc,
            placed,
            points,
            parents,
            kept_body,
            kept_before,
            alt,
            asread,
            paragraphs: String::new(),
            read: Vec::new(),
            plain: String::new(),
            text_native: false,
            ops: Vec::new(),
            top: None,
            style_names: Vec::new(),
            display: None,
            layer_text: None,
            layer_row: None,
            outline: None,
            tier2: payload::Tier2::default(),
            dia: Vec::new(),
            glue: String::new(),
            graphic: None,
            paragraph: None,
        };
        poly_text_body(&mut poly)?;
        poly_style(&mut poly)?;
        poly_outline(&mut poly);
        poly_native(&mut poly)?;
        poly.glue = poly.ed.line_points(poly.points, &mut poly.dia, poly.pfx)?;
        poly_styles(&mut poly)?;
        poly_tag(&mut poly)
    }
}

/// Its text, as a line's is: the characters of `text:p`, and the rest of what a text holds tier 2.
fn poly_text_body(poly: &mut Poly<'_, '_, '_, '_>) -> Result<(), WriteError> {
    let (paragraphs, _, read, plain, text_native) = poly.ed.line_paragraphs(poly.n, poly.pfx, poly.asread.as_ref())?;
    poly.paragraphs = paragraphs;
    poly.read = read;
    poly.plain = plain;
    poly.text_native = text_native;
    Ok(())
}

fn poly_style(poly: &mut Poly<'_, '_, '_, '_>) -> Result<(), WriteError> {
    let sheet = &*poly.n.shape.sheet;
    let (mut ops, mut style_names, mut display) = poly.ed.shown_style(poly.n, sheet, poly.asread.is_some())?;
    poly.ed.turn_words(poly.asread.as_ref().and_then(|read| read.style.as_deref()), sheet, (&mut ops, &mut style_names))?;
    // (A read finds a polyline or a path here, whose words have a place along its height.)
    let words = WordsIn { has_height: true, ..WordsIn::line(Holder::Plain, poly.asread.as_ref(), &poly.plain) };
    poly.top = poly.ed.say_block(poly.n, words, &mut ops, &mut display)?;
    let layer = poly.diff.layers.of_new(poly.n);
    let (layer_text, layer_row) = match &poly.asread {
        Some(r) => poly.ed.read_layer(r.layer_as_read(), sheet, &poly.diff.layers)?,
        None => (Some(layer.name.clone()), layer.row),
    };
    poly.ops = ops;
    poly.style_names = style_names;
    poly.display = Some(display);
    poly.layer_text = layer_text;
    poly.layer_row = layer_row;
    Ok(())
}

/// The outline the reader will fingerprint of the markup written: the points (or the path's data) and the view box.
fn poly_outline(poly: &mut Poly<'_, '_, '_, '_>) {
    let mut outline = Outline::new(if poly.placed.path { OutlineKind::Path } else { OutlineKind::Points });
    outline.path = Some(&poly.placed.data);
    outline.view_box = Some(&poly.placed.view_box);
    poly.outline = Some(outline_fp(&outline));
}

fn poly_native(poly: &mut Poly<'_, '_, '_, '_>) -> Result<(), WriteError> {
    let sheet = &*poly.n.shape.sheet;
    let format = poly.ed.format_written(poly.diff, poly.n, &poly.plain, poly.text_native);
    let [_, _, (_, width), (_, height)] = poly.placed.frame();
    let native = native::Native {
        alt: Some((poly.alt.0.as_str(), poly.alt.1.as_str())),
        frame: native::Frame::Segment,
        style: &poly.style_names,
        display: poly.display.as_ref(),
        geometry: false,
        outline_sections: poly.placed.runs,
        picture: false,
        // (The reader gives a polyline the four standard connection rows, as it gives every shape: a segment that holds none has them said gone.)
        connection: !sheet.sections.iter().any(|s| s.name.as_str() == "Connection") || standard_comes_back_in(sheet, (width, height)),
        connector: false,
        route: None,
        glued: [None; 2],
        text: &poly.plain,
        text_native: poly.text_native,
        format,
        picture_bytes: None,
        expected: diacraft_doc::ShapeType::Shape,
        name: poly.n.shape.name_u.as_deref(),
        layer: poly.layer_row,
        outline: poly.outline.take(),
        object: false,
    };
    // (It is glued at no end, for the caller wrote a glued segment as a connector, but for an outline along a route, whose glue `extension_of` puts in the data.)
    let (tier2, dia) = poly.ed.extension_of(poly.n, &native, poly.tc)?;
    poly.tier2 = tier2;
    poly.dia = dia;
    if is_drawn(&poly.dia) {
        poly.ops.extend(poly.top.take());
    }
    Ok(())
}

fn poly_styles(poly: &mut Poly<'_, '_, '_, '_>) -> Result<(), WriteError> {
    let mut ops = std::mem::take(&mut poly.ops);
    let held = poly.asread.as_ref().and_then(|read| read.style.as_deref());
    poly.ed.settle_margins((&poly.n.shape, &poly.n.at, held), (true, &poly.dia), &mut ops)?;
    (poly.graphic, poly.paragraph) = poly.ed.line_styles((poly.asread.as_ref(), &poly.n.shape), ops, &poly.dia, &poly.parents)?;
    Ok(())
}

/// The box of the outline on the page, as lengths in the document's unit; the view box and the data are whole numbers of steps from its corner.
fn poly_tag(poly: &mut Poly<'_, '_, '_, '_>) -> Result<Element, WriteError> {
    let element = if poly.placed.path { "path" } else { "polyline" };
    let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
    let mut tag = format!("<{0}:{element}{1}", poly.pfx.draw, poly.pfx.declare);
    let styles = (poly.graphic.as_deref(), poly.paragraph.as_deref(), poly.layer_text.as_deref());
    tag.push_str(&poly.ed.head_attrs(HeadAttrs { n: poly.n, pfx: poly.pfx, styles, z: poly.z, id: poly.id, wrote: &mut wrote }));
    for (local, inches) in poly.placed.frame() {
        tag.push_str(&poly.pfx.attr(Ns::Svg, local, &poly.ed.length(inches)?));
        wrote.push((Ns::Svg, super::static_name(local)));
    }
    tag.push_str(&poly.pfx.attr(Ns::Svg, "viewBox", &poly.placed.view_box));
    wrote.push((Ns::Svg, "viewBox"));
    poly.ed.work.charge_copy(poly.placed.data.len(), poly.ed.limits)?;
    if poly.placed.path {
        tag.push_str(&poly.pfx.attr(Ns::Svg, "d", &poly.placed.data));
        wrote.push((Ns::Svg, "d"));
    } else {
        tag.push_str(&poly.pfx.attr(Ns::Draw, "points", &poly.placed.data));
        wrote.push((Ns::Draw, "points"));
    }
    poly.ed.work.charge_attribute(poly.ed.limits)?;
    let tier2 = (!poly.dia.is_empty()).then(|| std::sync::Arc::new(std::mem::take(&mut poly.tier2)));
    poly.ed.text_style_element(&poly.n.shape.sheet, &poly.parents)?;
    poly.ed.kept_tag(&mut tag, poly.pfx)?;
    Ok((
        format!(
            "{tag}>{before}{glue}{paragraphs}{body}</{}:{element}>",
            poly.pfx.draw,
            before = poly.kept_before,
            glue = poly.glue,
            paragraphs = poly.paragraphs,
            body = poly.kept_body
        ),
        NewWrote { attrs: wrote, paras: std::mem::take(&mut poly.read), tier2, ..NewWrote::default() },
    ))
}
