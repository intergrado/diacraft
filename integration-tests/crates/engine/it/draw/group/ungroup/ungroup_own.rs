//! A group with words or a figure of its own stays as a plain shape when it is taken apart, in front of its former members or behind them as `DisplayMode` says.

mod callouts;
mod containers;
mod every_master;
mod of_master;
mod part_of_master;

use diacraft_doc::{CellAddr, CellEdit, Document, Lookup, Owner, ShapeType, SheetRef, TextPart, Value, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use serde_json::json;

use crate::draw::group::group::{assert_same_picture, at, end_on_page, render};
use crate::draw::group::group_geometry::{local_sections, tied_to};
use crate::draw::group::group_size::{four_numbers, resize_group};
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::draw::shapes::edit_foreign::Dir;
use crate::{blank_session, check_session, run};

fn draw(s: &mut Session, tool: &str, from: (f64, f64), to: (f64, f64)) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": [[from.0, from.1], [to.0, to.1]]})))
}

fn group(s: &mut Session, ids: &[u32]) -> u32 {
    id_of(&run(s, "shape.group", json!({"ids": ids})))
}

fn shape_of(d: &Document, id: u32) -> &diacraft_doc::Shape {
    d.shape(&at(d, id)).unwrap()
}

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn members(d: &Document, id: u32) -> Vec<u32> {
    shape_of(d, id).children.iter().map(|shape| shape.id).collect()
}

fn words(d: &Document, id: u32) -> String {
    shape_of(d, id)
        .text
        .as_ref()
        .map(|text| {
            text.parts
                .iter()
                .filter_map(|part| match part {
                    TextPart::Chars(chars) => Some(&**chars),
                    _ => None,
                })
                .collect()
        })
        .unwrap_or_default()
}

fn set_text(s: &mut Session, id: u32, text: &str) {
    run(s, "shape.set_text", json!({"id": id, "text": text}));
}

fn set_cell(s: &mut Session, id: u32, cell: &str, formula: &str) {
    run(s, "sheet.set_cell", json!({"page": 1, "id": id, "cell": cell, "formula": formula}));
}

fn hide_text(s: &mut Session, id: u32) {
    s.edit("hide the text", |d| {
        let failed = |e: String| EngineError::Failed { cmd: "test".into(), msg: e };
        let sheet = SheetRef::Shape(at(d, id));
        d.write_cell(&sheet, &CellAddr::direct("HideText"), CellEdit::Value(Value::from_text("1")), WriteOrigin::Drawing)
            .map_err(|e| failed(e.to_string()))?;
        Ok(())
    })
    .unwrap();
}

fn local(d: &Document, id: u32, name: &str) -> Option<(Option<String>, Option<String>)> {
    match shape_of(d, id).sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(cell) => Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|v| v.text().to_owned()))),
        _ => None,
    }
}

fn three_boxes(s: &mut Session) -> [u32; 3] {
    [drop_shape(s, "rectangle", 2.0, 2.0), drop_shape(s, "rectangle", 6.0, 4.0), drop_shape(s, "rectangle", 9.0, 6.0)]
}

fn group_with_words(s: &mut Session, text: &str) -> (u32, [u32; 3]) {
    let ids = three_boxes(s);
    let g = group(s, &ids);
    set_text(s, g, text);
    (g, ids)
}

/// A drawn yellow box with `text`, made a group, with a small box added to it.
fn converted_box_with_member_words(s: &mut Session, text: &str) -> (u32, u32) {
    let outer = draw(s, "rectangle", (1.0, 1.0), (3.0, 2.0));
    set_text(s, outer, text);
    run(s, "shape.format", json!({"ids": [outer], "fill": "#FFD966"}));
    run(s, "shape.convert_to_group", json!({"ids": [outer]}));
    let small = draw(s, "rectangle", (4.0, 1.0), (4.5, 1.5));
    run(s, "shape.add_to_group", json!({"group": outer, "ids": [small]}));
    (outer, small)
}

/// A drawn yellow box with the words "outer words", made a group, with a small box added to it.
fn converted_box_with_a_member(s: &mut Session) -> (u32, u32) {
    converted_box_with_member_words(s, "outer words")
}

#[test]
fn a_group_with_words_stays_as_a_plain_shape_in_front_of_its_members() {
    let mut s = blank_session();
    let (g, ids) = group_with_words(&mut s, "words of the group");
    let was = shape_of(doc(&s), g).clone();
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(top(d), [ids[0], ids[1], ids[2], g], "the words stay as a plain shape in front of the members");
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape);
    assert!(shape_of(d, g).children.is_empty());
    assert_eq!(words(d, g), "words of the group");
    assert_eq!(shape_of(d, g).name, was.name);
    assert_eq!(shape_of(d, g).sheet, was.sheet, "its cells and sections are the same");
    assert_eq!(shape_of(d, g).text, was.text);
    assert_eq!(answer, json!({"page": 1, "ungrouped": 1, "ids": [ids[0], ids[1], ids[2], g]}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_converted_box_with_words_and_a_member_stays_with_its_figure_and_words() {
    let mut s = blank_session();
    let (outer, small) = converted_box_with_a_member(&mut s);
    let picture = render(&s);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [outer]}));
    let d = doc(&s);
    assert_eq!(top(d).len(), 2, "the figure and the small box are two shapes");
    assert_eq!(top(d), [small, outer]);
    assert_eq!(shape_of(d, outer).kind, ShapeType::Shape);
    assert!(shape_of(d, outer).children.is_empty());
    assert_eq!(words(d, outer), "outer words");
    assert!(!local_sections(d, outer).is_empty(), "the figure is there");
    assert_eq!(answer["ids"], json!([small, outer]));
    assert_same_picture(&s, &picture, "the figure and its words draw where they did");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn undo_brings_the_group_back_and_redo_takes_it_apart_again() {
    let mut s = blank_session();
    let (g, ids) = group_with_words(&mut s, "words of the group");
    let before = doc(&s).clone();
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let after = doc(&s).clone();
    assert_eq!(top(doc(&s)), [ids[0], ids[1], ids[2], g]);
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(doc(&s), &before, "Undo brings the group back with its members");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(doc(&s), &after, "Redo takes it apart again");
    assert_eq!(shape_of(doc(&s), g).kind, ShapeType::Shape);
    assert_eq!(words(doc(&s), g), "words of the group");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_display_mode_of_behind_puts_the_staying_shape_behind_its_members() {
    let mut s = blank_session();
    let (g, ids) = group_with_words(&mut s, "words of the group");
    set_cell(&mut s, g, "DisplayMode", "1");
    let picture = render(&s);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(top(d), [g, ids[0], ids[1], ids[2]]);
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape);
    assert_eq!(words(d, g), "words of the group");
    assert_eq!(answer["ids"], json!([g, ids[0], ids[1], ids[2]]));
    assert_same_picture(&s, &picture, "a group that draws behind its members");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_display_mode_of_zero_sends_a_group_with_words_as_today() {
    let mut s = blank_session();
    let (g, ids) = group_with_words(&mut s, "words of the group");
    set_cell(&mut s, g, "DisplayMode", "0");
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(top(d), ids);
    assert!(d.find_shape(Owner::Page(1), g).is_none());
    assert_eq!(answer, json!({"page": 1, "ungrouped": 1, "ids": ids}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_figure_that_draws_nothing_and_has_no_words_goes() {
    for case in ["no_show", "no_fill_no_line", "patterns_zero"] {
        let mut s = blank_session();
        let (g, small) = converted_box_with_member_words(&mut s, "");
        assert_eq!(words(doc(&s), g), "");
        let cells: &[(&str, &str)] = match case {
            "no_show" => &[("Geometry1.NoShow", "1")],
            "no_fill_no_line" => &[("Geometry1.NoFill", "1"), ("Geometry1.NoLine", "1")],
            "patterns_zero" => &[("FillPattern", "0"), ("LinePattern", "0")],
            _ => &[],
        };
        for (cell, formula) in cells {
            set_cell(&mut s, g, cell, formula);
        }
        let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
        let d = doc(&s);
        assert!(d.find_shape(Owner::Page(1), g).is_none(), "{case}: the group goes");
        assert_eq!(top(d), [small], "{case}");
        assert_eq!(answer["ids"], json!([small]), "{case}");
    }
}

#[test]
fn a_text_of_the_empty_string_sends_a_group_as_today() {
    let mut s = blank_session();
    let (g, ids) = group_with_words(&mut s, "");
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(top(d), ids);
    assert!(d.find_shape(Owner::Page(1), g).is_none());
    assert_eq!(answer["ids"], json!(ids));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_text_hidden_by_hide_text_still_keeps_a_group_as_a_shape() {
    let mut s = blank_session();
    let (g, ids) = group_with_words(&mut s, "hidden words");
    hide_text(&mut s, g);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(top(d), [ids[0], ids[1], ids[2], g]);
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape);
    assert_eq!(words(d, g), "hidden words");
    assert_eq!(answer["ids"], json!([ids[0], ids[1], ids[2], g]));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_turned_and_flipped_group_with_words_stays_where_it_was() {
    for (turn, flip) in [(30.0, None), (0.0, Some("horizontal")), (-45.0, Some("vertical"))] {
        let mut s = blank_session();
        let (g, ids) = group_with_words(&mut s, "words of the group");
        let what = format!("turned {turn}, flipped {flip:?}");
        if turn != 0.0 {
            run(&mut s, "shape.rotate", json!({"ids": [g], "by": turn}));
        }
        if let Some(axis) = flip {
            run(&mut s, "shape.flip", json!({"ids": [g], "axis": axis}));
        }
        let picture = render(&s);
        let was = shape_of(doc(&s), g).sheet.clone();
        let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
        let d = doc(&s);
        assert_eq!(words(d, g), "words of the group", "{what}");
        assert_eq!(shape_of(d, g).kind, ShapeType::Shape, "{what}");
        assert_eq!(shape_of(d, g).sheet, was, "{what}: its pose and cells are unchanged");
        assert_eq!(top(d), [ids[0], ids[1], ids[2], g], "{what}");
        assert_eq!(answer["ids"], json!([ids[0], ids[1], ids[2], g]), "{what}");
        assert_same_picture(&s, &picture, &what);
        assert_eq!(check_session(&s), Ok(()), "{what}");
    }
}

#[test]
fn a_group_with_words_inside_a_group_stays_a_tied_member_of_the_outer_group() {
    let mut s = blank_session();
    let [a, b, c] = three_boxes(&mut s);
    let inner = group(&mut s, &[a, b]);
    set_text(&mut s, inner, "inner words");
    let outer = group(&mut s, &[inner, c]);
    let picture = render(&s);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [inner]}));
    let d = doc(&s);
    assert_eq!(top(d), [outer]);
    assert_eq!(shape_of(d, outer).kind, ShapeType::Group);
    assert_eq!(members(d, outer), [a, b, inner, c], "the inner group's shape stands in front of its members, inside the outer group");
    assert_eq!(shape_of(d, inner).kind, ShapeType::Shape);
    assert_eq!(words(d, inner), "inner words");
    assert_eq!(answer["ids"], json!([a, b, inner]));
    assert!(tied_to(d, a, outer) && tied_to(d, b, outer) && tied_to(d, inner, outer), "all follow the outer group");
    assert_same_picture(&s, &picture, "a group with words inside a group");
    let was = [a, b, inner].map(|id| four_numbers(d, id));
    let [width, height, ..] = four_numbers(d, outer);
    resize_group(&mut s, outer, width * 2.0, height);
    let now = doc(&s);
    for (id, was) in [a, b, inner].into_iter().zip(was) {
        let got = four_numbers(now, id);
        assert!(
            (got[0] - was[0] * 2.0).abs() < 1.0e-9 && (got[1] - was[1]).abs() < 1.0e-9 && (got[2] - was[2] * 2.0).abs() < 1.0e-9,
            "shape {id}: {was:?} to {got:?}"
        );
    }
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_glued_to_a_group_that_stays_stays_glued_and_follows_it() {
    let mut s = blank_session();
    let (g, _) = group_with_words(&mut s, "words of the group");
    let far = drop_shape(&mut s, "rectangle", 15.0, 2.0);
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": g}, "to": {"id": far}})));
    assert!(doc(&s).page(1).unwrap().connects.iter().any(|row| row.from_sheet == connector && row.to_sheet == g));
    let (begin, end) = (end_on_page(doc(&s), connector, "Begin"), end_on_page(doc(&s), connector, "End"));
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape);
    assert!(d.page(1).unwrap().connects.iter().any(|row| row.from_sheet == connector && row.to_sheet == g), "the Connect row stays");
    assert_eq!(
        local(d, connector, "BeginX").and_then(|(formula, _)| formula),
        Some("_WALKGLUE(BegTrigger,EndTrigger,WalkPreference)".to_owned()),
        "the end stays glued"
    );
    let (now_begin, now_end) = (end_on_page(d, connector, "Begin"), end_on_page(d, connector, "End"));
    assert!((now_begin.0 - begin.0).abs() < 1.0e-8 && (now_begin.1 - begin.1).abs() < 1.0e-8, "the glued end stays where it was");
    assert!((now_end.0 - end.0).abs() < 1.0e-8 && (now_end.1 - end.1).abs() < 1.0e-8);
    run(&mut s, "shape.move", json!({"page": 1, "ids": [g], "dx": 1.0, "dy": 0.0}));
    let moved = end_on_page(doc(&s), connector, "Begin");
    assert!(
        (moved.0 - now_begin.0).abs() > 1.0e-8 || (moved.1 - now_begin.1).abs() > 1.0e-8,
        "the connector follows the shape that stays: {now_begin:?} to {moved:?}"
    );
    run(&mut s, "shape.move", json!({"page": 1, "ids": [g], "dx": 1.0, "dy": 0.0}));
    let twice = end_on_page(doc(&s), connector, "Begin");
    assert!(
        (twice.0 - (moved.0 + 1.0)).abs() < 1.0e-8 && (twice.1 - moved.1).abs() < 1.0e-8,
        "the connector keeps following the shape that stays: {moved:?} to {twice:?}"
    );
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_connector_glued_to_a_group_that_goes_keeps_a_plain_point() {
    let mut s = blank_session();
    let ids = three_boxes(&mut s);
    let g = group(&mut s, &[ids[0], ids[1]]);
    let far = drop_shape(&mut s, "rectangle", 9.0, 2.0);
    let connector = id_of(&run(&mut s, "connector.add", json!({"page": 1, "from": {"id": g}, "to": {"id": far}})));
    let begin = end_on_page(doc(&s), connector, "Begin");
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert!(d.find_shape(Owner::Page(1), g).is_none());
    assert!(d.page(1).unwrap().connects.iter().all(|row| row.to_sheet != g && row.from_sheet != g));
    assert_eq!(local(d, connector, "BeginX").and_then(|(formula, _)| formula), None, "the end is a plain point");
    let now = end_on_page(d, connector, "Begin");
    assert!((now.0 - begin.0).abs() < 1.0e-8 && (now.1 - begin.1).abs() < 1.0e-8);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_comment_on_a_group_stays_on_the_shape_that_stays() {
    let mut s = blank_session();
    let (g, _) = group_with_words(&mut s, "words of the group");
    run(&mut s, "comment.add", json!({"id": g, "text": "on the group"}));
    assert_eq!(doc(&s).comments.len(), 1);
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape);
    assert_eq!(d.comments.len(), 1);
    let comment = d.comments.iter().next().unwrap();
    assert_eq!(comment.shape, Some(g), "the comment still names the shape that stays");
    assert_eq!(&*comment.text, "on the group");
    assert_eq!(run(&mut s, "comment.list", json!({"id": g}))["comments"].as_array().unwrap().len(), 1);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn removing_every_member_of_a_group_with_words_takes_the_group_and_its_words_with_it() {
    let mut s = blank_session();
    let ids = three_boxes(&mut s);
    let g = group(&mut s, &ids);
    set_text(&mut s, g, "words of the group");
    let answer = run(&mut s, "shape.remove_from_group", json!({"ids": ids}));
    let d = doc(&s);
    assert!(d.find_shape(Owner::Page(1), g).is_none(), "the group goes with its words, as today");
    assert_eq!(top(d), ids);
    assert_eq!(answer["deleted"], json!([g]));
    assert_eq!(answer["ids"], json!(ids));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn removing_every_member_from_a_group_with_nothing_of_its_own_goes_as_today() {
    let mut s = blank_session();
    let ids = three_boxes(&mut s);
    let g = group(&mut s, &[ids[0], ids[1]]);
    let answer = run(&mut s, "shape.remove_from_group", json!({"ids": [ids[0], ids[1]]}));
    let d = doc(&s);
    assert!(d.find_shape(Owner::Page(1), g).is_none());
    assert_eq!(answer["deleted"], json!([g]));
    assert_eq!(top(d), [ids[0], ids[1], ids[2]]);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn an_ungrouped_group_shape_is_saved_and_opened_again_in_each_format() {
    for name in ["own.vsdx", "own.odg", "own.diacraft"] {
        let mut s = blank_session();
        let (outer, small) = converted_box_with_a_member(&mut s);
        run(&mut s, "shape.ungroup", json!({"ids": [outer]}));
        assert_eq!(top(doc(&s)), [small, outer]);
        let dir = Dir::new();
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut t = Session::isolated();
        run(&mut t, "file.open", json!({"path": path}));
        let d = doc(&t);
        let shapes = &d.pages.get(0).unwrap().shapes;
        assert_eq!(shapes.len(), 2, "{name}: two shapes");
        let keeping = shapes.iter().find(|shape| words(d, shape.id) == "outer words").unwrap_or_else(|| panic!("{name}: no shape holds the words"));
        assert_eq!(keeping.kind, ShapeType::Shape, "{name}");
        assert!(keeping.children.is_empty(), "{name}");
        assert!(!local_sections(d, keeping.id).is_empty(), "{name}: the figure is there");
        assert_eq!(words(d, keeping.id), "outer words", "{name}");
        assert_eq!(check_session(&t), Ok(()), "{name}");
    }
}

#[test]
fn a_group_with_a_figure_and_words_in_an_odg_file_saves_into_it_after_ungroup_and_reads_again() {
    let dir = Dir::new();
    let mut s = blank_session();
    converted_box_with_a_member(&mut s);
    let path = dir.path("own.odg");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": path}));
    let group = doc(&opened)
        .pages
        .get(0)
        .and_then(|page| page.shapes.iter().find(|shape| !shape.children.is_empty()))
        .map(|shape| shape.id)
        .expect("the file holds the group");
    run(&mut opened, "shape.ungroup", json!({"ids": [group]}));
    crate::io::formats::odgfile::odg_file::save(&mut opened);
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": path}));
    let d = doc(&again);
    let shapes = &d.pages.get(0).unwrap().shapes;
    assert_eq!(shapes.len(), 2, "the figure and the small box");
    let keeping = shapes.iter().find(|shape| words(d, shape.id) == "outer words").expect("the words are there");
    assert_eq!(keeping.kind, ShapeType::Shape);
    assert!(keeping.children.is_empty());
    assert!(!local_sections(d, keeping.id).is_empty(), "the figure is there");
    assert_eq!(check_session(&again), Ok(()));
}

#[test]
fn two_groups_one_staying_and_one_going_keep_the_order_of_all_shapes() {
    let mut s = blank_session();
    let ids: Vec<u32> = (0..4).map(|i| drop_shape(&mut s, "rectangle", 1.5 + 1.5 * f64::from(i), 2.0)).collect();
    let stay = group(&mut s, &[ids[0], ids[1]]);
    let goes = group(&mut s, &[ids[2], ids[3]]);
    set_text(&mut s, stay, "stays");
    assert_eq!(top(doc(&s)), [stay, goes]);
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [goes, stay]}));
    let d = doc(&s);
    assert_eq!(top(d), [ids[0], ids[1], stay, ids[2], ids[3]]);
    assert_eq!(shape_of(d, stay).kind, ShapeType::Shape);
    assert!(d.find_shape(Owner::Page(1), goes).is_none());
    assert_eq!(answer, json!({"page": 1, "ungrouped": 2, "ids": [ids[0], ids[1], stay, ids[2], ids[3]]}));
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn ungrouping_removes_a_member_formula_that_names_the_shape_that_stays() {
    let mut s = blank_session();
    let ids = three_boxes(&mut s);
    let g = group(&mut s, &ids);
    set_text(&mut s, g, "words of the group");
    assert!(
        local(doc(&s), ids[0], "Width").and_then(|(formula, _)| formula).is_some_and(|formula| formula.starts_with(&format!("Sheet.{g}!Width*")))
    );
    run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(local(d, ids[0], "Width").and_then(|(formula, _)| formula), None, "the member no longer follows the shape that stays");
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape);
    assert_eq!(check_session(&s), Ok(()));
}

/// A box group (10) that draws its own figure, with a member box (11) and a member arrow (12) from it to the box's own connection point 0.
fn drawing_with_a_box_and_its_arrow() -> Vec<u8> {
    use diacraft_testkit::package::{PageSpec, VsdxBuilder, shape, shape_with};
    let member = shape(
        11,
        r#"<Cell N="PinX" V="1"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0.5" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="FillPattern" V="1"/><Cell N="LinePattern" V="1"/>"#,
    );
    let arrow = shape(
        12,
        r##"<Cell N="BeginX" V="1.5"/><Cell N="BeginY" V="1"/><Cell N="EndX" V="4" F="PAR(PNT(Sheet.10!Connections.X1,Sheet.10!Connections.Y1))"/><Cell N="EndY" V="1" F="PAR(PNT(Sheet.10!Connections.X1,Sheet.10!Connections.Y1))"/><Cell N="PinX" V="2.75" F="(BeginX+EndX)/2"/><Cell N="PinY" V="1" F="(BeginY+EndY)/2"/><Cell N="Width" V="2.5" F="SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"/><Cell N="Height" V="0"/><Cell N="LocPinX" V="1.25" F="Width*0.5"/><Cell N="LocPinY" V="0" F="Height*0.5"/><Cell N="Angle" V="0" F="ATAN2(EndY-BeginY,EndX-BeginX)"/><Cell N="LinePattern" V="1"/><Cell N="EndArrow" V="4"/><Section N="User"><Row N="DiaCraftRoute"><Cell N="Value" V="1"/></Row></Section>"##,
    );
    let group = shape_with(
        10,
        r#" Type="Group""#,
        &format!(
            r##"<Cell N="PinX" V="5"/><Cell N="PinY" V="5"/><Cell N="Width" V="4"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="2" F="Width*0.5"/><Cell N="LocPinY" V="1" F="Height*0.5"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#ffffff"/><Cell N="LinePattern" V="1"/>
<Section N="Geometry" IX="0"><Cell N="NoFill" V="0"/><Cell N="NoLine" V="0"/><Cell N="NoShow" V="0"/>
<Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="2"><Cell N="X" V="4" F="Width"/><Cell N="Y" V="0"/></Row>
<Row T="LineTo" IX="3"><Cell N="X" V="4" F="Width"/><Cell N="Y" V="2" F="Height"/></Row>
<Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="2" F="Height"/></Row>
<Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>
<Section N="Connection"><Row IX="0"><Cell N="X" V="4" F="Width"/><Cell N="Y" V="1" F="Height*0.5"/><Cell N="DirX" V="1"/><Cell N="DirY" V="0"/></Row></Section>
<Shapes>{member}{arrow}</Shapes>"##
        ),
    );
    let connects = r#"<Connect FromSheet="12" FromCell="EndX" FromPart="12" ToSheet="10" ToCell="Connections.X1" ToPart="100"/>"#;
    VsdxBuilder::new().page(PageSpec::new(1, "Page-1").shapes(&group).connects(connects)).build()
}

#[test]
fn an_arrow_inside_a_group_glued_to_the_box_that_stays_follows_it() {
    let dir = Dir::new();
    let path = dir.path("box.vsdx");
    std::fs::write(&path, drawing_with_a_box_and_its_arrow()).unwrap();
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    let (g, arrow) = (10, 12);
    assert_eq!(members(doc(&s), g), [11, 12], "the box holds a shape and an arrow");
    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    assert_eq!(answer["ungrouped"], json!(1), "the box is ungrouped: {answer}");
    let d = doc(&s);
    assert_eq!(shape_of(d, g).kind, ShapeType::Shape, "the box stays as a plain shape");
    assert_eq!(members(d, g), Vec::<u32>::new(), "the box holds no member now");
    assert!(d.page(1).unwrap().connects.iter().any(|row| row.from_sheet == arrow && row.to_sheet == g), "the Connect row stays");
    let before = end_on_page(d, arrow, "End");
    run(&mut s, "shape.move", json!({"page": 1, "ids": [g], "dx": 1.0, "dy": 0.0}));
    let moved = end_on_page(doc(&s), arrow, "End");
    assert!(
        (moved.0 - before.0 - 1.0).abs() < 1.0e-8 && (moved.1 - before.1).abs() < 1.0e-8,
        "the end follows the box that stays: {before:?} to {moved:?}"
    );
    assert_eq!(
        local(doc(&s), arrow, "EndX").and_then(|(formula, _)| formula),
        Some("PAR(PNT(Sheet.10!Connections.X1,Sheet.10!Connections.Y1))".to_owned()),
        "the end keeps its glue formula"
    );
    let saved = dir.path("moved.vsdx");
    run(&mut s, "file.save_as", json!({"path": saved}));
    let mut t = Session::isolated();
    run(&mut t, "file.open", json!({"path": saved}));
    let opened = end_on_page(doc(&t), arrow, "End");
    assert!((opened.0 - moved.0).abs() < 1.0e-8 && (opened.1 - moved.1).abs() < 1.0e-8, "saved and opened: {moved:?} to {opened:?}");
    run(&mut t, "shape.move", json!({"page": 1, "ids": [g], "dx": 1.0, "dy": 0.0}));
    let again = end_on_page(doc(&t), arrow, "End");
    assert!(
        (again.0 - opened.0 - 1.0).abs() < 1.0e-8 && (again.1 - opened.1).abs() < 1.0e-8,
        "the end follows after a save and an open: {opened:?} to {again:?}"
    );
    assert_eq!(check_session(&s), Ok(()));
    assert_eq!(check_session(&t), Ok(()));
}
