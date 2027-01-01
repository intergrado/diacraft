//! The Behavior dialog's Double-Click tab as cells:
//! what `shape.behavior` reads of `EventDblClick`, what `shape.set_behavior` writes, what a double click then does, and
//! that the choices are read back from all three file types.

use diacraft_doc::{Cell, CellAddr, CellEdit, Document, Owner, SheetRef, Value as CellValue, WriteOrigin};
use diacraft_engine::draw::double_click::on_double_click;
use diacraft_engine::{EngineError, Session};
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use serde_json::{Value as Json, json};

use crate::draw::protect::protect::box_at;
use crate::draw::shapes::edit::{doc, id_of};
use crate::support::native_common::Dir;
use crate::{bad_params_msg, blank_session, run, snapshot};

/// Writes `formula` into the `EventDblClick` of shape `id` of page 1, or a plain value and no formula.
fn event(s: &mut Session, id: u32, formula: Option<&str>) {
    s.edit("test event", |d| {
        let sheet = SheetRef::Shape(d.find_shape(Owner::Page(1), id).expect("the shape"));
        let edit = match formula {
            Some(formula) => CellEdit::Cell(Cell::with_formula(formula, Some(CellValue::from_text("0")))),
            None => CellEdit::Value(CellValue::from_text("0")),
        };
        d.write_cell(&sheet, &CellAddr::direct("EventDblClick"), edit, WriteOrigin::Automation)
            .map(|_| ())
            .map_err(|e| EngineError::Internal { cmd: "test".into(), msg: e.to_string() })
    })
    .unwrap();
}

fn read(s: &mut Session, id: u32) -> Json {
    run(s, "shape.behavior", json!({"ids": [id]}))["shapes"][0].clone()
}

fn set(s: &mut Session, id: u32, mut params: Json) -> Json {
    params["ids"] = json!([id]);
    run(s, "shape.set_behavior", params)
}

fn refused(s: &mut Session, id: u32, mut params: Json) -> String {
    params["ids"] = json!([id]);
    let before = snapshot(s);
    let e = s.execute("shape.set_behavior", &params).expect_err("the call is refused");
    let now = snapshot(s);
    assert_eq!((now.document, now.undo_steps), (before.document, before.undo_steps), "a refusal changes nothing");
    bad_params_msg(&e).to_owned()
}

/// The formula and the value of the shape's own `EventDblClick`, `None` where it holds no cell.
fn held(d: &Document, id: u32) -> Option<(Option<String>, Option<String>)> {
    let shape = d.shape(&d.find_shape(Owner::Page(1), id)?)?;
    let cell = shape.sheet.cell("EventDblClick")?;
    Some((cell.formula.text().map(str::to_owned), cell.value.as_ref().map(|v| v.text().to_owned())))
}

fn formula_of(d: &Document, id: u32) -> Option<String> {
    held(d, id).and_then(|(formula, _)| formula)
}

#[test]
fn the_query_reads_what_a_double_click_is_set_to() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    assert_eq!(read(&mut s, id)["double_click"], json!("default"), "a shape with no cell does the default");
    for (formula, want) in [
        (Some("DEFAULTEVENT()"), json!({"double_click": "default"})),
        (None, json!({"double_click": "nothing"})),
        (Some("0"), json!({"double_click": "nothing"})),
        (Some(r#"OPENPAGE("Page-2")"#), json!({"double_click": "page", "goto_page": "Page-2", "new_window": true})),
        (Some("OPENTEXTWIN()"), json!({"double_click": "text"})),
        (Some("_OPENTEXTWIN()"), json!({"double_click": "text"})),
        (Some("OPENSHEETWIN()"), json!({"double_click": "sheet"})),
        (Some(r#"HELP("a ""quoted"" word")"#), json!({"double_click": "help", "help_text": r#"a "quoted" word"#})),
        (Some(r#"GOTOPAGE("Page-2")"#), json!({"double_click": "page", "goto_page": "Page-2", "new_window": false})),
        (Some(r#"HYPERLINK("","Page-2","",TRUE)"#), json!({"double_click": "page", "goto_page": "Page-2", "new_window": true})),
        (Some("OPENGROUPWIN()"), json!({"double_click": "group_window"})),
        (Some(r#"DOOLEVERB("edit")"#), json!({"double_click": "ole_verb"})),
        (Some(r#"CALLTHIS("Brivo")"#), json!({"double_click": "macro"})),
        (Some(r#"RUNMACRO("Brivo")"#), json!({"double_click": "macro"})),
        (Some(r#"RUNADDON("Sorter.Main")"#), json!({"double_click": "macro"})),
        (Some("SETF(GETREF(User.a),1)"), json!({"double_click": "custom"})),
        (Some("GOTOPAGE(User.Where)"), json!({"double_click": "custom"})),
        (Some(r#"HYPERLINK("https://example.net")"#), json!({"double_click": "custom"})),
        (Some("OPENTEXTWIN()+0"), json!({"double_click": "custom"})),
        (Some("OPENGROUPWIN("), json!({"double_click": "custom"})),
        // Last: the sheet keeps a guarded cell from the writes that would follow it.
        (Some("GUARD(OPENTEXTWIN())"), json!({"double_click": "text"})),
    ] {
        event(&mut s, id, formula);
        let got = read(&mut s, id);
        for (key, value) in want.as_object().expect("a map") {
            assert_eq!(&got[key], value, "{formula:?} {key}");
        }
    }
}

#[test]
fn each_choice_writes_its_formula_and_the_same_choice_again_writes_nothing() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    run(&mut s, "page.add", json!({}));
    for (params, formula) in [
        (json!({"double_click": "text"}), Some("OPENTEXTWIN()")),
        (json!({"double_click": "sheet"}), Some("OPENSHEETWIN()")),
        (json!({"double_click": "help", "help_text": "say \"yes\""}), Some(r#"HELP("say ""yes""")"#)),
        (json!({"double_click": "page", "goto_page": "Page-2"}), Some(r#"GOTOPAGE("Page-2")"#)),
        (json!({"double_click": "page", "goto_page": "Page-2", "new_window": true}), Some(r#"OPENPAGE("Page-2")"#)),
        (json!({"double_click": "nothing"}), None),
    ] {
        assert_eq!(set(&mut s, id, params.clone())["changed"], json!(1), "{params}");
        assert_eq!(formula_of(doc(&s), id).as_deref(), formula, "{params}");
        let before = snapshot(&s);
        assert_eq!(set(&mut s, id, params.clone())["changed"], json!(0), "the same again: {params}");
        let now = snapshot(&s);
        assert_eq!((now.document, now.undo_steps), (before.document, before.undo_steps), "no step: {params}");
    }
    assert_eq!(held(doc(&s), id), Some((None, Some("0".to_owned()))), "no action is a plain value with no formula");
    set(&mut s, id, json!({"double_click": "default"}));
    assert_eq!(formula_of(doc(&s), id).as_deref(), Some("DEFAULTEVENT()"), "the default is written as its call");
    assert_eq!(read(&mut s, id)["double_click"], json!("default"));
    assert_eq!(
        s.history().and_then(|h| h.next_undo_label().map(str::to_owned)).as_deref(),
        Some("Behavior Properties"),
        "one step, named Behavior Properties"
    );
}

#[test]
fn the_default_over_a_master_that_holds_another_call_writes_default_event() {
    let master = MasterBuilder::new().name("Opens the sheet").shape(ShapeBuilder::new(1).formula("EventDblClick", "OPENSHEETWIN()", "0"));
    let built = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1))).build();
    let mut s = blank_session();
    s.edit("Open", |d| {
        *d = built;
        Ok(())
    })
    .unwrap();
    assert_eq!(read(&mut s, 10)["double_click"], json!("sheet"), "the master's call");
    set(&mut s, 10, json!({"double_click": "default"}));
    assert_eq!(formula_of(doc(&s), 10).as_deref(), Some("DEFAULTEVENT()"));
    assert_eq!(read(&mut s, 10)["double_click"], json!("default"));
}

#[test]
fn a_group_window_is_set_on_a_group_and_refused_on_a_plain_shape() {
    let mut s = blank_session();
    let a = box_at(&mut s, 2.0, 2.0);
    let b = box_at(&mut s, 5.0, 2.0);
    let c = box_at(&mut s, 8.0, 2.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    assert_eq!(set(&mut s, g, json!({"double_click": "group_window"}))["changed"], json!(1));
    assert_eq!(formula_of(doc(&s), g).as_deref(), Some("OPENGROUPWIN()"));
    assert_eq!(format!("{:?}", on_double_click(doc(&s), 1, g)), "GroupWindow");
    assert!(refused(&mut s, c, json!({"double_click": "group_window"})).contains("group"));
}

/// A cell that only a style holds is no cell of the shape's own or its master's: the text opens.
#[test]
fn a_plain_zero_of_a_style_alone_is_no_cell_of_the_shape() {
    let built = DocBuilder::new().root(|style| style.cell("EventDblClick", "0")).page(1, PageBuilder::new().shape(ShapeBuilder::new(10))).build();
    assert_eq!(format!("{:?}", on_double_click(&built, 1, 10)), "EditText");
    let master = MasterBuilder::new().name("Held").shape(ShapeBuilder::new(1).cell("EventDblClick", "0"));
    let built = DocBuilder::new().master(1, master).page(1, PageBuilder::new().shape(ShapeBuilder::new(10).master(1))).build();
    assert_eq!(format!("{:?}", on_double_click(&built, 1, 10)), "Nothing", "the master's cell counts");
}

#[test]
fn a_custom_formula_stays_when_another_box_is_set() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    event(&mut s, id, Some("SETF(GETREF(User.a),1)"));
    set(&mut s, id, json!({"non_printing": true}));
    assert_eq!(formula_of(doc(&s), id).as_deref(), Some("SETF(GETREF(User.a),1)"));
}

#[test]
fn a_choice_that_cannot_be_written_is_refused_in_words() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    let guide = id_of(&run(&mut s, "guide.add", json!({"page": 1, "orientation": "vertical", "at": 3.0})));
    assert!(refused(&mut s, id, json!({"double_click": "macro"})).contains("double_click"));
    assert!(refused(&mut s, id, json!({"double_click": "page"})).contains("goto_page"));
    assert!(refused(&mut s, id, json!({"double_click": "page", "goto_page": "Nowhere"})).contains("Nowhere"));
    assert!(refused(&mut s, id, json!({"double_click": "help"})).contains("help_text"));
    assert!(refused(&mut s, id, json!({"goto_page": "Page-1"})).contains("double_click"));
    assert!(refused(&mut s, guide, json!({"double_click": "text"})).contains("guide"));
}

#[test]
fn a_double_click_does_what_the_cell_says() {
    let mut s = blank_session();
    let id = box_at(&mut s, 2.0, 2.0);
    let does = |s: &Session| format!("{:?}", on_double_click(doc(s), 1, id));
    for (formula, want) in [
        (None, "Nothing"),
        (Some("0"), "Nothing"),
        (Some("DEFAULTEVENT()"), "EditText"),
        (Some(r#"OPENPAGE("Page-2")"#), "Page { name: \"Page-2\", new_window: true }"),
        (Some("OPENSHEETWIN()"), "OpenSheet"),
        (Some(r#"HELP("topic")"#), "Help"),
        (Some(r#"GOTOPAGE("Page-2")"#), "Page { name: \"Page-2\", new_window: false }"),
        (Some(r#"HYPERLINK("","Page-2","",TRUE)"#), "Page { name: \"Page-2\", new_window: true }"),
        (Some("OPENTEXTWIN()"), "EditText"),
        (Some("SETF(GETREF(User.a),1)"), "EditText"),
        (Some(r#"CALLTHIS("Brivo")"#), "EditText"),
    ] {
        event(&mut s, id, formula);
        assert_eq!(does(&s), want, "{formula:?}");
    }
}

#[test]
fn the_choices_are_read_back_from_all_three_file_types() {
    for extension in ["diacraft", "vsdx", "odg"] {
        let dir = Dir::new();
        let mut s = blank_session();
        let ids: Vec<u32> = (0..5).map(|i| box_at(&mut s, 1.0 + f64::from(i), 2.0)).collect();
        run(&mut s, "page.add", json!({}));
        let choices = [
            json!({"double_click": "nothing"}),
            json!({"double_click": "text"}),
            json!({"double_click": "sheet"}),
            json!({"double_click": "help", "help_text": "a \"b\""}),
            json!({"double_click": "page", "goto_page": "Page-2", "new_window": true}),
        ];
        for (id, choice) in ids.iter().zip(choices.iter()) {
            set(&mut s, *id, choice.clone());
        }
        let path = dir.path(&format!("double.{extension}"));
        run(&mut s, "file.save_as", json!({ "path": path }));
        let mut again = Session::isolated();
        run(&mut again, "file.open", json!({ "path": path }));
        let page = doc(&again).pages.get(0).expect("the page");
        let mut shapes: Vec<(f64, u32)> = page
            .shapes
            .iter()
            .map(|shape| (shape.sheet.cell("PinX").and_then(|c| c.value.as_ref()).and_then(|v| v.number()).unwrap_or(0.0), shape.id))
            .collect();
        shapes.sort_by(|a, b| a.0.total_cmp(&b.0));
        for ((_, id), choice) in shapes.iter().zip(choices.iter()) {
            let got = read(&mut again, *id);
            for (key, value) in choice.as_object().expect("a map") {
                assert_eq!(&got[key], value, "{extension}: {choice} {key}");
            }
            if choice["double_click"] == "nothing" {
                assert_eq!(held(doc(&again), *id), Some((None, Some("0".to_owned()))), "{extension}: the plain 0 as it was");
            }
        }
    }
}
