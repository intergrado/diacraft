//! The figures that set the Data Flow arrows, the Start state, the two views, the Type and the Submachine state apart from their neighbors: read from the drawn geometry of real drops, in page inches.

use diacraft_doc::{CellAddr, Document, Member, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::draw::worked::Worked;
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Affine, BezPath, Rect, Shape as _, Size};
use serde_json::json;

use super::{Scratch, drawing, drop_at, inches, near, page_of, points_of, run};
use crate::stencil::families::stencils2_support as support;

/// The arrows of Data Flow, with the share of their length they reach above (+) or below (-) the line of their ends.
pub(super) const ARROWS: [(&str, f64); 4] = [
    ("data-flow.center-to-center-1", 0.25),
    ("data-flow.center-to-center-2", -0.25),
    ("data-flow.loop-on-center", -1.3),
    ("data-flow.loop-on-center-2", -1.0 / 1.3),
];

/// A shown section of a shape or of a member of it, in page inches, with the name of the member that draws it ("" for the shape itself).
struct Section {
    member: String,
    fill: bool,
    line: bool,
    path: BezPath,
}

fn member_name(doc: &Document, group: &ShapeRef, member: &ShapeRef) -> String {
    let (Some(group), Some(member)) = (doc.shape(group), doc.shape(member)) else { return String::new() };
    if let Some(name) = member.name.as_deref() {
        return name.to_owned();
    }
    let from = group.master.and_then(|m| doc.master(m)).zip(member.master_shape).and_then(|(master, own)| {
        master.shapes.iter().flat_map(|top| top.children.iter()).find(|c| c.id == own).map(|c| c.name.as_deref().unwrap_or("").to_owned())
    });
    from.unwrap_or_default()
}

/// The shown sections of the shape `id` and of its members.
fn sections(s: &Session, id: u32) -> Vec<Section> {
    let doc = s.document().unwrap();
    let top = doc.find_shape(Owner::Page(page_of(s)), id).unwrap();
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let mut out = Vec::new();
    let mut stack = vec![(top, Affine::IDENTITY, String::new())];
    while let Some((at, parent, name)) = stack.pop() {
        let sheet = SheetRef::Shape(at.clone());
        let n = |cell: &str| worked.number_at(&res, &sheet, &CellAddr::direct(cell)).unwrap_or(0.0);
        let mirror = |cell: &str| if n(cell) == 0.0 { 1.0 } else { -1.0 };
        let place = parent
            * Affine::translate((n("PinX"), n("PinY")))
            * Affine::rotate(n("Angle"))
            * Affine::scale_non_uniform(mirror("FlipX"), mirror("FlipY"))
            * Affine::translate((-n("LocPinX"), -n("LocPinY")));
        for key in res.effective_sections(&sheet, "Geometry").unwrap_or_default() {
            let flag = |cell: &str| worked.number_at(&res, &sheet, &CellAddr::in_section("Geometry", key.ix, cell)).unwrap_or(0.0) != 0.0;
            if flag("NoShow") {
                continue;
            }
            let rows = res.effective_rows(&sheet, &key).unwrap_or_default();
            let (rows, _) = worked.geom_rows(&sheet, &key, &rows);
            let built = build_paths(&rows, Size::new(n("Width"), n("Height"))).unwrap_or_else(|e| panic!("a section cannot be drawn: {e}"));
            out.push(Section { member: name.clone(), fill: !flag("NoFill"), line: !flag("NoLine"), path: place * built.stroke });
        }
        for member in res.effective_members(&at).unwrap_or_default() {
            let (Member::Local(child) | Member::Omitted(child)) = member;
            let child_name = member_name(doc, &at, &child);
            stack.push((child, place, child_name));
        }
    }
    out
}

/// The one section an arrow draws: its line, and the box of it on the page.
fn arrow_box(s: &Session, id: u32) -> Rect {
    let drawn = sections(s, id);
    assert_eq!(drawn.len(), 1, "an arrow draws one path");
    assert!(drawn[0].line, "the path is a line");
    drawn[0].path.bounding_box()
}

/// The box of the arrow reaches `share` of its length from the line of its ends, and no farther on the other side.
#[track_caller]
fn reaches(s: &mut Session, id: u32, share: f64, what: &str) {
    let (length, pin) = (inches(s, id, "Width"), inches(s, id, "PinY"));
    let drawn = arrow_box(s, id);
    let (reach, flat) = if share > 0.0 { (drawn.y1 - pin, drawn.y0 - pin) } else { (pin - drawn.y0, pin - drawn.y1) };
    assert!(near(reach, share.abs() * length, 0.002), "{what}: reaches {reach} in, not {}", share.abs() * length);
    assert!(flat.abs() < 0.002, "{what}: nothing on the other side of its ends ({flat})");
    assert!(near(drawn.width(), length, 0.002), "{what}: as wide as its ends are apart ({} of {length})", drawn.width());
}

#[test]
fn each_arrow_of_data_flow_is_an_arc_or_a_loop_of_its_own_height_with_an_arrowhead_at_its_end() {
    for (master, share) in ARROWS {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, "data-flow", master, 4.0, 4.0);
        reaches(&mut s, id, share, master);
        assert!(!sections(&s, id)[0].fill, "{master}: the path is not filled");
        assert!(near(inches(&mut s, id, "EndArrow"), 4.0, 0.001), "{master}: its arrowhead stands at its end");
        assert!(near(inches(&mut s, id, "BeginArrow"), 0.0, 0.001), "{master}");
    }
}

#[test]
fn the_ink_of_each_arrow_of_data_flow_keeps_to_its_path() {
    // The line's weight and the arrowhead reach a little beyond the path.
    const BESIDE: f64 = 0.15;
    for (master, _) in ARROWS {
        let spec = support::masters_of("data-flow").iter().find(|spec| spec.id == master).unwrap();
        let (s, id, ink) = support::ink_of("data-flow", spec, None);
        let path = arrow_box(&s, id);
        let ink = Rect::new(ink.0, ink.1, ink.2, ink.3);
        assert_eq!(path.inflate(BESIDE, BESIDE).union(ink), path.inflate(BESIDE, BESIDE), "{master}: ink {ink:?} leaves the path {path:?}");
        assert!(ink.height() > path.height() - 0.02, "{master}: the whole path is inked: {ink:?}, {path:?}");
    }
}

/// The index of the connection point at the share `(x, y)` of the box of `id`.
fn point_at(s: &mut Session, id: u32, (x, y): (f64, f64)) -> u32 {
    let (w, h) = (inches(s, id, "Width"), inches(s, id, "Height"));
    let points = points_of(s.document().unwrap(), page_of(s), id);
    let at = points.iter().position(|(px, py)| near(*px, x * w, 0.002) && near(*py, y * h, 0.002));
    u32::try_from(at.unwrap_or_else(|| panic!("no point at {x} {y}: {points:?}"))).unwrap()
}

fn glue(s: &mut Session, line: u32, end: &str, shape: u32, at: (f64, f64)) {
    let point = point_at(s, shape, at);
    let page = page_of(s);
    run(s, "connector.reconnect", json!({"page": page, "id": line, "end": end, "target": {"id": shape, "point": point}}));
}

#[test]
fn an_arc_glued_between_two_processes_keeps_its_ends_when_one_moves_and_its_bow_on_its_side() {
    let mut s = drawing("metric");
    let a = drop_at(&mut s, "data-flow", "data-flow.data-process", 2.0, 5.0);
    let b = drop_at(&mut s, "data-flow", "data-flow.data-process", 6.0, 5.0);
    let arc = drop_at(&mut s, "data-flow", "data-flow.center-to-center-1", 4.0, 2.0);
    glue(&mut s, arc, "begin", a, (0.5, 0.5));
    glue(&mut s, arc, "end", b, (0.5, 0.5));
    assert!(near(inches(&mut s, arc, "BeginX"), inches(&mut s, a, "PinX"), 0.002));
    assert!(near(inches(&mut s, arc, "EndX"), inches(&mut s, b, "PinX"), 0.002));
    reaches(&mut s, arc, 0.25, "the glued arc");
    run(&mut s, "shape.move", json!({"ids": [b], "page": 1, "dx": 1.0, "dy": 0.0}));
    assert!(near(inches(&mut s, arc, "EndX"), inches(&mut s, b, "PinX"), 0.002), "the end follows the moved process");
    assert!(near(inches(&mut s, arc, "BeginX"), inches(&mut s, a, "PinX"), 0.002), "the other end stays");
    reaches(&mut s, arc, 0.25, "after the move the bow keeps its quarter of the new length, on the same side");
}

#[test]
fn a_flip_mirrors_the_bow_of_an_arc() {
    let mut s = drawing("metric");
    let arc = drop_at(&mut s, "data-flow", "data-flow.center-to-center-1", 4.0, 4.0);
    run(&mut s, "shape.flip", json!({"ids": [arc], "axis": "horizontal"}));
    reaches(&mut s, arc, 0.25, "flipped left to right, the bow stays above");
    run(&mut s, "shape.flip", json!({"ids": [arc], "axis": "vertical"}));
    reaches(&mut s, arc, -0.25, "flipped top to bottom, the bow goes below");
    run(&mut s, "shape.flip", json!({"ids": [arc], "axis": "vertical"}));
    reaches(&mut s, arc, 0.25, "flipped back");
}

#[test]
fn a_loop_glued_to_one_process_at_both_ends_keeps_both_ends_on_it() {
    let mut s = drawing("metric");
    let process = drop_at(&mut s, "data-flow", "data-flow.data-process", 4.0, 5.0);
    let around = drop_at(&mut s, "data-flow", "data-flow.loop-on-center", 4.0, 2.0);
    glue(&mut s, around, "begin", process, (0.0, 0.5));
    glue(&mut s, around, "end", process, (1.0, 0.5));
    let across = inches(&mut s, process, "Width");
    assert!(near(inches(&mut s, around, "Width"), across, 0.002), "the ends are a diameter apart");
    reaches(&mut s, around, -1.3, "the loop is 1.3 times as high as its ends are apart");
    run(&mut s, "shape.move", json!({"ids": [process], "page": 1, "dx": 1.0, "dy": 0.5}));
    let (left, middle) = (inches(&mut s, process, "PinX") - across / 2.0, inches(&mut s, process, "PinY"));
    assert!(near(inches(&mut s, around, "BeginX"), left, 0.002) && near(inches(&mut s, around, "BeginY"), middle, 0.002), "the begin follows");
    assert!(near(inches(&mut s, around, "EndX"), left + across, 0.002) && near(inches(&mut s, around, "EndY"), middle, 0.002), "the end follows");
}

#[test]
fn an_arc_keeps_its_path_through_a_save_as_vsdx_and_as_odg() {
    let mut s = drawing("metric");
    let arc = drop_at(&mut s, "data-flow", "data-flow.center-to-center-1", 4.0, 4.0);
    let held = arrow_box(&s, arc);
    for name in ["arc.vsdx", "arc.odg"] {
        let dir = Scratch::new();
        let path = dir.path().join(name);
        run(&mut s, "file.save_as", json!({"path": path.to_str().unwrap()}));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({"path": path.to_str().unwrap()}));
        let read = again.document().unwrap().pages.iter().next().unwrap().shapes.iter().next().unwrap().id;
        let box_again = arrow_box(&again, read);
        for (got, want) in [(box_again.x0, held.x0), (box_again.y0, held.y0), (box_again.x1, held.x1), (box_again.y1, held.y1)] {
            assert!(near(got, want, 0.01), "{name}: {box_again:?} is not {held:?}");
        }
    }
}

/// The sections of the member `name`.
fn of_member(s: &Session, id: u32, name: &str) -> Vec<Section> {
    sections(s, id).into_iter().filter(|section| section.member == name).collect()
}

#[test]
fn the_start_state_holds_a_filled_ring_as_wide_as_its_handle_says() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "data-flow", "data-flow.start-state", 4.0, 4.0);
    let across = inches(&mut s, id, "Width");
    let thickness = |s: &Session| {
        let ring = of_member(s, id, "Ring");
        assert_eq!(ring.len(), 2, "a ring is two circles");
        assert!(ring.iter().all(|section| section.fill && !section.line), "filled, no line of their own");
        let widths: Vec<f64> = ring.iter().map(|section| section.path.bounding_box().width()).collect();
        (widths[0] - widths[1]).abs() / 2.0
    };
    assert!(near(thickness(&s), 0.12 * across, 0.002), "0.12 of the width: {} of {across}", thickness(&s));
    assert!(of_member(&s, id, "Circle").iter().all(|section| section.line), "the outer circle is drawn");
    run(&mut s, "sheet.set_cell", json!({"id": id, "page": 1, "cell": "Controls.Row_1.X", "formula": "Width*0.2"}));
    assert!(near(thickness(&s), 0.24 * across, 0.002), "the handle sets the width: {}", thickness(&s));
}

#[test]
fn a_view_has_a_dashed_outline_and_a_solid_band_line() {
    for (stencil, master) in [("entity-relationship", "entity-relationship.view"), ("object-relational", "object-relational.view")] {
        let mut s = drawing("metric");
        let id = drop_at(&mut s, stencil, master, 4.0, 4.0);
        let outline = of_member(&s, id, "Outline");
        let band = of_member(&s, id, "Band");
        assert_eq!((outline.len(), band.len()), (1, 1), "{master}");
        assert!(band[0].line && !band[0].fill, "{master}: the band is a line");
        assert!(band[0].path.bounding_box().height() < 0.002, "{master}: the band line is level");
        let at = s.document().unwrap().find_shape(Owner::Page(page_of(&s)), id).unwrap();
        let res = Resolver::new(s.document().unwrap());
        let worked = Worked::new(s.document().unwrap());
        let patterns: Vec<(String, f64)> = res
            .effective_members(&at)
            .unwrap_or_default()
            .into_iter()
            .map(|member| {
                let (Member::Local(child) | Member::Omitted(child)) = member;
                let name = member_name(s.document().unwrap(), &at, &child);
                let pattern = worked.number_at(&res, &SheetRef::Shape(child), &CellAddr::direct("LinePattern")).unwrap_or(1.0);
                (name, pattern)
            })
            .collect();
        assert!(patterns.contains(&("Outline".to_owned(), 2.0)), "{master}: a dashed outline: {patterns:?}");
        assert!(patterns.contains(&("Band".to_owned(), 1.0)), "{master}: a solid band line: {patterns:?}");
    }
}

/// The level lines of the shape, as their heights above the bottom of its box in millimetres, the highest first.
fn level_lines(s: &mut Session, id: u32) -> Vec<f64> {
    let bottom = inches(s, id, "PinY") - inches(s, id, "Height") / 2.0;
    let mut levels: Vec<f64> = sections(s, id)
        .iter()
        .filter(|section| !section.fill && section.path.bounding_box().height() < 0.002)
        .map(|section| (section.path.bounding_box().y0 - bottom) * 25.4)
        .collect();
    levels.sort_by(|a, b| b.total_cmp(a));
    levels
}

#[test]
fn a_type_has_a_double_line_under_its_band() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "object-relational", "object-relational.type", 4.0, 4.0);
    let tall = inches(&mut s, id, "Height") * 25.4;
    let levels = level_lines(&mut s, id);
    assert_eq!(levels.len(), 2, "two lines under the band: {levels:?}");
    assert!(near(tall - levels[0], 3.5, 0.02) && near(levels[0] - levels[1], 1.5, 0.02), "{levels:?} in a box {tall} mm tall");
}

#[test]
fn a_submachine_state_shows_two_linked_boxes_at_the_lower_right_of_its_body() {
    let mut s = drawing("metric");
    let id = drop_at(&mut s, "uml-state", "uml-state.submachine-state", 4.0, 4.0);
    let (w, h) = (inches(&mut s, id, "Width"), inches(&mut s, id, "Height"));
    let (left, bottom) = (inches(&mut s, id, "PinX") - w / 2.0, inches(&mut s, id, "PinY") - h / 2.0);
    let small: Vec<Rect> =
        sections(&s, id).iter().map(|section| section.path.bounding_box()).filter(|b| b.width() < 0.2 * w && b.height() > 0.05 * h).collect();
    assert_eq!(small.len(), 2, "two small boxes: {small:?}");
    let (x0, x1) = (small.iter().map(|b| b.x0).fold(f64::MAX, f64::min), small.iter().map(|b| b.x1).fold(f64::MIN, f64::max));
    assert!(near(x1 - x0, 0.3 * w, 0.002), "0.3 of the width together: {}", x1 - x0);
    assert!(x0 - left > 0.55 * w, "at the right: {x0}");
    assert!(small.iter().all(|b| b.y1 - bottom < 0.5 * h), "in the lower half, the body");
}
