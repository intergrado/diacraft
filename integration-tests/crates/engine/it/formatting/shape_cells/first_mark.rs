//! The first mark of a line end and the size the picture draws: a formatting command that gives a line end a mark writes the medium size beside it when no cell in the shape's chain states one.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Lookup, Owner, SheetRef, Value, WriteOrigin};
use diacraft_engine::{EngineError, Session};
use diacraft_render::View;
use serde_json::{Value as Json, json};

use crate::support::odg_build::{Dir, Drawing, content_of, open_drawing};
use crate::{blank_session, check_session, run, snapshot};

const LINE: &str = r#"<draw:line draw:style-name="gr1" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm"/>"#;

const TWO_STYLES: &str = concat!(
    r##"<style:style style:name="one" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#000000"/></style:style>"##,
    r##"<style:style style:name="two" style:family="graphic"><style:graphic-properties draw:fill="none" draw:stroke="solid" svg:stroke-width="0.05cm" svg:stroke-color="#000000"/></style:style>"##
);

const TWO_LINES: &str = concat!(
    r#"<draw:line draw:style-name="one" svg:x1="2cm" svg:y1="2cm" svg:x2="8cm" svg:y2="2cm"/>"#,
    r#"<draw:line draw:style-name="two" svg:x1="2cm" svg:y1="4cm" svg:x2="8cm" svg:y2="4cm"/>"#
);

fn odg_line(dir: &Dir) -> Session {
    open_drawing(dir, &Drawing::new().page(LINE))
}

fn first_shape(s: &Session) -> (u32, u32) {
    let page = s.document().unwrap().pages.get(0).unwrap();
    let id = page.shapes.get(0).unwrap().id;
    (page.id, id)
}

fn local(d: &Document, id: u32, name: &str) -> Option<Cell> {
    let shape = d.pages.iter().flat_map(|page| page.shapes.iter()).find(|shape| shape.id == id)?;
    match shape.sheet.lookup(&CellAddr::direct(name)) {
        Lookup::Found(cell) => Some(cell.clone()),
        _ => None,
    }
}

fn local_number(d: &Document, id: u32, name: &str) -> Option<f64> {
    local(d, id, name).and_then(|cell| cell.value.and_then(|value| value.number()))
}

fn read_cell(s: &mut Session, page: u32, id: u32, name: &str) -> Json {
    run(s, "sheet.cell", json!({"page": page, "id": id, "cell": name}))
}

fn draw_line(s: &mut Session) -> u32 {
    let made = run(s, "shape.draw", json!({"page": 1, "tool": "line", "points": [[1, 1], [3, 1]]}));
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn format(s: &mut Session, page: u32, ids: &[u32], keys: Json) {
    let mut params = keys;
    params["page"] = json!(page);
    params["ids"] = json!(ids);
    run(s, "shape.format", params);
}

fn set_style_cell(s: &mut Session, style: u32, name: &str, value: &str) {
    s.edit("test: a style cell", |d| {
        d.write_cell(&SheetRef::Style(style), &CellAddr::direct(name), CellEdit::Value(Value::from_text(value)), WriteOrigin::Drawing)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

fn remove_local_cell(s: &mut Session, page: u32, id: u32, name: &str) {
    s.edit("test: take a cell out", |d| {
        let at = d.find_shape(Owner::Page(page), id).unwrap();
        d.counted_mut(&SheetRef::Shape(at)).unwrap().remove_cell(&CellAddr::direct(name));
        Ok(())
    })
    .unwrap();
}

fn render_page(s: &Session, page: u32) -> Vec<u8> {
    let doc = s.document().unwrap();
    let view = View::fit_page(doc, page, 100.0).unwrap();
    crate::support::untimed::renderer().render(doc, page, &view).rgba_premul
}

fn marker_start_width(content: &str, style: &str) -> Option<String> {
    let name = format!(r#"style:name="{style}""#);
    let at = content.find(&name)?;
    let body = &content[at..at + content[at..].find("</style:style>")?];
    let key = r#"draw:marker-start-width=""#;
    let from = body.find(key)? + key.len();
    Some(body[from..].split('"').next()?.to_owned())
}

#[test]
fn a_first_mark_on_an_odg_line_writes_the_medium_arrow_size_and_the_picture_does_not_change() {
    let dir = Dir::new();
    let mut s = odg_line(&dir);
    let (page, id) = first_shape(&s);
    let before = read_cell(&mut s, page, id, "BeginArrowSize");
    assert_eq!((before["value"].clone(), before["origin"].clone()), (json!(0.0), json!("default")), "{before}");
    assert!(local(s.document().unwrap(), id, "BeginArrowSize").is_none());
    let steps = snapshot(&s).undo_steps;
    format(&mut s, page, &[id], json!({"begin_arrow": 4}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let cell = read_cell(&mut s, page, id, "BeginArrowSize");
    assert_eq!((cell["value"].clone(), cell["origin"].clone()), (json!(2.0), json!("local")), "{cell}");
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrow"), Some(4.0));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrowSize"), Some(2.0));
    let look = run(&mut s, "shape.formatting", json!({"page": page, "ids": [id]}));
    assert_eq!((look["shapes"][0]["begin_arrow"].clone(), look["shapes"][0]["begin_arrow_size"].clone()), (json!(4), json!(2)), "{look}");
    assert_eq!(check_session(&s), Ok(()));
    let drawn = render_page(&s, page);
    run(&mut s, "edit.undo", json!({}));
    assert!(local(s.document().unwrap(), id, "BeginArrow").is_none());
    assert!(local(s.document().unwrap(), id, "BeginArrowSize").is_none());
    let back = read_cell(&mut s, page, id, "BeginArrowSize");
    assert_eq!((back["value"].clone(), back["origin"].clone()), (json!(0.0), json!("default")), "{back}");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrowSize"), Some(2.0));
    remove_local_cell(&mut s, page, id, "BeginArrowSize");
    assert!(local(s.document().unwrap(), id, "BeginArrowSize").is_none());
    let without = render_page(&s, page);
    assert_eq!(drawn, without, "the mark with the size cell and the mark without it draw the same pixels");
}

#[test]
fn a_new_drawings_root_arrow_size_is_kept_and_nothing_more_is_written() {
    let mut s = blank_session();
    set_style_cell(&mut s, 0, "BeginArrowSize", "5");
    let id = draw_line(&mut s);
    let before = read_cell(&mut s, 1, id, "BeginArrowSize");
    assert_eq!((before["value"].clone(), before["origin"].clone()), (json!(5.0), json!("inherited")), "{before}");
    format(&mut s, 1, &[id], json!({"begin_arrow": 4}));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrow"), Some(4.0));
    assert!(local(s.document().unwrap(), id, "BeginArrowSize").is_none(), "the root states the size: nothing else is written");
    let after = read_cell(&mut s, 1, id, "BeginArrowSize");
    assert_eq!((after["value"].clone(), after["origin"].clone()), (json!(5.0), json!("inherited")), "{after}");
    let look = run(&mut s, "shape.formatting", json!({"page": 1, "ids": [id]}));
    assert_eq!((look["shapes"][0]["begin_arrow"].clone(), look["shapes"][0]["begin_arrow_size"].clone()), (json!(4), json!(5)), "{look}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_line_with_its_own_arrow_size_keeps_it_when_a_mark_is_given() {
    let mut s = blank_session();
    let id = draw_line(&mut s);
    format(&mut s, 1, &[id], json!({"begin_arrow_size": 5}));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrowSize"), Some(5.0));
    format(&mut s, 1, &[id], json!({"begin_arrow": 4}));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrow"), Some(4.0));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrowSize"), Some(5.0));
    let look = run(&mut s, "shape.formatting", json!({"page": 1, "ids": [id]}));
    assert_eq!((look["shapes"][0]["begin_arrow"].clone(), look["shapes"][0]["begin_arrow_size"].clone()), (json!(4), json!(5)), "{look}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn both_line_ends_given_in_one_call_write_both_sizes_and_one_undo_takes_them_back() {
    let dir = Dir::new();
    let mut s = odg_line(&dir);
    let (page, id) = first_shape(&s);
    let steps = snapshot(&s).undo_steps;
    format(&mut s, page, &[id], json!({"begin_arrow": 4, "end_arrow": 13}));
    assert_eq!(snapshot(&s).undo_steps, steps + 1);
    let d = s.document().unwrap();
    assert_eq!(
        ["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize"].map(|name| local_number(d, id, name)),
        [Some(4.0), Some(2.0), Some(13.0), Some(2.0)]
    );
    for name in ["BeginArrowSize", "EndArrowSize"] {
        let cell = read_cell(&mut s, page, id, name);
        assert_eq!((cell["value"].clone(), cell["origin"].clone()), (json!(2.0), json!("local")), "{name}: {cell}");
    }
    run(&mut s, "edit.undo", json!({}));
    let d = s.document().unwrap();
    assert_eq!(["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize"].map(|name| local_number(d, id, name)), [None, None, None, None]);
    assert_eq!(snapshot(&s).undo_steps, steps);
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_format_call_with_a_size_writes_that_arrow_size_instead_of_the_medium_one() {
    let dir = Dir::new();
    let mut s = odg_line(&dir);
    let (page, id) = first_shape(&s);
    format(&mut s, page, &[id], json!({"begin_arrow": 4, "begin_arrow_size": 5}));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrow"), Some(4.0));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrowSize"), Some(5.0));
    assert!(local(s.document().unwrap(), id, "EndArrowSize").is_none());
    let cell = read_cell(&mut s, page, id, "BeginArrowSize");
    assert_eq!((cell["value"].clone(), cell["origin"].clone()), (json!(5.0), json!("local")), "{cell}");
    assert_eq!(check_session(&s), Ok(()));
}

/// Format Painter sends the look of its source through `shape.format`, as `shape.formatting` gives it.
fn painted_from(s: &mut Session, source_page: u32, source_id: u32) -> Json {
    let look = run(s, "shape.formatting", json!({"page": source_page, "ids": [source_id]}))["shapes"][0].clone();
    let mut params = json!({});
    for key in [
        "fill",
        "line",
        "weight",
        "pattern",
        "begin_arrow",
        "end_arrow",
        "begin_arrow_size",
        "end_arrow_size",
        "rounding",
        "fill_transparency",
        "line_transparency",
        "line_cap",
        "compound",
    ] {
        if !look[key].is_null() {
            params[key] = look[key].clone();
        }
    }
    params
}

#[test]
fn format_painter_from_a_marked_line_to_an_odg_line_writes_the_medium_arrow_size() {
    let dir = Dir::new();
    let mut s = odg_line(&dir);
    let (page, source) = first_shape(&s);
    let target = {
        let made = run(&mut s, "shape.draw", json!({"page": page, "tool": "line", "points": [[2, 4], [6, 4]]}));
        u32::try_from(made["id"].as_u64().unwrap()).unwrap()
    };
    format(&mut s, page, &[source], json!({"begin_arrow": 4}));
    assert_eq!(local_number(s.document().unwrap(), source, "BeginArrowSize"), Some(2.0));
    let params = painted_from(&mut s, page, source);
    format(&mut s, page, &[target], params);
    assert_eq!(local_number(s.document().unwrap(), target, "BeginArrow"), Some(4.0));
    assert_eq!(local_number(s.document().unwrap(), target, "BeginArrowSize"), Some(2.0));
    let cell = read_cell(&mut s, page, target, "BeginArrowSize");
    assert_eq!((cell["value"].clone(), cell["origin"].clone()), (json!(2.0), json!("local")), "{cell}");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_first_mark_saves_and_opens_with_its_size_through_three_formats() {
    let dir = Dir::new();
    let mut s = odg_line(&dir);
    let (page, id) = first_shape(&s);
    format(&mut s, page, &[id], json!({"begin_arrow": 4}));
    for name in ["first.diacraft", "first.vsdx", "first.odg"] {
        let path = dir.path(name);
        run(&mut s, "file.save_as", json!({"path": path}));
        let mut again = Session::isolated();
        let opened = run(&mut again, "file.open", json!({"path": path}));
        assert_eq!(opened["file"]["warning_count"], 0, "{name}: {opened}");
        let (page, id) = first_shape(&again);
        let cell = read_cell(&mut again, page, id, "BeginArrowSize");
        assert_eq!((cell["value"].clone(), cell["origin"].clone()), (json!(2.0), json!("local")), "{name}: {cell}");
        let look = run(&mut again, "shape.formatting", json!({"page": page, "ids": [id]}));
        assert_eq!((look["shapes"][0]["begin_arrow"].clone(), look["shapes"][0]["begin_arrow_size"].clone()), (json!(4), json!(2)), "{name}: {look}");
        assert_eq!(check_session(&again), Ok(()), "{name}");
    }
}

#[test]
fn an_odg_saved_into_its_own_file_after_a_first_mark_keeps_the_arrow_marker_width() {
    let dir = Dir::new();
    let drawing = Drawing { auto: TWO_STYLES.to_owned(), ..Drawing::new() }.page(TWO_LINES);
    let mut s = open_drawing(&dir, &drawing);
    let (page, ids) = {
        let page = s.document().unwrap().pages.get(0).unwrap();
        (page.id, page.shapes.iter().map(|shape| shape.id).collect::<Vec<_>>())
    };
    format(&mut s, page, &[ids[0]], json!({"begin_arrow": 4}));
    format(&mut s, page, &[ids[1]], json!({"begin_arrow": 4, "begin_arrow_size": 2}));
    assert_eq!(local_number(s.document().unwrap(), ids[0], "BeginArrowSize"), Some(2.0));
    assert_eq!(local_number(s.document().unwrap(), ids[1], "BeginArrowSize"), Some(2.0));
    run(&mut s, "file.save", json!({}));
    let content = content_of(&dir.read("a.odg"));
    let implicit = marker_start_width(&content, "one");
    let explicit = marker_start_width(&content, "two");
    assert!(implicit.is_some(), "the saved line states its marker width: {content}");
    assert_eq!(implicit, explicit, "the medium size writes the marker width class 2 writes");
    assert_eq!(check_session(&s), Ok(()));
}

#[test]
fn a_mark_written_directly_leaves_the_default_arrow_size_zero() {
    let dir = Dir::new();
    let mut s = odg_line(&dir);
    let (page, id) = first_shape(&s);
    run(&mut s, "sheet.set_cell", json!({"page": page, "id": id, "cell": "BeginArrow", "formula": "4"}));
    assert_eq!(local_number(s.document().unwrap(), id, "BeginArrow"), Some(4.0));
    assert!(local(s.document().unwrap(), id, "BeginArrowSize").is_none());
    let cell = read_cell(&mut s, page, id, "BeginArrowSize");
    assert_eq!(
        (cell["value"].clone(), cell["origin"].clone(), cell["default"]["value"].clone()),
        (json!(0.0), json!("default"), json!(0.0)),
        "{cell}"
    );
    assert_eq!(check_session(&s), Ok(()));
}
