use diacraft_doc::Document;
use diacraft_fonts::FontDb;
use kurbo::Stroke;

use super::super::DecodeRoom;
use super::*;
use crate::cells::read::{Cx, eval_ctx};
use crate::frames::limits::Limits;
use crate::lettering::text::Caches;
use crate::painting::canvas::Canvas;
use crate::painting::target::Paint;

const RED: [u8; 4] = [255, 0, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
/// The rectangle of the boundary, in the brush's space: x, y, width, height.
const BOX: [f32; 4] = [10.0, 10.0, 60.0, 30.0];
const WIDE: usize = 100;
const HIGH: usize = 60;

/// A file that writes a picture out each time it is drawn: what it was told.
#[derive(Default)]
struct Written {
    images: usize,
    fills: usize,
}

impl Target for Written {
    fn to_px(&self) -> Affine {
        Affine::IDENTITY
    }
    fn size(&self) -> (f64, f64) {
        (1000.0, 1000.0)
    }
    fn fill(&mut self, _: &BezPath, _: &Paint, _: bool) {
        self.fills += 1;
    }
    fn fill_with_paint_transform(&mut self, path: &BezPath, paint: &Paint, even_odd: bool, _: Affine) {
        self.fill(path, paint, even_odd);
    }
    fn stroke_with_paint_transform(&mut self, _: &BezPath, _: &Stroke, _: &Paint, _: Affine) {}
    fn blurred<F: FnOnce(&mut Self)>(&mut self, _: f64, draw: F) {
        draw(self);
    }
    fn push_clip(&mut self, _: &BezPath) {}
    fn pop_clip(&mut self) {}
    fn image(&mut self, _: &Arc<Pixmap>, _: Affine) {
        self.images += 1;
    }
    fn mark(&self) -> usize {
        0
    }
    fn rewind(&mut self, _: usize) {}
}

/// A gradient by a boundary, `middle` in the middle and `edge` all round: the rectangle [`BOX`] with `points` points along its top.
fn boundary(middle: [u8; 4], edge: [u8; 4], points: u16) -> Arc<mf::Boundary> {
    let [x, y, w, h] = BOX.map(f64::from);
    let mut corners: Vec<[f64; 2]> = (0..points).map(|i| [x + w * f64::from(i) / f64::from(points), y]).collect();
    corners.extend([[x + w, y], [x + w, y + h], [x, y + h]]);
    let nearest =
        mf::RadialPaint { center: [x + w / 2.0, y + h / 2.0], basis: [w / 2.0, 0.0, 0.0, h / 2.0], stops: Arc::from([(0.0, middle), (1.0, edge)]) };
    let blend = Some(Arc::from([(0.0, 0.0), (1.0, 1.0)]));
    Arc::new(mf::Boundary { colors: vec![edge; corners.len()], points: corners, nearest, center_color: middle, focus: [0.0; 2], blend })
}

/// The rectangle (x, y, width, height) filled with `boundary`, `scale` times its size.
fn filled(boundary: &Arc<mf::Boundary>, scale: f64, rect: [f32; 4]) -> mf::Item {
    filled_through(boundary, [scale, 0.0, 0.0, scale, 0.0, 0.0], rect)
}

fn filled_through(boundary: &Arc<mf::Boundary>, basis: [f64; 6], rect: [f32; 4]) -> mf::Item {
    painted(mf::Paint::Boundary(Arc::new(mf::BoundaryPaint { boundary: Arc::clone(boundary), basis })), rect)
}

fn painted(paint: mf::Paint, [x, y, w, h]: [f32; 4]) -> mf::Item {
    let segs = vec![mf::Seg::Move([x, y]), mf::Seg::Line([x + w, y]), mf::Seg::Line([x + w, y + h]), mf::Seg::Line([x, y + h]), mf::Seg::Close];
    let item = mf::PathItem { path: mf::Path { segs }, fill: Some(mf::Fill { paint, even_odd: false }), stroke: None };
    mf::Item { clip: 0, drawn: mf::Drawn::Path(Box::new(item)) }
}

fn kept(items: Vec<mf::Item>, room: &mut DecodeRoom) -> MetaPicture {
    let clips = vec![mf::Clip::default()];
    MetaPicture::new(mf::Picture { kind: mf::Kind::EmfPlus, width: 100.0, height: 60.0, items, clips, report: mf::Report::default() }, room)
}

/// Draws the paths of `meta` on `canvas`, a unit to a pixel, and gives what was noted.
fn draw<T: Target>(meta: &MetaPicture, canvas: &mut T) -> mf::Report {
    let (doc, fonts) = (Document::new_blank(), FontDb::empty());
    let mut eval = eval_ctx();
    let cx = Cx::new(&doc, &mut eval);
    let mut caches = Caches::default();
    let mut frame = Frame::new(&cx, canvas, &fonts, &mut caches, Limits::default());
    let mut drawing =
        Drawing { report: mf::Report::default(), glyphs: 0, out_of_range: 0, clip_elements: 0, stops: HashMap::new(), halved: HashMap::new() };
    for item in &meta.pic.items {
        let mf::Drawn::Path(path) = &item.drawn else { panic!("a path") };
        frame.meta_path(path, (meta, Affine::IDENTITY), &mut drawing, &|| "picture".to_owned());
    }
    drawing.report
}

/// The pixels of `items`, and what was noted.
fn pixels(items: Vec<mf::Item>, room: &mut DecodeRoom) -> (Vec<u8>, mf::Report) {
    let mut canvas = Canvas::new(WIDE as u16, HIGH as u16, Affine::IDENTITY);
    let report = draw(&kept(items, room), &mut canvas);
    (canvas.finish(), report)
}

fn at(pixels: &[u8], x: usize, y: usize) -> [u8; 4] {
    pixels.as_chunks::<4>().0[y * WIDE + x]
}

fn is_near(a: [u8; 4], b: [u8; 4], by: u8) -> bool {
    a.iter().zip(b).all(|(a, b)| a.abs_diff(b) <= by)
}

#[test]
fn many_fills_with_one_brush_make_one_picture() {
    let (one, other) = (boundary(RED, BLUE, 1), boundary(BLUE, RED, 1));
    let items: Vec<mf::Item> = (0..400_u16).map(|i| filled(&one, 1.0 + f64::from(i % 7), BOX)).collect();
    let meta = kept(items.clone(), &mut DecodeRoom::unlimited());
    assert_eq!((meta.decodes(), meta.shadings.len(), meta.is_complete()), (1, 1, true));
    let both = kept([items, vec![filled(&other, 1.0, BOX)]].concat(), &mut DecodeRoom::unlimited());
    assert_eq!((both.decodes(), both.shadings.len()), (2, 2));
    // It is weighed with the picture, before it is made and after.
    let waiting = kept(vec![filled(&one, 1.0, BOX)], &mut DecodeRoom { force: false, ..DecodeRoom::spent() });
    let made = kept(vec![filled(&one, 1.0, BOX)], &mut DecodeRoom::unlimited());
    let Some(Ok(shading)) = made.shadings.values().next() else { panic!("a shading") };
    let bytes = u64::from(shading.pixmap.width()) * u64::from(shading.pixmap.height()) * 4;
    assert!(made.cost() > bytes && waiting.cost() == made.cost(), "{} and {}, {bytes} of them pixels", waiting.cost(), made.cost());
}

/// The rings of one colour are rectangles, so half way to a corner is as far out as half way to a side, and the colour next to a corner is still
/// on its way to the edge's.
#[test]
fn the_colours_of_a_rectangle_run_to_its_corners() {
    let (seen, report) = pixels(vec![filled(&boundary(RED, BLUE, 1), 1.0, BOX)], &mut DecodeRoom::unlimited());
    assert!(report.is_empty(), "{report:?}");
    for ((x, y), out) in [((40, 25), 0.0), ((55, 25), 0.5), ((55, 32), 0.5), ((25, 17), 0.5), ((64, 37), 0.8), ((68, 38), 0.93), ((40, 38), 0.9)] {
        let wanted = [(255.0 * (1.0 - out)) as u8, 0, (255.0 * out) as u8, 255];
        assert!(is_near(at(&seen, x, y), wanted, 14), "({x}, {y}): {:?}, not {wanted:?}", at(&seen, x, y));
    }
    assert_eq!((at(&seen, 5, 25), at(&seen, 40, 5), at(&seen, 75, 45)), ([0; 4], [0; 4], [0; 4]), "nothing outside it");
}

/// The edge is the path's own: with one colour everywhere the pixels are those of a plain fill, those the edge crosses among them. The boundary is
/// the filled rectangle, on whole pixels and between them.
#[test]
fn the_edge_of_a_shading_is_as_sharp_as_that_of_a_plain_fill() {
    let green = [0, 128, 0, 255];
    for (across, down) in [(0.0, 0.0), (0.3, 0.6)] {
        let rect = [BOX[0] + across, BOX[1] + down, BOX[2], BOX[3]];
        let through = [1.0, 0.0, 0.0, 1.0, f64::from(across), f64::from(down)];
        let (shaded, _) = pixels(vec![filled_through(&boundary(green, green, 1), through, rect)], &mut DecodeRoom::unlimited());
        let (plain, _) = pixels(vec![painted(mf::Paint::Solid(green), rect)], &mut DecodeRoom::unlimited());
        let most = shaded.iter().zip(&plain).map(|(a, b)| a.abs_diff(*b)).max();
        assert!(most.is_some_and(|m| m <= 2), "{rect:?}: {most:?}");
    }
}

/// A fill larger than its boundary has the boundary's colour past it.
#[test]
fn past_its_boundary_a_shading_keeps_the_colour_of_the_edge() {
    let (seen, report) = pixels(vec![filled(&boundary(RED, BLUE, 1), 1.0, [0.0, 0.0, 100.0, 60.0])], &mut DecodeRoom::unlimited());
    assert!(report.is_empty(), "{report:?}");
    for (x, y) in [(0, 0), (99, 0), (99, 59), (0, 59), (4, 30), (40, 55)] {
        assert!(is_near(at(&seen, x, y), BLUE, 4), "({x}, {y}): {:?}", at(&seen, x, y));
    }
    assert!(is_near(at(&seen, 40, 25), RED, 14), "{:?}", at(&seen, 40, 25));
}

/// A shading that is not made in this frame, or never: the ellipse nearest to it stands in, and the picture says so.
#[test]
fn a_shading_that_is_not_made_is_drawn_as_the_nearest_radial_gradient_and_told() {
    let item = || filled(&boundary(RED, BLUE, 1), 1.0, BOX);
    let radial = boundary(RED, BLUE, 1).nearest.clone();
    let (wanted, _) = pixels(vec![painted(mf::Paint::Radial(Arc::new(radial)), BOX)], &mut DecodeRoom::unlimited());
    let (seen, report) = pixels(vec![item()], &mut DecodeRoom { force: false, ..DecodeRoom::spent() });
    assert_eq!(seen, wanted);
    assert_eq!(report.count(mf::Detail::CapReached), 1, "{report:?}");
    let mut meta = kept(vec![item()], &mut DecodeRoom { force: false, ..DecodeRoom::spent() });
    assert!(!meta.is_complete());
    meta.give_up("there is no room");
    let mut canvas = Canvas::new(WIDE as u16, HIGH as u16, Affine::IDENTITY);
    let report = draw(&meta, &mut canvas);
    assert_eq!((canvas.finish() == wanted, report.count(mf::Detail::CapReached)), (true, 1), "{report:?}");
}

/// An EMF writes a picture out for each draw of it: a few shadings go in, and past what the file may hold all of them are radial gradients.
#[test]
fn a_file_that_writes_each_picture_out_is_not_filled_with_shadings() {
    let one = boundary(RED, BLUE, 1);
    for (fills, wanted) in [(10, (10, 0)), (200, (0, 200))] {
        let items = (0..fills).map(|_| filled(&one, 4.0, BOX)).collect();
        let mut file = Written::default();
        let report = draw(&kept(items, &mut DecodeRoom::unlimited()), &mut file);
        assert_eq!((file.images, file.fills), wanted, "{fills} fills: {report:?}");
        assert_eq!(report.is_empty(), wanted.1 == 0, "{report:?}");
    }
}

/// The work of a shading is its pixels times the edges of the boundary, so one of many points is made of fewer pixels.
#[test]
fn a_shading_is_no_larger_than_its_side_and_its_work_allow() {
    for (points, scale) in [(1, 0.01), (1, 1.0), (1, 1.0e6), (250, 1.0), (250, 1.0e6)] {
        let made = boundary(RED, BLUE, points);
        let pic = kept(vec![filled(&made, scale, BOX)], &mut DecodeRoom::unlimited()).pic;
        let shades = Shade::all_of(&pic);
        let [shade] = shades.as_slice() else { panic!("one shading") };
        let (w, h) = shade.size;
        assert!((16..=256).contains(&w) && (16..=256).contains(&h), "{points} points, {scale}: {w} by {h}");
        let looks = u64::from(w) * u64::from(h) * made.points.len() as u64;
        assert!(looks as f64 <= MOST_LOOKS * 1.05, "{points} points, {scale}: {looks} looks");
        assert!(shade.effort() >= u64::from(w) * u64::from(h));
    }
    // A brush that is seen large has the most pixels along its longer side, and in proportion along the other.
    let pic = kept(vec![filled(&boundary(RED, BLUE, 1), 100.0, [1000.0, 1000.0, 6000.0, 3000.0])], &mut DecodeRoom::unlimited()).pic;
    assert_eq!(Shade::all_of(&pic)[0].size, (256, 128));
}
