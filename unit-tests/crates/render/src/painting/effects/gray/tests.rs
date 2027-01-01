use diacraft_color::Rgba;
use kurbo::Point;

use super::*;
use crate::painting::target::GradientKind;

/// A target that writes down what it is told of shapes and words.
#[derive(Default)]
struct Told {
    said: Vec<String>,
}

impl Target for Told {
    fn to_px(&self) -> Affine {
        Affine::IDENTITY
    }

    fn size(&self) -> (f64, f64) {
        (1.0, 1.0)
    }

    fn fill(&mut self, _path: &BezPath, _paint: &Paint, _even_odd: bool) {}

    fn fill_with_paint_transform(&mut self, _path: &BezPath, _paint: &Paint, _even_odd: bool, _paint_transform: Affine) {}

    fn stroke_with_paint_transform(&mut self, _path: &BezPath, _stroke: &Stroke, _paint: &Paint, _paint_transform: Affine) {}

    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }

    fn push_clip(&mut self, _path: &BezPath) {}

    fn pop_clip(&mut self) {}

    fn image(&mut self, _image: &Arc<Pixmap>, _place: Affine) {}

    fn mark(&self) -> usize {
        0
    }

    fn rewind(&mut self, _mark: usize) {}

    fn wants_labels(&self) -> bool {
        true
    }

    fn begin_shape(&mut self, label: &ShapeLabel<'_>) {
        self.said.push(format!("shape {} of page {:?}", label.id, label.page));
    }

    fn end_shape(&mut self) {
        self.said.push("its end".to_owned());
    }

    fn begin_words(&mut self, words: &str) {
        self.said.push(format!("the words {words}"));
    }

    fn end_words(&mut self) {
        self.said.push("their end".to_owned());
    }
}

#[test]
fn a_paint_keeps_its_geometry_and_alpha_and_every_colour_becomes_its_luma() {
    assert_eq!(gray_paint(&Paint::Solid(Rgba::rgba(255, 0, 0, 128))), Paint::Solid(Rgba::rgba(76, 76, 76, 128)));
    let kind = GradientKind::Linear { start: Point::new(0.0, 0.0), end: Point::new(1.0, 0.0) };
    let stops = vec![GradientStop { offset: 0.0, color: Rgba::rgb(0, 0, 255) }, GradientStop { offset: 0.7, color: Rgba::rgba(0, 255, 0, 10) }];
    let Paint::Gradient(g) = gray_paint(&Paint::Gradient(Gradient { kind, stops })) else { panic!("a gradient stays one") };
    assert_eq!(g.kind, kind);
    assert_eq!(
        g.stops,
        vec![GradientStop { offset: 0.0, color: Rgba::rgb(29, 29, 29) }, GradientStop { offset: 0.7, color: Rgba::rgba(150, 150, 150, 10) }]
    );
}

#[test]
fn a_picture_is_turned_pixel_by_pixel_and_the_original_is_left_alone() {
    let mut image = Pixmap::new(2, 1);
    image.data_as_u8_slice_mut().copy_from_slice(&[200, 0, 0, 200, 0, 0, 100, 100]);
    let grey = gray_pixmap(&image);
    // 0.299 * 200 = 59.8, rounded 60, under its alpha 200; 0.114 * 100 = 11.4, rounded 11.
    assert_eq!(grey.data_as_u8_slice(), &[60, 60, 60, 200, 11, 11, 11, 100]);
    assert_eq!(image.data_as_u8_slice(), &[200, 0, 0, 200, 0, 0, 100, 100]);
    assert_eq!((grey.width(), grey.height()), (2, 1));
}

/// A web page's link and an alt text are written round a shape, and a PDF's words round their letters, in greys as in colour.
#[test]
fn a_target_in_greys_is_told_of_every_shape_and_its_words() {
    let mut told = Told::default();
    let mut grey = Grayed::new(&mut told);
    assert!(grey.wants_labels());
    grey.begin_shape(&ShapeLabel { title: "", description: "", name: "Step", page: Some(1), id: 7 });
    grey.begin_words("Pay");
    grey.end_words();
    grey.end_shape();
    assert_eq!(told.said, ["shape 7 of page Some(1)", "the words Pay", "their end", "its end"]);
}
