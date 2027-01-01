//! A group holds `ObjType` 8 when a member of it is one that routes go round, so that grouping keeps the lines round it (item 1). The cell is written in the undo step of the
//! command that makes the group, adds to it or glues to a member.

use diacraft_doc::{Document, Owner};
use diacraft_engine::Session;
use diacraft_testkit::package::{PageSpec, VsdxBuilder};
use diacraft_testkit::scenejson::{encoded, rect};
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::support::odg_build::{Dir, Drawing, glued, id_of, open_bytes_in};
use crate::{blank_session, run, snapshot};

const PAGE: &str = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/>"#;

/// Three boxes with a line from T and one from U, and a line from A to B that goes round T.
const LINE_ROUND_T: &str = r#"<mxfile><diagram id="a" name="P"><mxGraphModel page="1" pageWidth="1100" pageHeight="1000"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="A" value="A" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="100" y="470" width="100" height="60" as="geometry"/></mxCell><mxCell id="B" value="B" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="900" y="470" width="100" height="60" as="geometry"/></mxCell><mxCell id="T" value="T" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="500" y="470" width="100" height="60" as="geometry"/></mxCell><mxCell id="U" value="U" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="500" y="170" width="100" height="60" as="geometry"/></mxCell><mxCell id="V" value="V" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="900" y="70" width="100" height="60" as="geometry"/></mxCell><mxCell id="W" value="W" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="900" y="820" width="100" height="60" as="geometry"/></mxCell><mxCell id="TW" style="edgeStyle=orthogonalEdgeStyle;endArrow=none;" edge="1" parent="1" source="T" target="W"><mxGeometry relative="1" as="geometry"/></mxCell><mxCell id="UV" style="edgeStyle=orthogonalEdgeStyle;endArrow=none;" edge="1" parent="1" source="U" target="V"><mxGeometry relative="1" as="geometry"/></mxCell><mxCell id="AB" style="edgeStyle=orthogonalEdgeStyle;endArrow=none;" edge="1" parent="1" source="A" target="B"><mxGeometry relative="1" as="geometry"/></mxCell></root></mxGraphModel></diagram></mxfile>"#;

/// A box of 1 by 0.5 inches with its pin at (`x`, 5), with `ObjType` `flags` of its own when given.
fn boxed(id: u32, x: f64, flags: Option<u8>) -> String {
    let flags = flags.map_or_else(String::new, |f| format!(r#"<Cell N="ObjType" V="{f}"/>"#));
    format!(
        r#"<Shape ID="{id}" Type="Shape"><Cell N="PinX" V="{x}"/><Cell N="PinY" V="5"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.25" F="Height*0.5"/>{flags}</Shape>"#
    )
}

/// A level line two inches long at the height 3, with `ObjType` `flags` of its own when given.
fn line(id: u32, flags: Option<u8>) -> String {
    let flags = flags.map_or_else(String::new, |f| format!(r#"<Cell N="ObjType" V="{f}"/>"#));
    format!(
        r#"<Shape ID="{id}" Type="Shape"><Cell N="BeginX" V="1"/><Cell N="BeginY" V="3"/><Cell N="EndX" V="3"/><Cell N="EndY" V="3"/><Cell N="PinX" V="2"/><Cell N="PinY" V="3"/><Cell N="Width" V="2"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0"/>{flags}</Shape>"#
    )
}

/// A group `id` at (6, 5) of one box, with `ObjType` as `cell` writes it.
fn grouped_box(id: u32, cell: &str) -> String {
    format!(
        r#"<Shape ID="{id}" Type="Group"><Cell N="PinX" V="6"/><Cell N="PinY" V="5"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.25" F="Height*0.5"/>{cell}<Shapes><Shape ID="{}" Type="Shape"><Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.25"/><Cell N="Width" V="1"/><Cell N="Height" V="0.5"/><Cell N="LocPinX" V="0.5"/><Cell N="LocPinY" V="0.25"/></Shape></Shapes></Shape>"#,
        id + 1
    )
}

fn obj_type_cell(flags: u8) -> String {
    format!(r#"<Cell N="ObjType" V="{flags}"/>"#)
}

fn opened(shapes: &[String]) -> Session {
    let dir = Dir::new();
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(PAGE).shapes(&shapes.concat())).build();
    open_bytes_in(&dir, "a.vsdx", &bytes)
}

/// A box of 2 by 1 cm named and identified `name`, at (`x`, 5) cm, of a flat drawing.
fn flat_box(name: &str, x: f64) -> String {
    format!(
        r#"<draw:rect draw:style-name="gr1" draw:id="{name}" xml:id="{name}" draw:name="{name}" draw:layer="layout" svg:x="{x}cm" svg:y="5cm" svg:width="2cm" svg:height="1cm"/>"#
    )
}

/// The `ObjType` of the one group on the first page of the drawing that `s` holds.
fn only_group_flags(s: &Session) -> Option<f64> {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let made = page.shapes.iter().find(|shape| !shape.children.is_empty()).unwrap().id;
    flags(doc(s), page.id, made)
}

/// The `ObjType` of the one group of the drawing at `path`, opened again.
fn reopened_group_flags(path: &str) -> Option<f64> {
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    only_group_flags(&again)
}

/// The `ObjType` of the group of a draw.io drawing that holds two boxes, one of which the cell `edge` may join to a third box outside it.
fn drawio_group_flags(edge: &str) -> Option<f64> {
    let dir = Dir::new();
    let file = format!(
        r#"<mxfile><diagram id="a" name="P"><mxGraphModel page="1" pageWidth="850" pageHeight="1100"><root><mxCell id="0"/><mxCell id="1" parent="0"/><mxCell id="G" style="group" vertex="1" connectable="0" parent="1"><mxGeometry x="100" y="100" width="300" height="60" as="geometry"/></mxCell><mxCell id="A" style="rounded=0;" vertex="1" parent="G"><mxGeometry width="100" height="60" as="geometry"/></mxCell><mxCell id="B" style="rounded=0;" vertex="1" parent="G"><mxGeometry x="200" width="100" height="60" as="geometry"/></mxCell><mxCell id="C" style="rounded=0;" vertex="1" parent="1"><mxGeometry x="600" y="100" width="100" height="60" as="geometry"/></mxCell>{edge}</root></mxGraphModel></diagram></mxfile>"#
    );
    only_group_flags(&open_bytes_in(&dir, "a.drawio", file.as_bytes()))
}

/// The `ObjType` the shape `id` holds as a cell of its own; `None` where it holds none.
fn flags(d: &Document, page: u32, id: u32) -> Option<f64> {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id}"));
    d.shape(&at).unwrap().sheet.cell("ObjType").and_then(|c| c.value.as_ref()?.number())
}

fn group(s: &mut Session, ids: &[u32]) -> u32 {
    u32::try_from(run(s, "shape.group", json!({"ids": ids}))["id"].as_u64().unwrap()).unwrap()
}

fn glue(s: &mut Session, from: u32, to: u32) {
    run(s, "connector.add", json!({"page": 1, "from": {"id": from}, "to": {"id": to}}));
}

/// The id of a group of the two boxes dropped, and of a third box outside it.
fn group_and_third(s: &mut Session) -> [u32; 4] {
    let [a, b, c] = [drop_shape(s, "Rectangle", 2.0, 5.0), drop_shape(s, "Rectangle", 4.0, 5.0), drop_shape(s, "Rectangle", 6.0, 2.0)];
    [group(s, &[a, b]), a, b, c]
}

#[test]
fn a_line_that_goes_round_a_box_keeps_its_way_when_the_box_is_grouped() {
    let dir = Dir::new();
    let mut s = open_bytes_in(&dir, "m.drawio", LINE_ROUND_T.as_bytes());
    // Away and back: a file that is just opened holds the straight line of the file.
    run(&mut s, "shape.move", json!({"ids": [2], "dx": 0.05, "dy": 0.0}));
    run(&mut s, "shape.move", json!({"ids": [2], "dx": -0.05, "dy": 0.0}));
    let was = run(&mut s, "connector.path", json!({"id": 9}))["points"].clone();
    assert_eq!(was.as_array().unwrap().len(), 4, "the line goes round T: {was}");
    let made = group(&mut s, &[3, 4]);
    let now = run(&mut s, "connector.path", json!({"id": 9}))["points"].clone();
    assert_eq!(now, was);
    assert_eq!(flags(doc(&s), 1, made), Some(8.0));
}

#[test]
fn a_new_group_holds_8_when_a_member_is_placeable_or_a_group_of_such_and_else_no_cell() {
    let cases: [(&str, Vec<String>, Option<f64>); 11] = [
        ("0 and 0", vec![boxed(1, 2.0, None), boxed(2, 4.0, None)], None),
        ("4 and 0", vec![boxed(1, 2.0, Some(4)), boxed(2, 4.0, None)], None),
        ("4 and 4", vec![boxed(1, 2.0, Some(4)), boxed(2, 4.0, Some(4))], None),
        ("a box and a drawn line", vec![boxed(1, 2.0, None), line(2, None)], None),
        ("1 and 0", vec![boxed(1, 2.0, Some(1)), boxed(2, 4.0, None)], Some(8.0)),
        ("1 and 4", vec![boxed(1, 2.0, Some(1)), boxed(2, 4.0, Some(4))], Some(8.0)),
        ("two placeable boxes and their line", vec![boxed(1, 2.0, Some(1)), boxed(2, 4.0, Some(1)), line(3, Some(2))], Some(8.0)),
        ("a group with 8 and 0", vec![grouped_box(1, &obj_type_cell(8)), boxed(3, 4.0, None)], Some(8.0)),
        ("a group with 9 and 0", vec![grouped_box(1, &obj_type_cell(9)), boxed(3, 4.0, None)], Some(8.0)),
        ("a group with none and 0", vec![grouped_box(1, ""), boxed(3, 4.0, None)], None),
        ("2 only and 0", vec![line(1, Some(2)), boxed(2, 4.0, None)], None),
    ];
    for (what, shapes, want) in cases {
        let mut s = opened(&shapes);
        let ids: Vec<u32> = s.document().unwrap().page(1).unwrap().shapes.iter().map(|shape| shape.id).collect();
        let made = group(&mut s, &ids);
        assert_eq!(flags(doc(&s), 1, made), want, "{what}");
    }
}

#[test]
fn a_glue_to_a_member_gives_the_group_8_and_the_groups_above_it() {
    let mut s = blank_session();
    let [inner, a, _, third] = group_and_third(&mut s);
    let fourth = drop_shape(&mut s, "Rectangle", 8.0, 5.0);
    let outer = group(&mut s, &[inner, fourth]);
    assert_eq!((flags(doc(&s), 1, inner), flags(doc(&s), 1, outer)), (None, None));
    glue(&mut s, a, third);
    assert_eq!((flags(doc(&s), 1, a), flags(doc(&s), 1, inner), flags(doc(&s), 1, outer)), (Some(1.0), Some(8.0), Some(8.0)));
}

#[test]
fn a_glue_to_a_member_of_a_group_with_8_leaves_it_at_8_and_deleting_the_line_takes_nothing_back() {
    let mut s = blank_session();
    let [made, a, b, third] = group_and_third(&mut s);
    glue(&mut s, a, third);
    glue(&mut s, b, third);
    assert_eq!(flags(doc(&s), 1, made), Some(8.0));
    let lines: Vec<u32> = s.document().unwrap().page(1).unwrap().connects.iter().map(|c| c.from_sheet).collect();
    run(&mut s, "shape.delete", json!({"ids": lines}));
    assert_eq!((flags(doc(&s), 1, made), flags(doc(&s), 1, a), flags(doc(&s), 1, b)), (Some(8.0), Some(1.0), Some(1.0)));
}

#[test]
fn a_glue_to_the_group_itself_makes_it_1_and_9_when_it_held_8() {
    let mut s = blank_session();
    let [made, a, b, third] = group_and_third(&mut s);
    glue(&mut s, made, third);
    assert_eq!((flags(doc(&s), 1, made), flags(doc(&s), 1, a), flags(doc(&s), 1, b)), (Some(1.0), None, None));

    let mut s = blank_session();
    let [made, a, _, third] = group_and_third(&mut s);
    glue(&mut s, a, third);
    glue(&mut s, made, third);
    assert_eq!(flags(doc(&s), 1, made), Some(9.0));
}

#[test]
fn a_placeable_shape_added_to_a_group_gives_it_8() {
    let mut s = blank_session();
    let [made, _, _, third] = group_and_third(&mut s);
    let fourth = drop_shape(&mut s, "Rectangle", 8.0, 2.0);
    glue(&mut s, third, fourth);
    assert_eq!(flags(doc(&s), 1, made), None);
    run(&mut s, "shape.add_to_group", json!({"group": made, "ids": [third]}));
    assert_eq!(flags(doc(&s), 1, made), Some(8.0));
}

/// A connector of a drawing of another program is glued to a group that holds no `ObjType`: the group is one obstacle, and stays one when its members take the 8.
#[test]
fn a_glued_group_that_holds_no_obj_type_takes_9_and_stays_one_obstacle() {
    let dir = Dir::new();
    // The line is a connector, and formulas hold its end: else its row would glue nothing.
    let ends = r#"<Cell N="EndX" V="3" F="Sheet.1!PinX-3"/><Cell N="EndY" V="3" F="Sheet.1!PinY-2"/>"#;
    let connector = line(5, Some(2)).replace(r#"<Cell N="EndX" V="3"/><Cell N="EndY" V="3"/>"#, ends);
    let shapes = [grouped_box(1, ""), boxed(3, 4.0, Some(1)), connector].concat();
    let joins = r#"<Connect FromSheet="5" FromCell="EndX" FromPart="12" ToSheet="1" ToCell="PinX" ToPart="3"/>"#;
    let bytes = VsdxBuilder::new().page(PageSpec::new(1, "P").sheet(PAGE).shapes(&shapes).connects(joins)).build();
    let mut s = open_bytes_in(&dir, "a.vsdx", &bytes);
    run(&mut s, "shape.add_to_group", json!({"group": 1, "ids": [3]}));
    assert_eq!(flags(doc(&s), 1, 1), Some(9.0));
}

#[test]
fn a_guard_on_the_cell_of_a_group_is_kept() {
    let mut s = opened(&[grouped_box(1, r#"<Cell N="ObjType" V="0" F="GUARD(0)"/>"#), boxed(3, 4.0, Some(1))]);
    run(&mut s, "shape.add_to_group", json!({"group": 1, "ids": [3]}));
    assert_eq!(flags(doc(&s), 1, 1), Some(0.0));
}

#[test]
fn undo_takes_the_cell_back_with_the_group() {
    let mut s = blank_session();
    let [a, b, c] = [drop_shape(&mut s, "Rectangle", 2.0, 5.0), drop_shape(&mut s, "Rectangle", 4.0, 5.0), drop_shape(&mut s, "Rectangle", 6.0, 2.0)];
    glue(&mut s, a, c);
    let before = snapshot(&s);
    let made = group(&mut s, &[a, b]);
    assert_eq!(flags(doc(&s), 1, made), Some(8.0));
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(snapshot(&s).document, before.document);
}

#[test]
fn an_odg_package_keeps_the_8_of_a_group_and_says_nothing_is_lost() {
    let dir = Dir::new();
    let mut s = blank_session();
    let [a, b, c] = [drop_shape(&mut s, "Rectangle", 2.0, 5.0), drop_shape(&mut s, "Rectangle", 4.0, 5.0), drop_shape(&mut s, "Rectangle", 6.0, 2.0)];
    glue(&mut s, a, c);
    let made = group(&mut s, &[a, b]);
    let saved = run(&mut s, "file.save_as", json!({"path": dir.path("a.odg")}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("a.odg")}));
    assert_eq!(flags(doc(&again), 1, made), Some(8.0));
}

#[test]
fn a_flat_odg_drawing_saves_a_group_with_8_and_reads_it_back_from_the_glue() {
    let dir = Dir::new();
    let drawing = Drawing::new().page(&format!("{}{}{}", flat_box("A", 2.0), flat_box("B", 8.0), flat_box("C", 14.0)));
    let mut s = open_bytes_in(&dir, "a.fodg", &drawing.flat_bytes());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let [a, b, c] = ["A", "B", "C"].map(|name| id_of(doc(&s), 0, name));
    run(&mut s, "connector.add", json!({"page": page, "from": {"id": a}, "to": {"id": c}}));
    let made = group(&mut s, &[a, b]);
    assert_eq!(flags(doc(&s), page, made), Some(8.0));
    let saved: Json = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    assert_eq!(reopened_group_flags(&dir.path("a.fodg")), Some(8.0));
}

/// A drawing of another program: the glued box holds no `ObjType`, and a route goes round it all the same.
#[test]
fn a_glued_box_that_holds_no_obj_type_gives_its_group_8_which_a_flat_drawing_keeps() {
    let dir = Dir::new();
    let shapes = format!("{}{}{}{}", flat_box("A", 2.0), flat_box("B", 8.0), flat_box("C", 14.0), glued("K", "A", "C", (4.0, 5.5, 14.0, 5.5)));
    let mut s = open_bytes_in(&dir, "a.fodg", &Drawing::new().page(&shapes).flat_bytes());
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    let [a, b] = ["A", "B"].map(|name| id_of(doc(&s), 0, name));
    assert_eq!(flags(doc(&s), page, a), None);
    let made = group(&mut s, &[a, b]);
    assert_eq!((flags(doc(&s), page, made), flags(doc(&s), page, a)), (Some(8.0), None));
    let saved: Json = run(&mut s, "file.save", json!({}));
    assert_eq!(saved["checked"]["classes"], json!([]), "{saved}");
    assert_eq!(reopened_group_flags(&dir.path("a.fodg")), Some(8.0));
}

/// A group that a reader makes takes the mark that grouping would give it, once, when the drawing is built.
#[test]
fn a_group_of_a_drawio_file_with_a_glued_box_holds_8() {
    let edge = r#"<mxCell id="AC" style="edgeStyle=orthogonalEdgeStyle;" edge="1" parent="1" source="A" target="C"><mxGeometry relative="1" as="geometry"/></mxCell>"#;
    assert_eq!((drawio_group_flags(edge), drawio_group_flags("")), (Some(8.0), None));
}

#[test]
fn a_group_of_an_odg_package_of_another_program_with_a_glued_box_holds_8() {
    let dir = Dir::new();
    let group = format!(r#"<draw:g draw:name="G">{}{}</draw:g>"#, flat_box("A", 2.0), flat_box("B", 8.0));
    let shapes = format!("{group}{}{}", flat_box("C", 14.0), glued("K", "A", "C", (4.0, 5.5, 14.0, 5.5)));
    let s = open_bytes_in(&dir, "a.odg", &Drawing::new().page(&shapes).bytes());
    assert_eq!(only_group_flags(&s), Some(8.0));
}

#[test]
fn a_group_of_an_excalidraw_scene_with_a_bound_box_holds_8() {
    let dir = Dir::new();
    let [mut a, mut b, c] = [rect("a", 0., 0., 96., 48.), rect("b", 192., 0., 96., 48.), rect("c", 480., 0., 96., 48.)];
    (a["groupIds"], b["groupIds"]) = (json!(["g"]), json!(["g"]));
    let mut arrow = rect("r", 96., 24., 384., 0.);
    arrow["type"] = json!("arrow");
    arrow["points"] = json!([[0, 0], [384, 0]]);
    arrow["startBinding"] = json!({"elementId": "a"});
    arrow["endBinding"] = json!({"elementId": "c"});
    let s = open_bytes_in(&dir, "a.excalidraw", &encoded(&[a, b, c, arrow]));
    assert_eq!(only_group_flags(&s), Some(8.0));
}
