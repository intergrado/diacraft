//! A paste on a page of another drawing scale: it follows the range of eight as a drop of a master does. Up to a ratio of eight
//! the copies keep their drawing units and nothing is written; beyond it they keep their size on paper, each top-level shape with its `Width`, `Height`, place and
//! `DropOnPageScale`. A page whose `DrawingScaleType` is 0 has no scale, whatever its two scale cells say.
//!
//! Lengths are inches as the cells hold them (drawing units). The page copied from is page 1, 11 by 8.5 inches at 1:1, unless a test says another.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, Document, Owner, Resolver, ShapeType, SheetRef};
use diacraft_engine::draw::{shape_corners, units_per_inch};
use diacraft_engine::external::Kind;
use diacraft_engine::{ClipboardOffer, Session};
use diacraft_native::fragment;
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::copy::clip_shapes::{fragment_of, paste_from};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::io::across::across::png;
use crate::io::clipboard::external_command::read_of;
use crate::{blank_session, check_session, run, snapshot};

/// 1/4 in = 1 ft.
pub(crate) const ARCHITECTURAL: &str = "arch_1_4";

/// Where a shape is and how big, in drawing units: its width and height along its own axes, and the middle of its box.
pub(crate) type Frame = ((f64, f64), (f64, f64));

#[track_caller]
pub(crate) fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() <= 1.0e-6 * (1.0 + want.abs()), "{what}: got {got}, want {want}");
}

pub(crate) fn ids_of(result: &Json) -> Vec<u32> {
    result["ids"].as_array().unwrap().iter().map(|v| u32::try_from(v.as_u64().unwrap()).unwrap()).collect()
}

/// A page added with the drawing scale `scale` gives, the parameters of `page.scale`.
pub(crate) fn page_at(s: &mut Session, scale: &Json) -> u32 {
    let page = id_of(&run(s, "page.add", json!({})));
    let mut params = scale.clone();
    params["page"] = json!(page);
    run(s, "page.scale", params);
    page
}

pub(crate) fn architectural(s: &mut Session) -> u32 {
    page_at(s, &json!({ "preset": ARCHITECTURAL }))
}

/// Writes a cell of a page's own sheet.
pub(crate) fn set_page_cell(s: &mut Session, page: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": page, "cell": cell, "formula": formula}));
}

/// The cell `name` directly under shape `id` of `page`, by inheritance.
#[track_caller]
pub(crate) fn number(d: &Document, page: u32, id: u32, name: &str) -> f64 {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    let res = Resolver::new(d);
    let found = res.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).unwrap_or_else(|| panic!("shape {id} has no {name}"));
    found.value.cell.and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or_else(|| panic!("shape {id}: {name} is no number"))
}

/// The cell `name` that shape `id` of `page` holds itself.
pub(crate) fn own(d: &Document, page: u32, id: u32, name: &str) -> Option<Cell> {
    d.shape(&d.find_shape(Owner::Page(page), id)?)?.sheet.cell(name).cloned()
}

pub(crate) fn formula(d: &Document, page: u32, id: u32, name: &str) -> Option<String> {
    own(d, page, id, name)?.formula.text().map(str::to_owned)
}

pub(crate) fn frame(d: &Document, page: u32, id: u32) -> Frame {
    let c = shape_corners(d, page, id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    ((number(d, page, id, "Width"), number(d, page, id, "Height")), ((c[0].0 + c[2].0) / 2.0, (c[0].1 + c[2].1) / 2.0))
}

/// Shape `id` of `page` has the size and the middle `want`, times `by`.
#[track_caller]
pub(crate) fn assert_frame(what: &str, d: &Document, page: u32, id: u32, want: Frame, by: f64) {
    let got = frame(d, page, id);
    near(&format!("{what}: Width"), got.0.0, want.0.0 * by);
    near(&format!("{what}: Height"), got.0.1, want.0.1 * by);
    near(&format!("{what}: middle x"), got.1.0, want.1.0 * by);
    near(&format!("{what}: middle y"), got.1.1, want.1.1 * by);
}

/// The corners of shape `id` of `page` are `want` times `by`: its size, turn, flips and place on paper are the same.
#[track_caller]
pub(crate) fn assert_corners(what: &str, d: &Document, page: u32, id: u32, want: [(f64, f64); 4], by: f64) {
    let got = shape_corners(d, page, id).unwrap_or_else(|| panic!("{what}: no shape {id} on page {page}"));
    for (g, w) in got.iter().zip(want) {
        assert!((g.0 - w.0 * by).abs() < 1.0e-5 && (g.1 - w.1 * by).abs() < 1.0e-5, "{what}: corners {got:?}, want {want:?} times {by}");
    }
}

/// A rectangle of page 1, `width` by `height` with its lower-left corner at (`x`, `y`).
pub(crate) fn rectangle(s: &mut Session, (x, y): (f64, f64), (width, height): (f64, f64)) -> u32 {
    let id = drop_shape(s, "rectangle", x + width / 2.0, y + height / 2.0);
    run(s, "shape.resize", json!({"id": id, "x": x, "y": y, "width": width, "height": height}));
    id
}

/// Copies shapes of page 1.
fn copy(s: &mut Session, ids: &[u32]) {
    run(s, "edit.copy", json!({"ids": ids, "page": 1}));
}

/// Pastes on `page` with no place → the shapes made.
fn paste(s: &mut Session, page: u32) -> Vec<u32> {
    let made = ids_of(&run(s, "edit.paste", json!({ "page": page })));
    check_session(s).unwrap();
    made
}

/// Whether two shapes hold the same cells and text and as many members.
fn same_cells(a: &diacraft_doc::Shape, b: &diacraft_doc::Shape) -> bool {
    a.sheet == b.sheet && a.text == b.text && a.children.len() == b.children.len()
}

// ---- the two trials ----------------------------------------------------------------------------------------------------------------

#[test]
fn a_rectangle_pasted_on_an_architectural_page_keeps_its_size_on_the_paper() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
    run(&mut s, "shape.set_text", json!({"id": id, "text": "abc"}));
    let (was, weight) = (frame(doc(&s), 1, id), number(doc(&s), 1, id, "LineWeight"));
    let page = architectural(&mut s);
    copy(&mut s, &[id]);
    let new = paste(&mut s, page)[0];
    let d = doc(&s);
    assert_frame("on the paper", d, page, new, was, 48.0);
    near("Width", number(d, page, new, "Width"), 96.0);
    near("Height", number(d, page, new, "Height"), 48.0);
    near("DropOnPageScale", number(d, page, new, "DropOnPageScale"), 48.0);
    near("the line weight stays", number(d, page, new, "LineWeight"), weight);
    let sized = |page: u32, id: u32| run_text_size(&s, page, id);
    assert_eq!(sized(page, new), sized(1, id), "the text size stays");
}

/// The text size of a shape's first run, as the resolver reads it.
pub(crate) fn run_text_size(s: &Session, page: u32, id: u32) -> Option<String> {
    let d = doc(s);
    let at = SheetRef::Shape(d.find_shape(Owner::Page(page), id)?);
    let addr = CellAddr::in_row("Character", None, diacraft_doc::RowKey::Ix(0), "Size");
    Resolver::new(d).resolve(&at, &addr)?.value.cell?.value.as_ref().map(|v| v.text().to_owned())
}

#[test]
fn a_page_whose_scale_type_is_none_is_pasted_on_in_drawing_units_whatever_its_scale_cells_say() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
    let was = frame(doc(&s), 1, id);
    copy(&mut s, &[id]);
    // Only the two scale cells are written, and the type says no scale.
    let cells_alone = id_of(&run(&mut s, "page.add", json!({})));
    for (cell, value) in [("PageScale", "0.25 in"), ("DrawingScale", "1 ft"), ("DrawingScaleType", "0")] {
        set_page_cell(&mut s, cells_alone, cell, value);
    }
    // An architectural page of which only the type is set back.
    let set_back = architectural(&mut s);
    set_page_cell(&mut s, set_back, "DrawingScaleType", "0");
    for page in [cells_alone, set_back] {
        near("the page is drawn at its scale", units_per_inch(doc(&s), page), 48.0);
        let new = ids_of(&run(&mut s, "edit.paste", json!({"page": page, "x": 5.0, "y": 4.0})))[0];
        let d = doc(&s);
        assert_eq!(frame(d, page, new).0, was.0, "the drawing units are kept");
        near("DropOnPageScale", number(d, page, new, "DropOnPageScale"), 1.0);
        assert!(own(d, page, new, "DropOnPageScale").is_none(), "nothing is written");
        check_session(&s).unwrap();
    }
    // A page of type 0 copied from is one with no scale too: its shape is a wall of 8 by 4 ft that is 2 by 1 in on a page at 1:48, and keeps its drawing units on a page at 1:1.
    let wall = ids_of(&run(&mut s, "edit.paste", json!({"page": set_back, "x": 5.0, "y": 4.0})))[0];
    run(&mut s, "edit.copy", json!({"ids": [wall], "page": set_back}));
    let back = ids_of(&run(&mut s, "edit.paste", json!({"page": 1, "x": 5.0, "y": 4.0})))[0];
    assert_eq!(frame(doc(&s), 1, back).0, was.0, "from a page of type 0");
    // And back on a page that says its scale.
    let scaled = architectural(&mut s);
    let new = paste(&mut s, scaled)[0];
    near("on a page with a scale", number(doc(&s), scaled, new, "Width"), 96.0);
}

/// The factor a shape holds is taken times the ratio of each paste: 48 on the scaled page, 48 again for a paste on that page, and 1 back on the first page.
#[test]
fn the_factor_goes_with_the_shape_from_paste_to_paste() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
    let page = architectural(&mut s);
    copy(&mut s, &[id]);
    let there = paste(&mut s, page)[0];
    run(&mut s, "edit.copy", json!({"ids": [there], "page": page}));
    let again = paste(&mut s, page)[0];
    let back = paste(&mut s, 1)[0];
    let d = doc(&s);
    for (what, on, id, size, factor) in
        [("there", page, there, (96.0, 48.0), 48.0), ("there again", page, again, (96.0, 48.0), 48.0), ("back", 1, back, (2.0, 1.0), 1.0)]
    {
        near(&format!("{what}: Width"), number(d, on, id, "Width"), size.0);
        near(&format!("{what}: Height"), number(d, on, id, "Height"), size.1);
        near(&format!("{what}: DropOnPageScale"), number(d, on, id, "DropOnPageScale"), factor);
    }
}

// ---- the range of eight --------------------------------------------------------------------------------------------------------------

#[test]
fn up_to_a_ratio_of_eight_the_drawing_units_are_kept_and_beyond_it_the_size_on_the_paper() {
    let custom = |drawing: f64| json!({"paper": 1.0, "drawing": drawing});
    let cases = [
        (custom(2.0), None),
        (json!({"preset": "mech_1_8"}), None),
        (custom(1.0 / 8.0), None),
        (custom(9.0), Some(9.0)),
        (custom(10.0), Some(10.0)),
        (json!({ "preset": ARCHITECTURAL }), Some(48.0)),
        (json!({"preset": "metric_20_1"}), Some(0.05)),
    ];
    for (scale, ratio) in cases {
        let mut s = blank_session();
        let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
        let was = frame(doc(&s), 1, id);
        let page = page_at(&mut s, &scale);
        copy(&mut s, &[id]);
        let new = paste(&mut s, page)[0];
        let d = doc(&s);
        assert_frame(&scale.to_string(), d, page, new, was, ratio.unwrap_or(1.0));
        near(&format!("{scale}: DropOnPageScale"), number(d, page, new, "DropOnPageScale"), ratio.unwrap_or(1.0));
        assert_eq!(own(d, page, new, "DropOnPageScale").is_some(), ratio.is_some(), "{scale}: written beyond the range alone");
    }
}

#[test]
fn a_paste_on_a_page_of_the_same_scale_changes_no_cell() {
    for scale in [json!({"preset": "none"}), json!({ "preset": ARCHITECTURAL })] {
        let mut s = blank_session();
        let mut on_first = scale.clone();
        on_first["page"] = json!(1);
        run(&mut s, "page.scale", on_first);
        let a = drop_shape(&mut s, "rectangle", 3.0, 4.0);
        let b = drop_shape(&mut s, "ellipse", 7.0, 4.0);
        let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
        let single = drop_shape(&mut s, "process", 5.0, 6.0);
        let page = page_at(&mut s, &scale);
        copy(&mut s, &[single]);
        let new = paste(&mut s, page)[0];
        let d = doc(&s);
        let shape = |page: u32, id: u32| d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
        assert!(same_cells(shape(page, new), shape(1, single)), "{scale}: the cells are the original's");
        let was = shape_corners(d, 1, group).unwrap();
        copy(&mut s, &[group]);
        let again = paste(&mut s, page)[0];
        assert_corners("the group", doc(&s), page, again, was, 1.0);
        assert!(own(doc(&s), page, again, "DropOnPageScale").map(|c| c.value) == own(doc(&s), 1, group, "DropOnPageScale").map(|c| c.value));
    }
}

// ---- several shapes ------------------------------------------------------------------------------------------------------------------

#[test]
fn two_rectangles_and_their_connector_keep_their_arrangement_on_the_paper_and_the_glue() {
    let mut s = blank_session();
    // Two rectangles of 2 by 1 in with a gap of 1 in, a connector glued to both, and a third shape beside them.
    let (a, b) = (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
    let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let third = drop_shape(&mut s, "ellipse", 8.5, 6.5);
    let was: Vec<[(f64, f64); 4]> = [a, b, third].iter().map(|id| shape_corners(doc(&s), 1, *id).unwrap()).collect();
    let page = architectural(&mut s);
    copy(&mut s, &[a, b, link, third]);
    let made = paste(&mut s, page);
    let d = doc(&s);
    let (first, second, wire, ellipse) = (made[0], made[1], made[2], made[3]);
    for id in [first, second] {
        assert_eq!(frame(d, page, id).0, (96.0, 48.0), "8 by 4 ft");
        near("DropOnPageScale", number(d, page, id, "DropOnPageScale"), 48.0);
    }
    near("the pins are 144 in apart", number(d, page, second, "PinX") - number(d, page, first, "PinX"), 144.0);
    near("the gap is 48 in", number(d, page, second, "PinX") - number(d, page, first, "PinX") - 96.0, 48.0);
    for (id, was) in [first, second, ellipse].into_iter().zip(was) {
        assert_corners("the arrangement", d, page, id, was, 48.0);
    }
    let mut glued: Vec<(String, u32)> = d
        .page(page)
        .unwrap()
        .connects
        .iter()
        .filter(|c| c.from_sheet == wire)
        .map(|c| (c.from_cell.as_deref().unwrap_or("").to_owned(), c.to_sheet))
        .collect();
    glued.sort();
    assert_eq!(glued, [("BeginX".to_owned(), first), ("EndX".to_owned(), second)], "the connector is glued to both copies");
    for cell in ["BeginX", "EndX"] {
        assert_eq!(formula(d, page, wire, cell), formula(d, 1, link, cell), "{cell}: glued to the whole shape");
    }
    let ends = |page: u32, id: u32| ["BeginX", "BeginY", "EndX", "EndY"].map(|cell| number(d, page, id, cell));
    for (got, want) in ends(page, wire).into_iter().zip(ends(1, link)) {
        near("an end of the connector", got, want * 48.0);
    }
    // It is routed again: its path runs from end to end.
    let c = shape_corners(d, page, wire).unwrap();
    let across = c.iter().map(|p| p.0).fold(f64::NEG_INFINITY, f64::max) - c.iter().map(|p| p.0).fold(f64::INFINITY, f64::min);
    near("the connector is as long as the gap", across, 48.0);
    // The copies move as shapes glued to it do.
    run(&mut s, "shape.move", json!({"ids": [second], "page": page, "dx": 1.0, "dy": 0.0}));
    near("the end follows", number(doc(&s), page, wire, "EndX"), number(doc(&s), page, second, "PinX") - 48.0);
}

#[test]
fn a_connector_with_a_bend_is_routed_again_at_the_size_of_the_paper() {
    let mut s = blank_session();
    let (a, b) = (rectangle(&mut s, (1.0, 1.0), (2.0, 1.0)), rectangle(&mut s, (6.0, 5.0), (2.0, 1.0)));
    let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let loose = id_of(&run(&mut s, "connector.add", json!({"from": {"x": 1.0, "y": 7.0}, "to": {"x": 4.0, "y": 8.0}})));
    let route = |d: &Document, page: u32, id: u32| -> Vec<(f64, f64)> {
        let at = SheetRef::Shape(d.find_shape(Owner::Page(page), id).unwrap());
        let res = Resolver::new(d);
        let rows = res.effective_rows(&at, &diacraft_doc::SectionKey::new("Geometry", Some(0))).unwrap();
        let (left, bottom) =
            (number(d, page, id, "PinX") - number(d, page, id, "LocPinX"), number(d, page, id, "PinY") - number(d, page, id, "LocPinY"));
        rows.iter()
            .map(|row| {
                let at = |name: &str| {
                    row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
                };
                (left + at("X"), bottom + at("Y"))
            })
            .collect()
    };
    let page = architectural(&mut s);
    copy(&mut s, &[a, b, link, loose]);
    let made = paste(&mut s, page);
    let d = doc(&s);
    for (new, old) in [(made[2], link), (made[3], loose)] {
        let (got, want) = (route(d, page, new), route(d, 1, old));
        assert!(got.len() > 2, "the route has a bend: {got:?}");
        let (first, last) = (got.first().unwrap(), got.last().unwrap());
        let (begin, end) = (want.first().unwrap(), want.last().unwrap());
        near("the route begins at its shape", first.0, begin.0 * 48.0);
        near("the route begins at its shape", first.1, begin.1 * 48.0);
        near("the route ends at its shape", last.0, end.0 * 48.0);
        near("the route ends at its shape", last.1, end.1 * 48.0);
    }
}

#[test]
fn a_group_is_sized_and_its_members_follow_by_their_formulas() {
    let mut s = blank_session();
    let (a, b) = (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
    for id in [a, b] {
        run(&mut s, "shape.set_text", json!({"id": id, "text": "abc"}));
    }
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let was = frame(doc(&s), 1, group);
    assert_eq!(was.0, (5.0, 1.0));
    let page = architectural(&mut s);
    copy(&mut s, &[group]);
    let new = paste(&mut s, page)[0];
    let d = doc(&s);
    assert_frame("the group", d, page, new, was, 48.0);
    near("DropOnPageScale", number(d, page, new, "DropOnPageScale"), 48.0);
    let members = |page: u32, id: u32| -> Vec<u32> {
        d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap().children.iter().map(|member| member.id).collect()
    };
    for ((member, original), pin) in members(page, new).into_iter().zip(members(1, group)).zip([(48.0, 24.0), (192.0, 24.0)]) {
        near("a member's Width", number(d, page, member, "Width"), 96.0);
        near("a member's Height", number(d, page, member, "Height"), 48.0);
        near("a member's PinX", number(d, page, member, "PinX"), pin.0);
        near("a member's PinY", number(d, page, member, "PinY"), pin.1);
        for cell in ["Width", "Height", "PinX", "PinY"] {
            let (now, then) = (formula(d, page, member, cell), formula(d, 1, original, cell));
            assert!(now.is_some() && then.is_some(), "{cell} of a member is a formula of the group: {now:?}, {then:?}");
            assert_eq!(now.map(|f| f.replace(&format!("Sheet.{new}!"), "G!")), then.map(|f| f.replace(&format!("Sheet.{group}!"), "G!")), "{cell}");
        }
        assert_eq!(run_text_size(&s, page, member), run_text_size(&s, 1, original), "the text size stays");
    }
}

/// A member whose size and place are plain numbers goes by the stretch of its group, as in a resize: the group looks on the paper as it did.
#[test]
fn a_member_held_as_plain_numbers_is_carried_with_its_group() {
    let member =
        ShapeBuilder::new(2).cell("PinX", "1").cell("PinY", "0.5").cell("Width", "2").cell("Height", "1").cell("LocPinX", "1").cell("LocPinY", "0.5");
    let group = ShapeBuilder::new(1)
        .kind(ShapeType::Group)
        .cell("PinX", "4")
        .cell("PinY", "3")
        .cell("Width", "5")
        .cell("Height", "1")
        .formula("LocPinX", "Width*0.5", "2.5")
        .formula("LocPinY", "Height*0.5", "0.5")
        .child(member);
    let mut s = blank_session();
    let made = DocBuilder::new().page(1, PageBuilder::new().cell("PageWidth", "11").cell("PageHeight", "8.5").shape(group)).build();
    s.edit("Open", |d| {
        *d = made;
        Ok(())
    })
    .unwrap();
    let page = architectural(&mut s);
    copy(&mut s, &[1]);
    let new = paste(&mut s, page)[0];
    let d = doc(&s);
    assert_eq!(frame(d, page, new), ((240.0, 48.0), (192.0, 144.0)));
    let member = d.shape(&d.find_shape(Owner::Page(page), new).unwrap()).unwrap().children.get(0).unwrap().id;
    for (cell, want) in [("Width", 96.0), ("Height", 48.0), ("PinX", 48.0), ("PinY", 24.0)] {
        near(cell, number(d, page, member, cell), want);
    }
    assert!(own(d, page, member, "DropOnPageScale").is_none(), "no member holds a factor of its own");
}

/// The shape `id` of `page` and every shape inside it, a group before its members.
pub(crate) fn with_members(d: &Document, page: u32, id: u32) -> Vec<u32> {
    let mut out = Vec::new();
    let mut pending = vec![d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap()];
    while let Some(shape) = pending.pop() {
        out.push(shape.id);
        pending.extend(shape.children.iter().rev());
    }
    out
}

/// A group of shapes drawn with the tools holds their sizes and places as shares of its own, and the ends of a line as plain numbers: two rectangles in a group come to what was read, 96 by
/// 48 in at (48, 24) and (192, 24) in, and in a group of that group with a line each shape looks on the paper as it did.
#[test]
fn a_group_of_drawn_shapes_keeps_its_look_at_every_depth() {
    let mut s = blank_session();
    let draw = |s: &mut Session, tool: &str, from: [f64; 2], to: [f64; 2]| {
        id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [from, to]})))
    };
    let (a, b) = (draw(&mut s, "rectangle", [2.0, 4.0], [4.0, 5.0]), draw(&mut s, "rectangle", [5.0, 4.0], [7.0, 5.0]));
    let line = draw(&mut s, "line", [2.0, 6.0], [6.0, 7.0]);
    let pair = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    let whole = id_of(&run(&mut s, "shape.group", json!({"ids": [pair, line]})));
    let page = architectural(&mut s);
    copy(&mut s, &[whole]);
    let new = paste(&mut s, page)[0];
    let d = doc(&s);
    let (originals, copies) = (with_members(d, 1, whole), with_members(d, page, new));
    assert_eq!((originals.len(), copies.len()), (5, 5));
    for (original, copied) in originals.iter().zip(&copies) {
        assert_corners(&format!("the copy of shape {original}"), d, page, *copied, shape_corners(d, 1, *original).unwrap(), 48.0);
        near("the line weight stays", number(d, page, *copied, "LineWeight"), number(d, 1, *original, "LineWeight"));
        assert_eq!(own(d, page, *copied, "DropOnPageScale").is_some(), *copied == new, "the top shape alone holds a factor");
    }
    let members: Vec<u32> = originals.iter().zip(&copies).filter(|(original, _)| [a, b].contains(original)).map(|(_, copied)| *copied).collect();
    for (member, pin) in members.into_iter().zip([(48.0, 24.0), (192.0, 24.0)]) {
        for (cell, want) in [("Width", 96.0), ("Height", 48.0), ("PinX", pin.0), ("PinY", pin.1)] {
            near(cell, number(d, page, member, cell), want);
        }
    }
}

#[test]
fn a_turned_and_a_flipped_member_and_a_turned_shape_keep_their_look_on_the_paper() {
    let mut s = blank_session();
    let (a, b, c) =
        (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), drop_shape(&mut s, "right_triangle", 6.0, 4.5), rectangle(&mut s, (1.0, 1.0), (2.0, 1.0)));
    run(&mut s, "shape.rotate", json!({"ids": [a], "by": 30.0}));
    run(&mut s, "shape.flip", json!({"ids": [b], "axis": "horizontal"}));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    run(&mut s, "shape.rotate", json!({"ids": [group], "by": 20.0}));
    run(&mut s, "shape.rotate", json!({"ids": [c], "by": -35.0}));
    let corners = |d: &Document, page: u32, ids: &[u32]| ids.iter().map(|id| shape_corners(d, page, *id).unwrap()).collect::<Vec<_>>();
    let was = corners(doc(&s), 1, &[group, a, b, c]);
    let page = architectural(&mut s);
    copy(&mut s, &[group, c]);
    let made = paste(&mut s, page);
    let d = doc(&s);
    let at = |id: u32| d.shape(&d.find_shape(Owner::Page(page), id).unwrap()).unwrap();
    // The shapes stand in the order of the drawing: the turned rectangle is below the group.
    let (turned, grouped) = if at(made[0]).children.is_empty() { (made[0], made[1]) } else { (made[1], made[0]) };
    let members: Vec<u32> = at(grouped).children.iter().map(|m| m.id).collect();
    for ((what, id), was) in
        [("the group", grouped), ("the turned member", members[0]), ("the flipped member", members[1]), ("the shape", turned)].into_iter().zip(was)
    {
        assert_corners(what, d, page, id, was, 48.0);
    }
}

#[test]
fn a_member_copied_alone_out_of_a_turned_group_keeps_its_look_on_the_paper() {
    let mut s = blank_session();
    let (a, b) = (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
    let group = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    run(&mut s, "shape.rotate", json!({"ids": [group], "by": 25.0}));
    let was = shape_corners(doc(&s), 1, b).unwrap();
    let page = architectural(&mut s);
    copy(&mut s, &[b]);
    let new = paste(&mut s, page)[0];
    assert_corners("the member", doc(&s), page, new, was, 48.0);
}

// ---- lines, pictures, masters ------------------------------------------------------------------------------------------------------------

#[test]
fn a_line_and_an_arc_keep_their_ends_on_the_paper() {
    let mut s = blank_session();
    let line = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1.0, 2.0], [4.0, 6.0]]})));
    let arc = id_of(&run(&mut s, "shape.draw", json!({"page": 1, "tool": "arc", "points": [[5.0, 2.0], [8.0, 4.0]]})));
    let page = architectural(&mut s);
    copy(&mut s, &[line, arc]);
    let made = paste(&mut s, page);
    let d = doc(&s);
    for (new, old) in made.into_iter().zip([line, arc]) {
        for cell in ["BeginX", "BeginY", "EndX", "EndY", "Width", "Height"] {
            near(cell, number(d, page, new, cell), number(d, 1, old, cell) * 48.0);
        }
        near("Angle", number(d, page, new, "Angle"), number(d, 1, old, "Angle"));
        near("DropOnPageScale", number(d, page, new, "DropOnPageScale"), 48.0);
        near("LineWeight", number(d, page, new, "LineWeight"), number(d, 1, old, "LineWeight"));
        assert_corners("the box", d, page, new, shape_corners(d, 1, old).unwrap(), 48.0);
    }
}

#[test]
fn a_picture_of_another_drawing_keeps_its_size_on_the_paper() {
    let mut source = blank_session();
    let dir = Dir::new();
    let path = dir.path("shown.png");
    std::fs::write(&path, png(90)).unwrap();
    let shown = id_of(&run(&mut source, "insert.picture", json!({"path": path, "x": 4.0, "y": 3.0})));
    let was = frame(doc(&source), 1, shown);
    let image = number(doc(&source), 1, shown, "ImgWidth");
    copy(&mut source, &[shown]);
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({ "preset": ARCHITECTURAL }));
    let new = ids_of(&paste_from(&mut s, &fragment_of(&source)))[0];
    let d = doc(&s);
    assert_frame("the picture", d, 1, new, was, 48.0);
    near("the image fills its frame", number(d, 1, new, "ImgWidth"), image * 48.0);
}

/// Each number of the figure of shape `id` and of its members: the rows of their outlines, connection points and `User` cells, and the size and factor of each.
pub(crate) fn figure(d: &Document, page: u32, id: u32) -> Vec<(String, f64)> {
    let mut out = Vec::new();
    let mut pending = vec![d.find_shape(Owner::Page(page), id).unwrap()];
    let res = Resolver::new(d);
    while let Some(at) = pending.pop() {
        let sheet = SheetRef::Shape(at.clone());
        let place = out.len();
        for name in ["Width", "Height", "LocPinX", "LocPinY", "DropOnPageScale", "TxtWidth", "TxtHeight"] {
            let value = res.resolve(&sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number());
            out.extend(value.map(|n| (format!("{place} {name}"), n)));
        }
        for section in [("Geometry", Some(0)), ("Geometry", Some(1)), ("Connection", None), ("User", None)] {
            for row in res.effective_rows(&sheet, &diacraft_doc::SectionKey::new(section.0, section.1)).unwrap_or_default() {
                for (name, found) in &row.cells {
                    let value = found.value.cell.and_then(|c| c.value.as_ref()?.number());
                    out.extend(value.map(|n| (format!("{place} {} {:?} {}", section.0, row.key, name.as_str()), n)));
                }
            }
        }
        for place in 0..d.shape(&at).unwrap().children.len() {
            let mut path = at.path.clone();
            path.push(u32::try_from(place).unwrap());
            pending.push(diacraft_doc::ShapeRef { owner: at.owner, path });
        }
    }
    out
}

/// The fixed lengths of a figure (the corner of a note, the tab of a package, the icon of a task, the margin of a container) follow `DropOnPageScale`, so the cell goes on
/// saying how many times the master's size the shape is: a copy looks on each page as a drop there does, the way there and the way back. Each paste is on a page of its own, for a package and a
/// boundary are containers, which take in what is put on them and grow for it.
#[test]
fn an_instance_of_a_master_looks_on_each_page_as_a_drop_there_does() {
    for master in ["uml-class.note", "uml-class.package", "bpmn.task", "c4.boundary"] {
        let mut s = blank_session();
        let page = architectural(&mut s);
        let dropped =
            |s: &mut Session, page: u32| id_of(&run(s, "shape.drop", json!({"master": master, "page": page, "x": 4.0, "y": 4.0, "snap": false})));
        let (plain, scaled) = (dropped(&mut s, 1), dropped(&mut s, page));
        let (empty_scaled, empty_plain) = (architectural(&mut s), id_of(&run(&mut s, "page.add", json!({}))));
        copy(&mut s, &[plain]);
        let there = paste(&mut s, empty_scaled)[0];
        run(&mut s, "edit.copy", json!({"ids": [scaled], "page": page}));
        let back = paste(&mut s, empty_plain)[0];
        let d = doc(&s);
        assert_ne!(figure(d, 1, plain), figure(d, page, scaled), "{master}: the figure is larger on the scaled page");
        for (what, got, want) in [
            ("on the scaled page", figure(d, empty_scaled, there), figure(d, page, scaled)),
            ("back on the plain page", figure(d, empty_plain, back), figure(d, 1, plain)),
        ] {
            assert_eq!(got.len(), want.len(), "{master} {what}");
            for ((cell, g), (named, w)) in got.iter().zip(&want) {
                assert_eq!(cell, named, "{master} {what}");
                near(&format!("{master} {what}: {cell}"), *g, *w);
            }
        }
    }
}

/// A note dropped at 1:48, pasted at 1:1 and pasted from there at 1:48 again: its size, its factor and its dog-ear are the master's on each page.
#[test]
fn a_note_is_the_masters_there_and_back_again() {
    let mut s = blank_session();
    let page = architectural(&mut s);
    let dropped = |s: &mut Session, page: u32| {
        id_of(&run(s, "shape.drop", json!({"master": "uml-class.note", "page": page, "x": 4.0, "y": 4.0, "snap": false})))
    };
    let (plain, scaled) = (dropped(&mut s, 1), dropped(&mut s, page));
    run(&mut s, "edit.copy", json!({"ids": [scaled], "page": page}));
    let there = paste(&mut s, 1)[0];
    near("the factor at 1:1", number(doc(&s), 1, there, "DropOnPageScale"), 1.0);
    copy(&mut s, &[there]);
    let back = paste(&mut s, page)[0];
    near("the factor at 1:48", number(doc(&s), page, back, "DropOnPageScale"), 48.0);
    let d = doc(&s);
    for (what, got, want) in [("at 1:1", figure(d, 1, there), figure(d, 1, plain)), ("at 1:48 again", figure(d, page, back), figure(d, page, scaled))]
    {
        assert_eq!(got.len(), want.len(), "{what}");
        for ((cell, g), (_, w)) in got.iter().zip(&want) {
            near(&format!("{what}: {cell}"), *g, *w);
        }
    }
}

// ---- what a paste leaves alone ---------------------------------------------------------------------------------------------------------------

#[test]
fn a_guarded_size_stays_and_the_shape_keeps_its_place() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
    run(&mut s, "sheet.set_cell", json!({"id": id, "cell": "Width", "formula": "GUARD(2 in)", "force": true}));
    let was = frame(doc(&s), 1, id);
    let page = architectural(&mut s);
    copy(&mut s, &[id]);
    let new = paste(&mut s, page)[0];
    let d = doc(&s);
    assert_eq!(formula(d, page, new, "Width").as_deref(), Some("GUARD(2 in)"));
    let now = frame(d, page, new);
    near("the guarded width", now.0.0, 2.0);
    near("the height", now.0.1, 48.0);
    near("the middle, x", now.1.0, was.1.0 * 48.0);
    near("the middle, y", now.1.1, was.1.1 * 48.0);
}

#[test]
fn a_locked_size_that_is_a_number_is_scaled_and_one_that_is_a_formula_stays() {
    let mut s = blank_session();
    let (plain, tied) = (rectangle(&mut s, (1.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
    for id in [plain, tied] {
        for cell in ["LockWidth", "LockHeight", "LockAspect"] {
            run(&mut s, "sheet.set_cell", json!({"id": id, "cell": cell, "formula": "1"}));
        }
    }
    run(&mut s, "sheet.set_cell", json!({"id": tied, "cell": "Height", "formula": "Width*0.5"}));
    run(&mut s, "sheet.set_cell", json!({"id": tied, "cell": "Width", "formula": "1 in+1 in"}));
    let page = architectural(&mut s);
    copy(&mut s, &[plain, tied]);
    let made = paste(&mut s, page);
    let d = doc(&s);
    assert_eq!(frame(d, page, made[0]).0, (96.0, 48.0), "a drop scales a locked number");
    assert_eq!(frame(d, page, made[1]).0, (2.0, 1.0), "and keeps a locked formula");
    near("DropOnPageScale", number(d, page, made[1], "DropOnPageScale"), 48.0);
}

#[test]
fn a_duplicate_on_a_scaled_page_changes_no_size() {
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({ "preset": ARCHITECTURAL }));
    let id = drop_shape(&mut s, "rectangle", 5.0, 4.0);
    let was = frame(doc(&s), 1, id);
    let new = ids_of(&run(&mut s, "shape.duplicate", json!({"ids": [id], "page": 1})))[0];
    assert_eq!(frame(doc(&s), 1, new).0, was.0);
    near("DropOnPageScale", number(doc(&s), 1, new, "DropOnPageScale"), 48.0);
}

// ---- hostile and unusable scales ------------------------------------------------------------------------------------------------------------------

#[test]
fn a_scale_cell_of_zero_reads_as_one_inch() {
    let mut s = blank_session();
    let id = rectangle(&mut s, (3.0, 4.0), (2.0, 1.0));
    // PageScale 0 and DrawingScale 12 inches with a type: a twelfth, since the 0 counts as an inch.
    let page = page_at(&mut s, &json!({"paper": 1.0, "drawing": 10.0}));
    set_page_cell(&mut s, page, "PageScale", "0 in");
    set_page_cell(&mut s, page, "DrawingScale", "12 in");
    copy(&mut s, &[id]);
    let new = paste(&mut s, page)[0];
    near("on a page with a scale of 0", number(doc(&s), page, new, "Width"), 24.0);
    // Both 0: the page is at 1 to 1.
    set_page_cell(&mut s, page, "DrawingScale", "0 in");
    let new = paste(&mut s, page)[0];
    near("on a page of two scales of 0", number(doc(&s), page, new, "Width"), 2.0);
    // The page copied from: both cells 0 is 1 to 1 as well.
    set_page_cell(&mut s, 1, "PageScale", "0 in");
    set_page_cell(&mut s, 1, "DrawingScale", "0 in");
    copy(&mut s, &[id]);
    let scaled = architectural(&mut s);
    let new = paste(&mut s, scaled)[0];
    near("from a page of two scales of 0", number(doc(&s), scaled, new, "Width"), 96.0);
}

#[test]
fn a_size_past_the_limit_is_pasted_unscaled_and_said() {
    let mut s = blank_session();
    let id = drop_shape(&mut s, "rectangle", 80.0, 2.0);
    let was = frame(doc(&s), 1, id);
    // An inch of paper is half a mile: 80 inches of paper would be 2.5 million drawing inches.
    let page = page_at(&mut s, &json!({"paper": 1, "paper_unit": "in", "drawing": 0.5, "drawing_unit": "mi"}));
    copy(&mut s, &[id]);
    let answer = run(&mut s, "edit.paste", json!({ "page": page }));
    let new = ids_of(&answer)[0];
    assert_eq!(frame(doc(&s), page, new), was, "nothing is scaled and nothing is refused");
    let notes = answer["notes"].to_string();
    assert!(notes.contains("pasted at their own size") && notes.contains("not scaled"), "{answer}");
    assert!(!notes.contains("master"), "the words are a paste's: {notes}");
}

// ---- the ways a paste comes ------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_paste_at_a_place_puts_the_middle_of_the_whole_there_and_the_next_steps_on_from_it() {
    let mut s = blank_session();
    let (a, b) = (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
    let page = architectural(&mut s);
    copy(&mut s, &[a, b]);
    let made = ids_of(&run(&mut s, "edit.paste", json!({"page": page, "x": 6.0, "y": 3.0})));
    let middles = |s: &Session, made: &[u32]| [frame(doc(s), page, made[0]).1, frame(doc(s), page, made[1]).1];
    let first = middles(&s, &made);
    near("the middle of the whole, x", (first[0].0 + first[1].0) / 2.0, 6.0 * 48.0);
    near("the middle of the whole, y", (first[0].1 + first[1].1) / 2.0, 3.0 * 48.0);
    near("the distance", first[1].0 - first[0].0, 144.0);
    let step = 0.03 * number_of_page(&s, page, "PageWidth");
    let again = paste(&mut s, page);
    let next = middles(&s, &again);
    for (now, before) in next.iter().zip(first) {
        near("a step right", now.0, before.0 + step);
        near("a step down", now.1, before.1 - step);
    }
}

pub(crate) fn number_of_page(s: &Session, page: u32, cell: &str) -> f64 {
    doc(s).page(page).unwrap().sheet.cell(cell).unwrap().value.as_ref().unwrap().number().unwrap()
}

#[test]
fn shapes_of_another_window_follow_the_scale_of_the_page_they_were_copied_from() {
    let mut source = blank_session();
    run(&mut source, "page.scale", json!({ "preset": ARCHITECTURAL }));
    // A wall of 8 by 4 ft, 2 by 1 in on the paper.
    let wall = id_of(&run(&mut source, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[3.0, 4.0], [5.0, 5.0]]})));
    let was = frame(doc(&source), 1, wall);
    near("the wall", was.0.0, 96.0);
    copy(&mut source, &[wall]);
    let bytes = fragment_of(&source);
    let mut s = blank_session();
    let new = ids_of(&paste_from(&mut s, &bytes))[0];
    assert_frame("on a page with no scale", doc(&s), 1, new, was, 1.0 / 48.0);
    near("DropOnPageScale", number(doc(&s), 1, new, "DropOnPageScale"), 1.0 / 48.0);
    // On a page of its own scale it is as it was, and so it is within the range of eight.
    let mut same = blank_session();
    run(&mut same, "page.scale", json!({ "preset": ARCHITECTURAL }));
    let new = ids_of(&paste_from(&mut same, &bytes))[0];
    assert_frame("on a page of the same scale", doc(&same), 1, new, was, 1.0);
    let mut within = blank_session();
    run(&mut within, "page.scale", json!({"preset": "arch_1_8"}));
    let new = ids_of(&paste_from(&mut within, &bytes))[0];
    assert_frame("on a page of half the scale", doc(&within), 1, new, was, 1.0);
}

/// What 0.3.0 put on the clipboard for a page of an `.odg` or a `.drawio` file: the two scale cells and no type.
#[test]
fn a_clipboard_that_names_the_scale_and_no_type_goes_by_its_scale_cells() {
    let mut source = blank_session();
    let id = rectangle(&mut source, (3.0, 4.0), (2.0, 1.0));
    copy(&mut source, &[id]);
    let mut held = fragment::decode(&fragment_of(&source), &fragment::limits()).unwrap();
    let mut page = (**held.document.pages.get(0).unwrap()).clone();
    let mut sheet = (*page.sheet).clone();
    for (name, value) in [("PageScale", "1"), ("DrawingScale", "0.05")] {
        sheet.set_cell(&CellAddr::direct(name), Cell::constant(diacraft_doc::Value::from_text(value)).with_unit("IN")).unwrap();
    }
    assert!(sheet.cell("DrawingScaleType").is_none());
    page.sheet = Arc::new(sheet);
    held.document.pages.set(0, Arc::new(page)).unwrap();
    let bytes = fragment::encode(&held).unwrap();
    // 20:1 on a page at 1:1: twenty times as big.
    let mut s = blank_session();
    let new = ids_of(&paste_from(&mut s, &bytes))[0];
    near("Width", number(doc(&s), 1, new, "Width"), 40.0);
    near("DropOnPageScale", number(doc(&s), 1, new, "DropOnPageScale"), 20.0);
}

/// A clipboard of an earlier DiaCraft or of another program that names no scale: its shapes keep their drawing units on a page of any scale.
#[test]
fn a_clipboard_that_names_no_scale_is_pasted_in_drawing_units() {
    let mut source = blank_session();
    let id = rectangle(&mut source, (3.0, 4.0), (2.0, 1.0));
    let was = frame(doc(&source), 1, id);
    copy(&mut source, &[id]);
    let mut held = fragment::decode(&fragment_of(&source), &fragment::limits()).unwrap();
    let mut page = (**held.document.pages.get(0).unwrap()).clone();
    page.sheet = Arc::default();
    held.document.pages.set(0, Arc::new(page)).unwrap();
    let mut s = blank_session();
    run(&mut s, "page.scale", json!({ "preset": ARCHITECTURAL }));
    let new = ids_of(&paste_from(&mut s, &fragment::encode(&held).unwrap()))[0];
    assert_frame("as it was", doc(&s), 1, new, was, 1.0);
    assert!(own(doc(&s), 1, new, "DropOnPageScale").is_none(), "nothing is written");
}

/// The model of a page of DiaCraft's at 1 to 48 that is on the clipboard: a box of 96 by 48 in of the drawing. It follows the range of eight as a copy of such a page does.
#[test]
fn a_diagram_that_says_its_page_scale_follows_it() {
    let model = r#"<mxGraphModel pageWidth="850" pageHeight="1100" pageScale="48" diacraftScaled="1"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="a" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="9600" y="4800" width="9600" height="4800" as="geometry"/></mxCell></root></mxGraphModel>"#;
    for (scale, by) in [(json!({"preset": "none"}), 1.0 / 48.0), (json!({ "preset": ARCHITECTURAL }), 1.0), (json!({"preset": "arch_1_8"}), 1.0)] {
        let mut s = blank_session();
        run(&mut s, "page.scale", scale.clone());
        s.receive_clipboard(ClipboardOffer::External(&read_of(Kind::Text, model.as_bytes()))).unwrap();
        let new = ids_of(&run(&mut s, "edit.paste_external", json!({"page": 1, "x": 4.0, "y": 3.0})))[0];
        check_session(&s).unwrap();
        let (d, k) = (doc(&s), units_per_inch(doc(&s), 1));
        assert_frame(&scale.to_string(), d, 1, new, ((96.0 * by, 48.0 * by), (4.0 * k, 3.0 * k)), 1.0);
        near(&format!("{scale}: DropOnPageScale"), number(d, 1, new, "DropOnPageScale"), by);
    }
}

/// A diagram of draw.io's own: its page scale is how it prints, so its shapes come as those of a page with none do.
#[test]
fn a_diagram_with_a_print_scale_comes_as_one_with_none() {
    let pasted = |page_scale: &str, scale: &Json| {
        let model = format!(
            r#"<mxGraphModel pageWidth="850" pageHeight="1100" pageScale="{page_scale}"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="2" value="a" style="rounded=0;fontSize=18;" vertex="1" parent="1"><mxGeometry x="100" y="50" width="200" height="100" as="geometry"/></mxCell></root></mxGraphModel>"#
        );
        let mut s = blank_session();
        run(&mut s, "page.scale", scale.clone());
        s.receive_clipboard(ClipboardOffer::External(&read_of(Kind::Text, model.as_bytes()))).unwrap();
        let new = ids_of(&run(&mut s, "edit.paste_external", json!({"page": 1, "x": 4.0, "y": 3.0})))[0];
        (frame(doc(&s), 1, new), own(doc(&s), 1, new, "DropOnPageScale"))
    };
    for scale in [json!({"preset": "none"}), json!({ "preset": ARCHITECTURAL })] {
        let plain = pasted("1", &scale);
        for page_scale in ["48", "0.1"] {
            assert_eq!(pasted(page_scale, &scale), plain, "{page_scale} on {scale}");
        }
    }
}

/// The shapes of an SVG keep the size on paper they have there, on a page of any scale: their paste makes them that size itself.
#[test]
fn the_shapes_of_another_programs_clipboard_are_sized_once() {
    let svg = r#"<svg xmlns="http://www.w3.org/2000/svg" width="192" height="96"><rect x="0" y="0" width="192" height="96" fill="red"/></svg>"#;
    let mut sizes = Vec::new();
    for scale in [json!({"preset": "none"}), json!({"paper": 1.0, "drawing": 2.0}), json!({ "preset": ARCHITECTURAL })] {
        let mut s = blank_session();
        run(&mut s, "page.scale", scale);
        s.receive_clipboard(ClipboardOffer::External(&read_of(Kind::Svg, svg.as_bytes()))).unwrap();
        let new = ids_of(&run(&mut s, "edit.paste_external", json!({"page": 1, "x": 4.0, "y": 4.0})))[0];
        let k = units_per_inch(doc(&s), 1);
        let ((width, height), _) = frame(doc(&s), 1, new);
        sizes.push((width / k, height / k));
    }
    for size in &sizes {
        near("the width on paper", size.0, sizes[0].0);
        near("the height on paper", size.1, sizes[0].1);
    }
}

// ---- the edit and the files ---------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_scaled_paste_is_one_step_that_undo_takes_back_and_redo_makes_again() {
    let mut s = blank_session();
    let (a, b) = (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
    let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let page = architectural(&mut s);
    copy(&mut s, &[a, b, link]);
    let before = snapshot(&s);
    let made = paste(&mut s, page);
    let after = snapshot(&s);
    assert_eq!(after.undo_steps, before.undo_steps + 1);
    near("scaled", number(doc(&s), page, made[0], "Width"), 96.0);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(snapshot(&s).document, after.document);
}

#[test]
fn the_scaled_shapes_and_the_type_of_the_page_come_back_from_each_file() {
    for file in ["a.vsdx", "a.odg", "a.diacraft"] {
        let mut s = blank_session();
        let (a, b) = (rectangle(&mut s, (2.0, 4.0), (2.0, 1.0)), rectangle(&mut s, (5.0, 4.0), (2.0, 1.0)));
        let link = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
        copy(&mut s, &[a, b, link]);
        // An .odg holds one scale for the drawing, so the page is the drawing's one page.
        run(&mut s, "shape.delete", json!({"ids": [a, b, link], "page": 1}));
        run(&mut s, "page.scale", json!({"page": 1, "preset": ARCHITECTURAL}));
        let made = paste(&mut s, 1);
        near("scaled", number(doc(&s), 1, made[0], "Width"), 96.0);
        let dir = Dir::new();
        let path = dir.path(file);
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut back = Session::isolated();
        run(&mut back, "file.open", json!({ "path": path }));
        let (was, now) = (doc(&s), doc(&back));
        near(&format!("{file}: DrawingScaleType"), number_of_page(&back, 1, "DrawingScaleType"), 1.0);
        let boxes: Vec<u32> = now.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        assert_eq!(boxes.len(), made.len(), "{file}");
        for (new, old) in boxes.iter().zip(&made).take(2) {
            assert_frame(file, now, 1, *new, frame(was, 1, *old), 1.0);
            near(&format!("{file}: DropOnPageScale"), number(now, 1, *new, "DropOnPageScale"), 48.0);
        }
        // What is copied out of the file follows the page's scale again.
        run(&mut back, "edit.copy", json!({"ids": [boxes[0]], "page": 1}));
        let plain = page_at(&mut back, &json!({"preset": "none"}));
        let new = paste(&mut back, plain)[0];
        near(&format!("{file}: pasted on a page with no scale"), number(doc(&back), plain, new, "Width"), 2.0);
        near(&format!("{file}: its factor"), number(doc(&back), plain, new, "DropOnPageScale"), 1.0);
    }
}
