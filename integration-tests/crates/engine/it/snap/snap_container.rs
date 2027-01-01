//! The dynamic grid inside a container (vector V22). The settings are the vector's: Snap and the
//! dynamic grid on and nothing else, 100 percent zoom (96 screen points to an inch), paper inches, y up, on a 20 by 20 inch page. The container goes from (2, 2) to (7, 6), its heading
//! strip is 0.5 inch at the top and its margin 0.25 inch, so the room for members is from (2.25, 2.25) to (6.75, 5.25).

mod snap_draw;

use diacraft_doc::{Document, RowKey};
use diacraft_engine::snap::reads::counts;
use diacraft_engine::snap::reads::seams::reset_counts;
use diacraft_engine::snap::{Axis, Query, Rect, SnapMark, SnapPage, SnapSettings, Snapped, Subject, Target, Use, snap};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

/// Settings of the vector: Snap and the dynamic grid.
fn settings() -> SnapSettings {
    let mut s = SnapSettings::none();
    s.snap = true;
    s.dynamic_grid = true;
    s
}

/// A rectangle with its box `(x0, y0, x1, y1)` in paper inches.
pub(crate) fn rect(id: u32, (x0, y0, x1, y1): (f64, f64, f64, f64)) -> ShapeBuilder {
    let (w, h) = (x1 - x0, y1 - y0);
    ShapeBuilder::new(id)
        .cell("PinX", &((x0 + x1) / 2.0).to_string())
        .cell("PinY", &((y0 + y1) / 2.0).to_string())
        .cell("Width", &w.to_string())
        .cell("Height", &h.to_string())
        .cell("LocPinX", &(w / 2.0).to_string())
        .cell("LocPinY", &(h / 2.0).to_string())
        .cell("Angle", "0")
}

/// A container: a rectangle of the older style `strip` with a heading strip of `band` inches at the top and a margin of `margin`.
pub(crate) fn container(id: u32, at: (f64, f64, f64, f64), band: f64, margin: f64) -> ShapeBuilder {
    rect(id, at)
        .row_cell("User", None, RowKey::name("msvStructureType"), "Value", "Container")
        .row_cell("User", None, RowKey::name("DiaCraftContainerStyle"), "Value", "strip")
        .row_cell("User", None, RowKey::name("DiaCraftContainerBand"), "Value", &band.to_string())
        .row_cell("User", None, RowKey::name("DiaCraftContainerMargin"), "Value", &margin.to_string())
        .row_cell("User", None, RowKey::name("DiaCraftContainerHeading"), "Value", "0")
}

pub(crate) fn page_of(shapes: Vec<ShapeBuilder>) -> Document {
    let mut page = PageBuilder::new().cell("PageWidth", "20").cell("PageHeight", "20");
    for s in shapes {
        page = page.shape(s);
    }
    DocBuilder::new().page(1, page).build()
}

/// The vector's page: the container 10 from (2, 2) to (7, 6).
fn vector_page() -> Document {
    page_of(vec![container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25)])
}

fn drag(doc: &Document, s: &SnapSettings, r: Rect, moving: &[u32]) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    snap(doc, &page, s, &Query { subject: Subject::Box(r), using: Use::Place, moving, zoom: 96.0, own_points: &[] })
}

/// A drag of a shape that has the points `own` of its own.
fn drag_with_points(doc: &Document, s: &SnapSettings, r: Rect, own: &[(f64, f64)]) -> Snapped {
    let page = SnapPage::read(doc, 1).unwrap();
    snap(doc, &page, s, &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: own })
}

fn square(x: f64, y: f64) -> Rect {
    Rect { x0: x, y0: y, x1: x + 1.0, y1: y + 1.0 }
}

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

/// The line marks on `axis` at `at`.
fn line_marks(out: &Snapped, axis: Axis, at: f64) -> Vec<&SnapMark> {
    out.marks.iter().filter(|m| matches!(m, SnapMark::Line { axis: a, normal: None, at: x, .. } if *a == axis && near(*x, at))).collect()
}

#[test]
fn the_left_side_of_a_square_lands_on_the_left_line_of_the_room_and_a_line_shows_the_room_high() {
    // V22 (1): left side at 2.3 lands at 2.25; the dashed line is at x 2.25 between y 2.25 and 5.25, the room for members (under the heading, inside the border).
    let doc = vector_page();
    let out = drag(&doc, &settings(), square(2.3, 3.0), &[]);
    assert!(near(out.dx, -0.05) && near(out.dy, 0.0), "{out:?}");
    let hit = out.hits.iter().find(|h| h.axis == Some(Axis::X)).expect("a hit on x");
    assert_eq!((hit.target, hit.shape), (Target::PageMargin, Some(10)), "{hit:?}");
    let marks = line_marks(&out, Axis::X, 2.25);
    let [SnapMark::Line { from, to, shape, targets, hit, .. }] = marks.as_slice() else { panic!("one line at x 2.25: {:?}", out.marks) };
    assert!(*hit && *shape == Some(10) && targets.contains(&Target::PageMargin), "{marks:?}");
    assert!(
        near(from.0, 2.25) && near(to.0, 2.25) && near(from.1.min(to.1), 2.25) && near(from.1.max(to.1), 5.25),
        "from y 2.25 to y 5.25: {marks:?}"
    );
}

#[test]
fn the_top_of_a_square_lands_on_the_top_line_of_the_room() {
    // V22 (2): top at 5.2 lands at 5.25, which is 0.5 and the margin below the container's top.
    let doc = vector_page();
    let out = drag(&doc, &settings(), square(3.0, 4.2), &[]);
    assert!(near(out.dx, 0.0) && near(out.dy, 0.05), "{out:?}");
    assert_eq!(out.hits.iter().find(|h| h.axis == Some(Axis::Y)).map(|h| (h.target, h.shape)), Some((Target::PageMargin, Some(10))), "{out:?}");
}

#[test]
fn the_middle_of_a_square_lands_on_the_middle_lines_of_the_room() {
    // V22 (3): middle at (4.45, 3.8) lands at (4.5, 3.75), the middle of the room.
    let doc = vector_page();
    let out = drag(&doc, &settings(), square(3.95, 3.3), &[]);
    assert!(near(out.dx, 0.05) && near(out.dy, -0.05), "{out:?}");
    assert_eq!(out.hits.iter().filter(|h| h.target == Target::PageMargin && h.shape == Some(10)).count(), 2, "{out:?}");
}

#[test]
fn a_left_side_outside_the_room_by_more_than_the_reach_is_not_pulled() {
    // V22 (4): left side at 1.95, 0.3 inch from the line at 2.25 and the reach is 13 pixels (0.135 inch): no pull of the room, whether the square joins or not. The container's
    // own left side, at 2, is 0.05 inch off and lines up with the square as the side of any shape does, which it did before the room's lines were drawn.
    let doc = vector_page();
    let out = drag(&doc, &settings(), square(1.95, 3.0), &[]);
    assert!(out.hits.iter().all(|h| h.target != Target::PageMargin), "{out:?}");
    assert!(near(out.dx, 0.05) && near(out.dy, 0.0), "{out:?}");
    assert!(out.hits.iter().all(|h| h.target == Target::Alignment && h.shape == Some(10) && near(h.line, 2.0)), "{out:?}");
}

#[test]
fn a_square_that_would_not_join_gets_no_lines_of_the_container() {
    // Its middle (1.5, 4.86) is outside the container, so the top at 5.22 is not pulled to the room's top at 5.25.
    let doc = vector_page();
    let r = Rect { x0: 1.0, y0: 4.5, x1: 2.0, y1: 5.22 };
    let out = drag(&doc, &settings(), r, &[]);
    assert!(near(out.dx, 0.0) && near(out.dy, 0.0) && out.hits.is_empty(), "{out:?}");
}

#[test]
fn the_lines_are_off_with_the_dynamic_grid_off_and_with_snap_off() {
    let doc = vector_page();
    let mut s = settings();
    s.dynamic_grid = false;
    let out = drag(&doc, &s, square(2.3, 3.0), &[]);
    assert!(out.hits.is_empty(), "dynamic grid off: {out:?}");
    let mut s = settings();
    s.snap = false;
    let out = drag(&doc, &s, square(2.3, 3.0), &[]);
    assert!(out.hits.is_empty(), "snap off: {out:?}");
}

#[test]
fn a_drag_over_a_page_of_hundreds_of_containers_reads_the_containers_once() {
    // The work is counted, never timed: the containers of the page are read once for the page and every move asks the list, which holds at most the cap.
    let mut shapes = Vec::new();
    for i in 0..400u32 {
        let (col, row) = (f64::from(i % 20), f64::from(i / 20));
        shapes.push(container(100 + i, (col, row, col + 0.9, row + 0.9), 0.1, 0.05));
    }
    let doc = page_of(shapes);
    let page = SnapPage::read(&doc, 1).unwrap();
    reset_counts();
    let mut looked = 0;
    for step in 0..50 {
        let r = square(3.0 + f64::from(step) * 0.01, 3.0);
        let out = snap(&doc, &page, &settings(), &Query { subject: Subject::Box(r), using: Use::Place, moving: &[], zoom: 96.0, own_points: &[] });
        looked = looked.max(out.rooms_looked);
    }
    let c = counts();
    assert_eq!(c.room_reads, 1, "{c:?}");
    assert!(looked > 0 && looked <= diacraft_engine::draw::container::MAX_ROOMS, "looked at {looked}");
    assert_eq!(c.target_builds, 1, "a drag within one page builds its targets once: {c:?}");
}

/// The vector's container with a container 11 inside it, from (3, 3) to (6, 5) with a strip of 0.2 inch and a margin of 0.1: its room is from (3.1, 3.1) to (5.9, 4.7).
fn nested_page() -> Document {
    page_of(vec![container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25), container(11, (3.0, 3.0, 6.0, 5.0), 0.2, 0.1)])
}

/// The shape of a hit on `axis`: its target and the shape it names.
fn named(out: &Snapped, axis: Axis) -> Option<(Target, Option<u32>)> {
    out.hits.iter().find(|h| h.axis == Some(axis)).map(|h| (h.target, h.shape))
}

#[test]
fn of_nested_containers_the_innermost_that_holds_the_middle_gives_the_lines() {
    let doc = nested_page();
    // The middle (3.65, 3.5) is in both: the lines are the inner room's, and the left side lands at 3.1.
    let out = drag(&doc, &settings(), square(3.15, 3.0), &[]);
    assert!(near(out.dx, -0.05), "{out:?}");
    assert_eq!(named(&out, Axis::X), Some((Target::PageMargin, Some(11))), "{out:?}");
    // The middle (6.28, 3.5) is in the outer one only: its room again, and the right side at 6.78 lands on the room's 6.75.
    let out = drag(&doc, &settings(), square(5.78, 3.0), &[]);
    assert!(near(out.dx, -0.03), "{out:?}");
    assert_eq!(named(&out, Axis::X), Some((Target::PageMargin, Some(10))), "{out:?}");
}

#[test]
fn a_container_that_moves_gives_no_lines_to_itself_and_joins_another_only_whole() {
    let doc = nested_page();
    // Moving 10, its own lines are not there to meet.
    let out = drag(&doc, &settings(), Rect { x0: 2.3, y0: 2.0, x1: 7.3, y1: 6.0 }, &[10]);
    assert!(out.hits.iter().all(|h| h.target != Target::PageMargin), "{out:?}");
    // Moving 11 with its whole box inside 10: the left side at 2.3 lands on the room's left line.
    let out = drag(&doc, &settings(), Rect { x0: 2.3, y0: 3.0, x1: 5.3, y1: 5.0 }, &[11]);
    assert!(near(out.dx, -0.05), "{out:?}");
    assert_eq!(named(&out, Axis::X), Some((Target::PageMargin, Some(10))), "{out:?}");
    // With part of its box outside 10 it does not join, and the room's lines are not drawn.
    let out = drag(&doc, &settings(), Rect { x0: 1.3, y0: 3.0, x1: 4.3, y1: 5.0 }, &[11]);
    assert!(out.hits.iter().all(|h| h.target != Target::PageMargin), "{out:?}");
}

#[test]
fn a_lane_a_locked_container_a_turned_one_and_one_with_no_room_give_no_lines() {
    let by = |c: ShapeBuilder| page_of(vec![c]);
    let lane = by(container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25).row_cell("User", None, RowKey::name("DiaCraftSwimlane"), "Value", "lane"));
    let locked = by(container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25).row_cell("User", None, RowKey::name("DiaCraftContainerLock"), "Value", "1"));
    let turned = by(container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25).cell("Angle", "0.5"));
    let narrow = by(container(10, (2.0, 2.0, 2.4, 6.0), 0.5, 0.25));
    for (name, doc, x) in [("lane", lane, 2.3), ("locked", locked, 2.3), ("turned", turned, 2.3), ("narrow", narrow, 1.6)] {
        let out = drag(&doc, &settings(), square(x, 3.0), &[]);
        assert!(out.hits.iter().all(|h| h.target != Target::PageMargin), "{name}: {out:?}");
        assert!(out.marks.iter().all(|m| !matches!(m, SnapMark::Line { targets, .. } if targets.contains(&Target::PageMargin))), "{name}: {out:?}");
    }
}

#[test]
fn a_list_is_no_container_and_gives_no_lines() {
    let list = rect(10, (2.0, 2.0, 7.0, 6.0)).row_cell("User", None, RowKey::name("msvStructureType"), "Value", "List").row_cell(
        "User",
        None,
        RowKey::name("DiaCraftContainerMargin"),
        "Value",
        "0.25",
    );
    let out = drag(&page_of(vec![list]), &settings(), square(2.3, 3.0), &[]);
    assert!(out.hits.iter().all(|h| h.target != Target::PageMargin), "{out:?}");
}

#[test]
fn the_right_side_of_a_resize_lands_on_the_right_line_of_the_room() {
    // A resize is asked as a box with the sides it moves: the right side at 6.7 lands on the room's right line at 6.75.
    let doc = vector_page();
    let page = SnapPage::read(&doc, 1).unwrap();
    let edges = diacraft_engine::snap::Edges { left: false, bottom: false, right: true, top: false };
    let r = Rect { x0: 4.0, y0: 3.0, x1: 6.7, y1: 4.0 };
    let out =
        snap(&doc, &page, &settings(), &Query { subject: Subject::Edges(r, edges), using: Use::Place, moving: &[], zoom: 96.0, own_points: &[] });
    assert!(near(out.dx, 0.05), "{out:?}");
    assert_eq!(named(&out, Axis::X), Some((Target::PageMargin, Some(10))), "{out:?}");
}

#[test]
fn a_line_of_a_shape_nearer_than_the_lines_of_the_room_wins_and_at_one_distance_the_room_does() {
    // A shape 20 whose left side is at 2.5. A left side at 2.3 is 0.05 from the room's 2.25 and 0.2 from 2.5: the room's. At 2.4 it is 0.15 and 0.1: the shape's. At 2.375 both are
    // 0.125 away (to the bit, in binary), and the room's wins.
    let doc = page_of(vec![container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25), rect(20, (2.5, 4.4, 3.5, 5.0))]);
    let out = drag(&doc, &settings(), square(2.3, 3.0), &[]);
    assert_eq!(named(&out, Axis::X), Some((Target::PageMargin, Some(10))), "{out:?}");
    let out = drag(&doc, &settings(), square(2.4, 3.0), &[]);
    assert_eq!(named(&out, Axis::X).map(|(t, s)| (t == Target::Alignment, s)), Some((true, Some(20))), "{out:?}");
    assert!(near(out.dx, 0.1), "{out:?}");
    let out = drag(&doc, &settings(), square(2.375, 3.0), &[]);
    assert_eq!(named(&out, Axis::X), Some((Target::PageMargin, Some(10))), "{out:?}");
    assert!(near(out.dx, -0.125), "{out:?}");
}

#[test]
fn a_guide_outranks_the_lines_of_the_room_as_it_does_the_lines_of_shapes() {
    // A guide at x 2.35 and the room's line at 2.25: a left side at 2.27 is 0.02 from the room and 0.08 from the guide, and the guide's pull goes first.
    let doc = page_of(vec![container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25)]);
    let mut s = settings();
    s.guides = true;
    let mut doc = doc;
    diacraft_engine::snap::guides::add_guide(&mut doc, 1, Axis::X, 2.35, 0).unwrap();
    let out = drag(&doc, &s, square(2.27, 3.0), &[]);
    assert_eq!(out.hits.iter().find(|h| h.axis == Some(Axis::X)).map(|h| h.target), Some(Target::Guide), "{out:?}");
    assert!(near(out.dx, 0.08), "{out:?}");
}

// ---- the room's lines and the other kinds: the order, the strengths only their reach -------------------------------------------------------

/// The settings of the vector with the strengths moved: `(guides, points, extensions)` in screen pixels.
fn strengths(guides: u16, points: u16, extensions: u16) -> SnapSettings {
    let mut s = settings();
    s.guides = true;
    s.snap_handles = true;
    s.strength.guides = guides;
    s.strength.points = points;
    s.strength.extensions = extensions;
    s
}

fn with_guide(mut doc: Document, at: f64) -> Document {
    diacraft_engine::snap::guides::add_guide(&mut doc, 1, Axis::X, at, 0).unwrap();
    doc
}

fn x_hit(out: &Snapped) -> Option<(Target, Option<u32>)> {
    out.hits.iter().find(|h| h.axis == Some(Axis::X)).map(|h| (h.target, h.shape))
}

#[test]
fn a_guide_is_pulled_to_from_as_far_as_its_strength_reaches_and_wins_over_the_room_where_it_does() {
    // The room's left line is at 2.25, a guide at 1.95: a left side at 2.24 is 0.01 from the room and 0.29 (27.8 pixels) from the guide. The guides' 10 pixels do not reach it, and the
    // room's line pulls. With the guides at 40 the guide is in reach, and the guide stands above the room's lines whatever the strengths are.
    let doc = with_guide(vector_page(), 1.95);
    let out = drag(&doc, &strengths(10, 10, 13), square(2.24, 3.0), &[]);
    assert_eq!((x_hit(&out), near(out.dx, 0.01)), (Some((Target::PageMargin, Some(10))), true), "{out:?}");
    let out = drag(&doc, &strengths(40, 10, 13), square(2.24, 3.0), &[]);
    assert_eq!(x_hit(&out).map(|(t, _)| t), Some(Target::Guide), "{out:?}");
    assert!(near(out.dx, -0.29), "{out:?}");
}

#[test]
fn the_lines_of_the_room_win_over_a_guide_one_pixel_off_only_where_the_guide_is_out_of_reach() {
    // The margin is half an inch, so that the container's own sides are out of every reach and the page's answer is the guide: the room's left line is at 2.5, a left side at 2.47 and a
    // guide 1 pixel to its right. The guide stands above the room's lines whatever the strengths are, and goes first wherever it reaches, with the extensions at 13, 40 or 26.
    let doc = with_guide(page_of(vec![container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.5)]), 2.47 + 1.0 / 96.0);
    for (guides, extensions) in [(10, 13), (10, 40), (20, 26)] {
        let out = drag(&doc, &strengths(guides, 10, extensions), square(2.47, 3.0), &[]);
        assert_eq!(x_hit(&out).map(|(t, _)| t), Some(Target::Guide), "Guides {guides} and Extensions {extensions}: {out:?}");
        assert!(near(out.dx, 1.0 / 96.0), "Guides {guides} and Extensions {extensions}: {out:?}");
    }
    // The guides at 0 pull only what lies on them: the guide, a pixel off, is out of reach, and the room's line, 0.03 inch off, is the answer.
    let out = drag(&doc, &strengths(0, 10, 40), square(2.47, 3.0), &[]);
    assert_eq!(x_hit(&out), Some((Target::PageMargin, Some(10))), "{out:?}");
    assert!(near(out.dx, 0.03), "{out:?}");
}

#[test]
fn a_guide_of_a_small_strength_still_wins_over_the_lines_of_the_room_where_it_reaches() {
    // A left side at 2.24, the room's line at 2.25 and a guide at 2.235, nearer than the line (0.5 pixel). The guide stands above the room's lines at the starting strengths and at the
    // guides' 3 pixels, which still reach it. Only the guides at 0, which pull what lies on them, leave the room's line, 0.01 inch off, the answer.
    let doc = with_guide(vector_page(), 2.235);
    for guides in [10, 3] {
        let out = drag(&doc, &strengths(guides, 10, 13), square(2.24, 3.0), &[]);
        assert_eq!(x_hit(&out).map(|(t, _)| t), Some(Target::Guide), "Guides {guides}: {out:?}");
        assert!(near(out.dx, -0.005), "Guides {guides}: {out:?}");
    }
    let out = drag(&doc, &strengths(0, 10, 13), square(2.24, 3.0), &[]);
    assert_eq!(x_hit(&out), Some((Target::PageMargin, Some(10))), "{out:?}");
    assert!(near(out.dx, 0.01), "{out:?}");
}

/// The page of the corner tests: the container 10 and a shape 20 whose top left corner is 0.005 inch to the right of, and above, the bottom right corner of a square at (2.2, 3), and
/// no line of the shape lines up with a line of the square.
fn corner_page() -> Document {
    page_of(vec![container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25), rect(20, (3.205, 1.0, 4.5, 3.005))])
}

#[test]
fn a_line_of_the_room_wins_over_a_corner_near_by_only_where_the_corner_is_out_of_reach() {
    // The square's left side is 0.05 from the room's line (4.8 pixels) and its corner is 0.007 from the corner of the shape (under a pixel). A corner is a place and goes first, at the
    // starting strengths and with the extensions at 40 against the points' 3, which still reach it. Only the points at 0, which pull what lies on them, leave the room's line.
    let doc = corner_page();
    for (points, extensions) in [(10, 13), (3, 40)] {
        let out = drag(&doc, &strengths(10, points, extensions), square(2.2, 3.0), &[]);
        assert!(out.hits.iter().all(|h| h.target == Target::Handle), "Points {points} and Extensions {extensions}: {out:?}");
    }
    let out = drag(&doc, &strengths(10, 0, 40), square(2.2, 3.0), &[]);
    assert_eq!(x_hit(&out), Some((Target::PageMargin, Some(10))), "{out:?}");
    assert!(near(out.dx, 0.05) && out.hits.iter().all(|h| h.target != Target::Handle), "{out:?}");
    assert!(!line_marks(&out, Axis::X, 2.25).is_empty(), "{:?}", out.marks);
}

#[test]
fn the_room_makes_three_queries_of_the_library_at_the_most() {
    // The page's query finds the corner (one), and the room's lines are not asked of an answer that holds a place: a place stands above every line, so nothing is asked again.
    let doc = corner_page();
    let out = drag(&doc, &strengths(10, 3, 40), square(2.2, 3.0), &[]);
    assert_eq!(out.queries, 1, "{out:?}");
    // Without a place the room's lines are asked of the page's answer (two), and a box pulled on one axis only has the other asked alone (three).
    let out = drag(&doc, &strengths(10, 10, 13), square(2.3, 4.0), &[]);
    assert!(out.queries >= 2 && out.queries <= diacraft_engine::snap::MAX_LIBRARY_QUERIES, "{out:?}");
    // Whatever the box is, whether the shape has points of its own (the outlines are then asked apart) and whatever the strengths are, a call asks at most the three, and the work
    // stays what the caps of a query allow.
    let cap = diacraft_engine::snap::MAX_LIBRARY_QUERIES * 5 * diacraft_engine::snap::index::MAX_VISITS;
    for (x, y) in [(2.2, 3.0), (2.3, 3.0), (3.0, 3.0), (2.24, 4.2), (3.95, 3.3), (6.0, 4.0)] {
        for mut s in [strengths(10, 10, 13), strengths(40, 3, 40), strengths(3, 40, 3)] {
            s.snap_geometry = true;
            for own in [&[][..], &[(x + 0.5, y + 0.5), (x, y + 0.5)][..]] {
                let out = drag_with_points(&with_guide(corner_page(), 2.3), &s, square(x, y), own);
                assert!(out.queries <= diacraft_engine::snap::MAX_LIBRARY_QUERIES, "({x}, {y}): {out:?}");
                assert!(out.visited <= cap && out.examined <= out.visited, "({x}, {y}): {out:?}");
            }
        }
    }
}

// ---- the lines end at the room's sides ----------------------------------------------------------------------------------------

/// The length of the line on `axis` at `at`: the y of an upright line, the x of a level one, lowest first. One line is drawn there.
fn length_of(out: &Snapped, axis: Axis, at: f64) -> (f64, f64) {
    let marks = line_marks(out, axis, at);
    let [SnapMark::Line { from, to, targets, hit: true, .. }] = marks.as_slice() else { panic!("one line on {axis:?} at {at}: {:?}", out.marks) };
    assert!(targets.contains(&Target::PageMargin), "{marks:?}");
    let (a, b) = if axis == Axis::X { (from.1, to.1) } else { (from.0, to.0) };
    (a.min(b), a.max(b))
}

/// The span the hit on `axis` tells, lowest first.
fn span_of(out: &Snapped, axis: Axis) -> (f64, f64) {
    let span = out.hits.iter().find(|h| h.axis == Some(axis)).and_then(|h| h.span).unwrap_or_else(|| panic!("a span on {axis:?}: {out:?}"));
    (span.0.min(span.1), span.0.max(span.1))
}

/// Holds that the line on `axis` at `at` and its hit run from `lo` to `hi`.
fn runs(out: &Snapped, axis: Axis, at: f64, (lo, hi): (f64, f64)) {
    for (what, (a, b)) in [("the line", length_of(out, axis, at)), ("the hit", span_of(out, axis))] {
        assert!(near(a, lo) && near(b, hi), "{what} on {axis:?} at {at} runs from {lo} to {hi}, not {a} to {b}: {out:?}");
    }
}

#[test]
fn the_lines_run_across_the_room_under_a_heading_at_the_top() {
    // The room is from (2.25, 2.25) to (6.75, 5.25): the heading strip of 0.5 inch and the margin are outside it.
    let doc = vector_page();
    // The left side and the top land on the room's sides.
    let out = drag(&doc, &settings(), square(2.3, 4.2), &[]);
    runs(&out, Axis::X, 2.25, (2.25, 5.25));
    runs(&out, Axis::Y, 5.25, (2.25, 6.75));
    // The middles land on the room's middle lines.
    let out = drag(&doc, &settings(), square(3.95, 3.3), &[]);
    runs(&out, Axis::X, 4.5, (2.25, 5.25));
    runs(&out, Axis::Y, 3.75, (2.25, 6.75));
}

/// A container from (2, 2) to (7, 6) with its heading strip of 0.5 inch at the left (`DiaCraftContainerHeading` 3) and a margin of 0.25: the room is from (2.75, 2.25) to (6.75, 5.75).
fn side_heading_page() -> Document {
    let c = container(10, (2.0, 2.0, 7.0, 6.0), 0.5, 0.25).row_cell("User", None, RowKey::name("DiaCraftContainerHeading"), "Value", "3");
    page_of(vec![c])
}

#[test]
fn the_lines_run_across_the_room_beside_a_heading_at_the_side() {
    let doc = side_heading_page();
    let out = drag(&doc, &settings(), square(2.8, 4.7), &[]);
    runs(&out, Axis::X, 2.75, (2.25, 5.75));
    runs(&out, Axis::Y, 5.75, (2.75, 6.75));
    let out = drag(&doc, &settings(), square(4.2, 3.45), &[]);
    runs(&out, Axis::X, 4.75, (2.25, 5.75));
    runs(&out, Axis::Y, 4.0, (2.75, 6.75));
}

#[test]
fn the_lines_run_across_the_room_of_a_container_with_no_heading() {
    // A container with no strip of ours: the room is the box less the margin, from (2.25, 2.25) to (6.75, 5.75).
    let plain = rect(10, (2.0, 2.0, 7.0, 6.0)).row_cell("User", None, RowKey::name("msvStructureType"), "Value", "Container").row_cell(
        "User",
        None,
        RowKey::name("DiaCraftContainerMargin"),
        "Value",
        "0.25",
    );
    let doc = page_of(vec![plain]);
    let out = drag(&doc, &settings(), square(2.3, 4.7), &[]);
    runs(&out, Axis::X, 2.25, (2.25, 5.75));
    runs(&out, Axis::Y, 5.75, (2.25, 6.75));
}
