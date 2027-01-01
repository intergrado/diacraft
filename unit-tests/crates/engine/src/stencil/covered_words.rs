//! The centers of the words a master draws must stay clear of later opaque fills.

use std::sync::Arc;

use diacraft_doc::Shape;
use diacraft_render::{Paint, Pixmap, Renderer, ShapeLabel, SkipKind, Target};
use kurbo::{Affine, BezPath, Point, Rect, Shape as _, Stroke};
use serde_json::json;

use super::super::{Units, all_masters, catalogue, master_shape};
use crate::Session;

#[derive(Default)]
struct Label {
    shape: String,
    text: String,
    ink: Option<Rect>,
    covered_by: Option<String>,
}

#[derive(Default)]
struct Drawing {
    shapes: Vec<String>,
    clips: Vec<BezPath>,
    writing: Option<Label>,
    labels: Vec<Label>,
    fills: Vec<(String, BezPath, bool)>,
}

impl Target for Drawing {
    fn to_px(&self) -> Affine {
        Affine::translate((4096.0, 4096.0)) * Affine::scale_non_uniform(96.0, -96.0)
    }

    fn size(&self) -> (f64, f64) {
        (8192.0, 8192.0)
    }

    fn fill(&mut self, path: &BezPath, paint: &Paint, even_odd: bool) {
        if let Some(label) = &mut self.writing {
            let bounds = path.bounding_box();
            if bounds.area() > 0.0 {
                label.ink = Some(label.ink.map_or(bounds, |ink| ink.union(bounds)));
            }
        } else if let Some(shape) = self.shapes.last().filter(|_| opaque(paint)) {
            self.fills.push((shape.clone(), path.clone(), even_odd));
            let bounds = path.bounding_box();
            for label in &mut self.labels {
                if label.covered_by.is_none()
                    && let Some(center) = label.ink.map(|ink| ink.center())
                    && bounds.contains(center)
                    && inside(path, center, even_odd)
                    && self.clips.iter().all(|clip| inside(clip, center, false))
                {
                    label.covered_by = Some(shape.clone());
                }
            }
        }
    }

    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _paint_transform: Affine) {
        self.fill(path, paint, even_odd);
    }

    fn stroke_with_paint_transform(&mut self, _path: &BezPath, _stroke: &Stroke, _paint: &Paint, _paint_transform: Affine) {}

    fn can_blur(&self) -> bool {
        false
    }

    fn blurred<F: FnOnce(&mut Self)>(&mut self, _sigma: f64, draw: F) {
        draw(self);
    }

    fn push_clip(&mut self, path: &BezPath) {
        self.clips.push(path.clone());
    }

    fn pop_clip(&mut self) {
        self.clips.pop();
    }

    fn image(&mut self, _image: &Arc<Pixmap>, _place: Affine) {}

    fn mark(&self) -> usize {
        self.clips.len()
    }

    fn rewind(&mut self, mark: usize) {
        self.clips.truncate(mark);
    }

    fn wants_labels(&self) -> bool {
        true
    }

    fn begin_shape(&mut self, label: &ShapeLabel<'_>) {
        self.shapes.push(format!("{} ({})", label.name, label.id));
    }

    fn end_shape(&mut self) {
        self.shapes.pop();
    }

    fn wants_text(&self) -> bool {
        true
    }

    fn begin_words(&mut self, text: &str) {
        self.writing = Some(Label { shape: self.shapes.last().cloned().unwrap_or_default(), text: text.to_owned(), ..Label::default() });
    }

    fn end_words(&mut self) {
        self.labels.extend(self.writing.take().filter(|label| label.ink.is_some()));
    }
}

fn inside(path: &BezPath, point: Point, even_odd: bool) -> bool {
    let winding = path.winding(point);
    if even_odd { winding % 2 != 0 } else { winding != 0 }
}

fn opaque(paint: &Paint) -> bool {
    match paint {
        Paint::Solid(color) => color.a == u8::MAX,
        Paint::Gradient(gradient) => !gradient.stops.is_empty() && gradient.stops.iter().all(|stop| stop.color.a == u8::MAX),
    }
}

fn has_words(shape: &Shape) -> bool {
    shape.text.is_some() || shape.children.iter().any(|child| has_words(child))
}

fn blank(session: &mut Session) -> u32 {
    session.execute("file.new", &json!({"units": "us"})).unwrap();
    session.document().unwrap().first_foreground_page().unwrap().id
}

fn drop_alone(session: &mut Session, master: &str) -> (u32, u32) {
    let page = blank(session);
    let drop = session
        .execute("shape.drop", &json!({"master": master, "page": page, "x": 4.0, "y": 5.0}))
        .unwrap_or_else(|error| panic!("{master}: {error}"));
    (page, u32::try_from(drop["id"].as_u64().unwrap()).unwrap())
}

fn drawing_of(renderer: &mut Renderer, session: &Session, page: u32, master: &str) -> Drawing {
    let mut drawing = Drawing::default();
    let skips = renderer.draw_onto(session.document().unwrap(), page, &mut drawing);
    assert!(skips.iter().all(|skip| !matches!(skip.kind, SkipKind::Recovered | SkipKind::ShapeFailed)), "{master}: {skips:?}");
    drawing
}

#[test]
fn catalogue_masters_leave_the_centers_of_their_words_clear() {
    let mut session = Session::new();
    session.pin_clock(Some(1_700_000_000));
    let mut renderer = Renderer::new();
    renderer.set_paper(None);
    let mut covered = Vec::new();
    for spec in all_masters() {
        let shape = catalogue::with_tables(|| master_shape(catalogue::table_spec(spec.id).unwrap_or(spec), Units::Us));
        if shape.children.is_empty() || !has_words(&shape) {
            continue;
        }
        let page = blank(&mut session);
        let drop = session.execute("shape.drop", &json!({"master": spec.id, "page": page, "x": 4.0, "y": 5.0}));
        if let Err(error) = drop {
            // A master such as a synchronized milestone needs another shape for an interactive drop. Draw its stencil form alone.
            session
                .edit("Drop Shape", |doc| {
                    crate::draw::drop_for_picture(doc, page, spec, None, (4.0, 5.0)).map_err(|why| why.into_engine("shape.drop"))
                })
                .unwrap_or_else(|why| panic!("{} could not be dropped ({error}) or drawn from its stencil ({why})", spec.id));
        }
        for label in drawing_of(&mut renderer, &session, page, spec.id).labels {
            if let Some(over) = label.covered_by {
                covered.push(format!("{}: {:?} of {} under {over}", spec.id, label.text, label.shape));
            }
        }
    }
    assert!(covered.is_empty(), "{} labels are covered.\n{}", covered.len(), covered.join("\n"));
}

#[test]
fn a_date_band_shows_its_date_and_the_words_typed_on_it() {
    let master = "banners.date-block-2";
    let mut session = Session::new();
    session.pin_clock(Some(1_700_000_000));
    let (page, id) = drop_alone(&mut session, master);
    let mut renderer = Renderer::new();
    for (text, edit) in [("14 November 2023", false), ("Review date", true)] {
        if edit {
            session.execute("shape.set_text", &json!({"page": page, "id": id, "text": text})).unwrap();
        }
        let drawing = drawing_of(&mut renderer, &session, page, master);
        let label = drawing.labels.iter().find(|label| label.text == text).unwrap_or_else(|| panic!("the band is missing {text:?}"));
        assert!(label.covered_by.is_none(), "{text:?} is under {:?}", label.covered_by);
    }
}

#[test]
fn marketing_mix_words_fit_inside_their_own_pieces_after_a_resize() {
    let master = "marketing.marketing-mix";
    let mut session = Session::new();
    let (page, id) = drop_alone(&mut session, master);
    let mut renderer = Renderer::new();
    for resized in [false, true] {
        if resized {
            let resize = session.execute("shape.resize", &json!({"page": page, "id": id, "x": 2.0, "y": 2.0, "width": 4.5, "height": 4.5})).unwrap();
            assert!(resize.get("locked").is_none(), "{resize}");
            session.execute("theme.apply", &json!({"theme": "fernwood"})).unwrap();
        }
        let drawing = drawing_of(&mut renderer, &session, page, master);
        for text in ["Product", "Promotion", "Price", "Distribution", "Customers"] {
            let label = drawing.labels.iter().find(|label| label.text == text).unwrap_or_else(|| panic!("missing {text:?}"));
            let ink = label.ink.unwrap().inflate(0.01, 0.01);
            let corners = [Point::new(ink.x0, ink.y0), Point::new(ink.x0, ink.y1), Point::new(ink.x1, ink.y0), Point::new(ink.x1, ink.y1)];
            assert!(ink.height() < 0.19, "{text:?} stands on more than one line");
            assert!(
                drawing
                    .fills
                    .iter()
                    .any(|(shape, path, even_odd)| { *shape == label.shape && corners.iter().all(|&point| inside(path, point, *even_odd)) }),
                "{text:?} reaches past its piece (resized: {resized})"
            );
        }
    }
}
