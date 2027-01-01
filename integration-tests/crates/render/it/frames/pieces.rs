//! A page in parts: the page without some shapes, and those shapes alone on a picture of their own, pixel for pixel as the page has them.

use std::time::Duration;

use diacraft_doc::Document;
use diacraft_render::{Clock, Limits, MAX_PIECES, Parallel, Part, Pieces, Rendered, Renderer, SkipKind, View};
use diacraft_testkit::build::ShapeBuilder;
use kurbo::{Affine, Rect};

use crate::frames::frame::frame_time::diagram_on;
use crate::support::*;

const RED: &str = "#FF0000";
const GREEN: &str = "#00FF00";

fn filled(id: u32, (x, y): (f64, f64), (w, h): (f64, f64), colour: &str) -> ShapeBuilder {
    rect(id, x, y, w, h).cell("FillForegnd", colour)
}

/// The red shape 1 at the left, the green shape 2 at the right, on a page of 4 by 4 inches.
fn red_and_green() -> Document {
    one_page(vec![filled(1, (0.5, 1.0), (1.0, 1.0), RED), filled(2, (2.5, 1.0), (1.0, 1.0), GREEN)])
}

fn untimed_clear() -> Renderer {
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    renderer.set_paper(None);
    renderer
}

/// The pixel at column `x` and row `y` of a picture.
fn pixel(r: &Rendered, x: u32, y: u32) -> [u8; 4] {
    let at = ((y * r.width + x) * 4) as usize;
    r.rgba_premul[at..at + 4].try_into().unwrap()
}

/// The pixels of `r` in the box of `w` by `h` pixels at column `x` and row `y`.
fn block(r: &Rendered, (x, y): (u32, u32), (w, h): (u32, u32)) -> Vec<[u8; 4]> {
    (y..y + h).flat_map(|row| (x..x + w).map(move |column| (column, row))).map(|(column, row)| pixel(r, column, row)).collect()
}

/// The part of `shapes` wanted as far as the whole of `view` shows them.
fn part(shapes: &[u32], view: &View) -> Part {
    Part { group: None, shapes: shapes.to_vec(), within: Rect::new(0.0, 0.0, f64::from(view.width), f64::from(view.height)) }
}

/// The left top corner and the size of `rect`, which is in whole pixels.
fn pixels_of(rect: Rect) -> ((u32, u32), (u32, u32)) {
    ((rect.x0 as u32, rect.y0 as u32), (rect.width() as u32, rect.height() as u32))
}

/// The pixels of part `at` on the picture, and those `whole` has where the part lies in the view.
fn both(pieces: &Pieces, at: usize, whole: &Rendered) -> (Vec<[u8; 4]>, Vec<[u8; 4]>) {
    let place = pieces.places[at].expect("the part paints something");
    let ((on, size), (seen, _)) = (pixels_of(place.on_picture), pixels_of(place.in_view));
    (block(&pieces.picture, on, size), block(whole, seen, size))
}

/// The pixel in the middle of `part`, the pixels of a part whose size is `size`.
fn middle(part: &[[u8; 4]], (width, height): (u32, u32)) -> [u8; 4] {
    part[(height / 2 * width + width / 2) as usize]
}

/// The size of part `at`, in pixels.
fn size_of(pieces: &Pieces, at: usize) -> (u32, u32) {
    pixels_of(pieces.places[at].expect("the part paints something").on_picture).1
}

#[test]
fn the_page_without_a_shape_has_all_but_that_shape() {
    let doc = red_and_green();
    let mut renderer = Renderer::new();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let r = renderer.render_without(&doc, 1, &view, &[1]);
    let without = Pic { r, ppi: PPI, page_h: 4.0 };
    assert!(without.is_white(1.0, 1.5), "the paper shows where the red shape is");
    assert!(without.is(3.0, 1.5, (0, 255, 0), 6), "the green shape stays");
    let whole = draw_with(&mut renderer, &doc);
    assert!(whole.is_red(1.0, 1.5), "the next picture has every shape again");
}

#[test]
fn a_background_keeps_the_shape_that_has_the_id_of_one_left_out() {
    let back = page(4.0, 4.0).background().shape(filled(1, (0.5, 2.5), (1.0, 1.0), GREEN));
    let front = page(4.0, 4.0).back_page(2).shape(filled(1, (0.5, 0.5), (1.0, 1.0), RED));
    let doc = base().page(1, front).page(2, back).build();
    for threads in [1, 4] {
        let mut renderer = untimed();
        renderer.set_parallel(Parallel::eager(threads));
        let view = View::fit_page(&doc, 1, PPI).unwrap();
        let r = renderer.render_without(&doc, 1, &view, &[1]);
        let without = Pic { r, ppi: PPI, page_h: 4.0 };
        assert!(without.is_white(1.0, 1.0), "{threads} threads: the page's own shape 1 is left out");
        assert!(without.is(1.0, 3.0, (0, 255, 0), 6), "{threads} threads: the background's shape 1 is drawn");
    }
}

#[test]
fn the_page_without_some_shapes_is_the_same_bytes_on_any_number_of_threads() {
    let doc = diagram_on(12, 10, false, 20.0, 12.0);
    let left_out: Vec<u32> = doc.page(1).unwrap().shapes.iter().map(|shape| shape.id).step_by(3).collect();
    let view = View::fit_page(&doc, 1, 40.0).unwrap();
    let drawn = |threads: usize| {
        let mut renderer = untimed();
        renderer.set_parallel(Parallel::eager(threads));
        let r = renderer.render_without(&doc, 1, &view, &left_out);
        (r, renderer.par_stats().walks_shared)
    };
    let ((one, _), (four, shared)) = (drawn(1), drawn(4));
    assert_eq!(shared, 1, "the walk was shared out");
    assert!(one.rgba_premul == four.rgba_premul, "the same bytes");
}

#[test]
fn a_part_has_on_its_picture_the_pixels_it_has_on_the_page() {
    let doc = red_and_green();
    let mut renderer = untimed_clear();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let whole = renderer.render(&doc, 1, &view);
    let pieces = renderer.render_pieces(&doc, 1, &view, &[part(&[2], &view), part(&[1], &view)], 4_096);
    assert!(pieces.picture.skipped.is_empty(), "{:?}", pieces.picture.skipped);
    for (at, colour) in [(0, [0, 255, 0, 255]), (1, [255, 0, 0, 255])] {
        let (on, seen) = both(&pieces, at, &whole);
        assert!(on == seen, "part {at} has other pixels than the page");
        assert_eq!(middle(&on, size_of(&pieces, at)), colour, "the middle of part {at}");
        assert_eq!((on[0], on[on.len() - 1]), ([0; 4], [0; 4]), "the ground round part {at} is clear");
    }
    // A square of 100 pixels, half a line past it and the margin.
    let place = pieces.places[1].unwrap();
    assert!((104.0..=108.0).contains(&place.in_view.width()), "{place:?}");
}

#[test]
fn what_lies_beside_a_shapes_box_is_in_its_part_whole() {
    // A thick line, a shadow right and down of the shape, and a blur round the shadow.
    let shape = filled(1, (1.0, 2.0), (1.0, 1.0), RED)
        .cell("LineWeight", "0.2")
        .cell("ShdwPattern", "1")
        .cell("ShdwForegnd", GREEN)
        .cell("ShapeShdwType", "1")
        .cell("ShapeShdwOffsetX", "0.6")
        .cell("ShapeShdwOffsetY", "-0.6")
        .cell("ShapeShdwBlur", "0.1");
    let doc = one_page(vec![shape]);
    let mut renderer = untimed_clear();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let whole = renderer.render(&doc, 1, &view);
    let pieces = renderer.render_pieces(&doc, 1, &view, &[part(&[1], &view)], 4_096);
    let lit = |r: &Rendered| r.rgba_premul.chunks(4).filter(|px| px[3] != 0).count();
    assert!(lit(&whole) > 20_000, "the shape and its shadow are painted: {} pixels", lit(&whole));
    assert_eq!(lit(&pieces.picture), lit(&whole), "nothing of them is cut off");
    let (on, seen) = both(&pieces, 0, &whole);
    assert!(on == seen);
}

#[test]
fn a_page_in_parts_laid_together_again_is_the_page() {
    let doc = red_and_green();
    let mut renderer = untimed_clear();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let whole = renderer.render(&doc, 1, &view);
    let mut joined = renderer.render_without(&doc, 1, &view, &[1]);
    assert!(joined.rgba_premul != whole.rgba_premul, "the red shape is not on the ground");
    let pieces = renderer.render_pieces(&doc, 1, &view, &[part(&[1], &view)], 4_096);
    let place = pieces.places[0].unwrap();
    let ((on, size), (seen, _)) = (pixels_of(place.on_picture), pixels_of(place.in_view));
    for (row, column) in (0..size.1).flat_map(|row| (0..size.0).map(move |column| (row, column))) {
        // Nothing else lies there, so the part's pixel is the page's.
        let to = (((seen.1 + row) * view.width + seen.0 + column) * 4) as usize;
        joined.rgba_premul[to..to + 4].copy_from_slice(&pixel(&pieces.picture, on.0 + column, on.1 + row));
    }
    assert!(joined.rgba_premul == whole.rgba_premul);
}

#[test]
fn a_part_has_no_other_shape_no_paper_and_no_background_and_is_cut_at_what_is_wanted() {
    let back = page(4.0, 4.0).background().shape(filled(5, (0.0, 0.0), (4.0, 4.0), GREEN));
    let front = page(4.0, 4.0).back_page(2).shape(filled(1, (1.0, 1.0), (2.0, 2.0), RED)).shape(filled(2, (1.0, 1.0), (1.0, 1.0), GREEN));
    let doc = base().page(1, front).page(2, back).build();
    let mut renderer = Renderer::new();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let wanted = Part { group: None, shapes: vec![1], within: Rect::new(150.0, 250.0, 200.0, 290.0) };
    let pieces = renderer.render_pieces(&doc, 1, &view, &[wanted], 4_096);
    let place = pieces.places[0].unwrap();
    assert_eq!(place.in_view, Rect::new(150.0, 250.0, 200.0, 290.0));
    let (on, _) = pixels_of(place.on_picture);
    assert_eq!(block(&pieces.picture, on, (50, 40)), vec![[255, 0, 0, 255]; 2_000], "the red shape alone, though the green one lies on it");
    let whole = renderer.render(&doc, 1, &view);
    assert_eq!(pixel(&whole, 150, 250), [0, 255, 0, 255], "the renderer draws the page with all its shapes after it");
    assert_eq!(pixel(&whole, 2, 2), [0, 255, 0, 255], "and with its background");
}

#[test]
fn a_shape_beside_the_view_is_in_its_part_as_far_as_it_is_wanted() {
    // The view shows the left half of the page, and the green shape stands in the right half.
    let doc = red_and_green();
    let mut renderer = untimed_clear();
    let view = View { width: 200, ..View::fit_page(&doc, 1, PPI).unwrap() };
    let to_the_right = Part { group: None, shapes: vec![2], within: Rect::new(0.0, 0.0, 300.0, 400.0) };
    let pieces = renderer.render_pieces(&doc, 1, &view, &[part(&[2], &view), to_the_right], 4_096);
    assert_eq!(pieces.places[0], None, "nothing of it is in the view");
    let place = pieces.places[1].unwrap();
    assert!(place.in_view.x0 > 240.0 && place.in_view.x1 == 300.0, "{place:?}");
}

#[test]
fn a_group_is_in_its_part_with_its_members_and_the_shapes_of_a_part_keep_their_order() {
    let member = filled(3, (0.25, 0.25), (0.5, 0.5), GREEN);
    let group = shape_at(2, 1.0, 1.0, 1.0, 1.0).group().child(member);
    let doc = one_page(vec![filled(1, (1.0, 1.0), (1.0, 1.0), RED), group]);
    let mut renderer = untimed_clear();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let whole = renderer.render(&doc, 1, &view);
    let pieces = renderer.render_pieces(&doc, 1, &view, &[part(&[2, 1], &view)], 4_096);
    let (on, seen) = both(&pieces, 0, &whole);
    assert!(on == seen);
    assert_eq!(middle(&on, size_of(&pieces, 0)), [0, 255, 0, 255], "the group's member lies over the red shape, as on the page");
}

/// A member of a group that is dragged stands on its picture alone, where the group and its turn have it.
#[test]
fn a_part_of_a_group_has_the_members_named_alone_in_the_turn_of_the_group() {
    let members = [filled(3, (0.5, 0.5), (1.0, 1.0), RED), filled(4, (1.5, 0.5), (1.0, 1.0), GREEN)];
    let group = members.into_iter().fold(shape_at(2, 1.0, 1.0, 2.0, 2.0).group().cell("Angle", "0.7853981633974483"), ShapeBuilder::child);
    let doc = one_page(vec![group]);
    let mut renderer = untimed_clear();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let whole = renderer.render(&doc, 1, &view);
    let within = part(&[], &view).within;
    let pieces = renderer.render_pieces(&doc, 1, &view, &[Part { group: Some(2), shapes: vec![3], within }, part(&[3], &view)], 4_096);
    assert_eq!(pieces.places[1], None, "it is no shape of the page's top");
    let place = pieces.places[0].expect("the member paints something");
    let (on, size) = pixels_of(place.on_picture);
    let has = |colour: [u8; 4]| block(&pieces.picture, on, size).contains(&colour);
    assert!(has([255, 0, 0, 255]) && !has([0, 255, 0, 255]), "the red member without the green one");
    let red = |pixels: &[[u8; 4]]| pixels.iter().filter(|pixel| **pixel == [255, 0, 0, 255]).count();
    let (seen, _) = pixels_of(place.in_view);
    assert_eq!(red(&block(&pieces.picture, on, size)), red(&block(&whole, seen, size)), "in the places it has on the page");
    assert_eq!(renderer.render(&doc, 1, &view).rgba_premul, whole.rgba_premul, "the renderer draws the page whole after it");
}

#[test]
fn a_picture_of_parts_that_runs_out_of_time_says_so() {
    let doc = red_and_green();
    let mut renderer = Renderer::new();
    renderer.set_clock(Clock::stepping(Duration::from_secs(3_600)));
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let pieces = renderer.render_pieces(&doc, 1, &view, &[part(&[1], &view), part(&[2], &view)], 4_096);
    assert_eq!(pieces.picture.count(SkipKind::FrameBudget), 2, "the shape of each part is counted: {:?}", pieces.picture.skipped);
    assert_eq!(pieces.places, vec![None, None]);
}

#[test]
fn a_picture_that_cannot_be_made_is_refused_in_words() {
    let doc = red_and_green();
    let mut renderer = untimed_clear();
    let view = View::fit_page(&doc, 1, PPI).unwrap();
    let one = part(&[1], &view);
    let refused = |pieces: &Pieces| pieces.picture.count(SkipKind::ViewRefused) == 1 && pieces.places.iter().all(Option::is_none);
    assert!(refused(&renderer.render_pieces(&doc, 1, &view, std::slice::from_ref(&one), 50)), "a part larger than the picture may be");
    assert!(refused(&renderer.render_pieces(&doc, 1, &view, &vec![one.clone(); MAX_PIECES + 1], 4_096)), "too many parts");
    for to_px in [Affine::new([f64::NAN, 0.0, 0.0, 1.0, 0.0, 0.0]), Affine::scale(0.0)] {
        assert!(refused(&renderer.render_pieces(&doc, 1, &View { to_px, ..view }, std::slice::from_ref(&one), 4_096)), "{to_px:?}");
    }
    let nowhere = renderer.render_pieces(&doc, 77, &view, std::slice::from_ref(&one), 4_096);
    assert_eq!(nowhere.picture.count(SkipKind::NoSuchPage), 1);
    let nothing = Part { within: Rect::new(f64::NAN, 0.0, 1.0, 1.0), ..one };
    assert_eq!(renderer.render_pieces(&doc, 1, &view, &[nothing], 4_096).places, vec![None]);
    let whole = renderer.render(&doc, 1, &view);
    assert_eq!(pixel(&whole, 100, 250), [255, 0, 0, 255], "the renderer draws the page after all of these");
}
