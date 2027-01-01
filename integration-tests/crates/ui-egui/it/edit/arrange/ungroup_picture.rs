//! Ungroup of a picture that holds shapes, through the window: the row is live for an EMF picture and the shapes it leaves are selected, a bitmap keeps it grey, an object of another program is a picture too, and a picture of a stencil asks
//! before its link to the master is broken. Every file is built in code.

use diacraft_engine::Session;
use diacraft_testkit::package::{DIR, MasterSpec, OD, PageSpec, Pkg, VsdxBuilder, shape_with};
use serde_json::json;

use crate::edit::text::editing::{edit_window, edit_window_on};
use crate::emf_build::{emf, i32s, r, u32s};
use crate::panes::panes::click_on;
use crate::support::{Rest, TempDir, Window, call, controlled, run_command};

/// A red rectangle with a pen round it, and a line beside it.
fn two_shapes() -> Vec<u8> {
    let red = [r(39, &u32s(&[1, 0, 0x0000_00FF, 0])), r(37, &u32s(&[1]))];
    let mut records = red.to_vec();
    records.extend([r(43, &i32s(&[10, 10, 50, 30])), r(27, &i32s(&[60, 10])), r(54, &i32s(&[60, 30]))]);
    emf(&records)
}

fn insert(w: &mut Window, dir: &TempDir, name: &str, bytes: &[u8]) -> u32 {
    let file = dir.file(name);
    std::fs::write(&file, bytes).unwrap();
    run_command(w, "window.insertPicture", json!({"path": file.to_str().unwrap()}));
    w.rest();
    w.state().selection()[0]
}

fn shape_ids(w: &Window) -> Vec<u32> {
    w.state().session().document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn selected(w: &Window) -> Vec<u32> {
    let mut ids = w.state().selection().to_vec();
    ids.sort_unstable();
    ids
}

#[test]
fn ungroup_of_an_emf_picture_is_live_and_selects_the_shapes_it_leaves() {
    let dir = TempDir::new("ungroup-emf");
    let mut w = edit_window([1280.0, 900.0]);
    let picture = insert(&mut w, &dir, "a.emf", &two_shapes());
    assert_eq!(w.state().command_enabled("arrange.ungroup"), Ok(()));
    let before = w.state().session().revision();
    click_on(&mut w, "ribbon.Home.ObjectsGroupMenu");
    click_on(&mut w, "menu.ObjectsUngroup");
    w.rest();
    assert!(!shape_ids(&w).contains(&picture), "the picture is gone");
    assert_eq!(shape_ids(&w).len(), 2);
    assert_eq!(selected(&w), shape_ids(&w), "the shapes are selected");
    assert_eq!(w.state().session().revision(), before + 1, "one command");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn ungroup_of_a_png_alone_stays_grey() {
    let dir = TempDir::new("ungroup-png");
    let mut w = edit_window([1280.0, 900.0]);
    insert(&mut w, &dir, "a.png", &diacraft_testkit::scenejson_media::png());
    assert_eq!(w.state().command_enabled("arrange.ungroup"), Err("no shape selected is a group or an SVG, EMF, WMF or StarView picture".to_owned()));
}

/// A page with a foreign shape of the kind `kind` (an object or ink of another program) that shows the EMF.
fn foreign(kind: &str) -> Vec<u8> {
    let cells = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="4"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1"/><Cell N="LocPinY" V="0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2"/><Cell N="ImgHeight" V="1"/>"#;
    let held = format!(r#"{cells}<ForeignData ForeignType="{kind}" ObjectType="2"><Rel r:id="rId1"/></ForeignData>"#);
    let page = PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#);
    let object = format!("{DIR}/embeddings/oleObject1.bin");
    let parts = Pkg::new()
        .part(&object, "application/vnd.openxmlformats-officedocument.oleObject", [7u8; 16])
        .part(&format!("{DIR}/media/own.emf"), "image/x-emf", two_shapes())
        .rel(&object, "rId1", &format!("{OD}image"), "../media/own.emf");
    let page = page.shapes(&shape_with(1, r#" Type="Foreign""#, &held)).rel("rId1", &format!("{OD}oleObject"), "../embeddings/oleObject1.bin");
    VsdxBuilder::new().page(page).with(parts).build()
}

/// An object of another program that shows an EMF is taken apart with no question, and its shapes are selected. Ink keeps the row gray.
#[test]
fn ungroup_is_live_for_an_object_that_shows_an_emf_and_asks_nothing() {
    let dir = TempDir::new("ungroup-object");
    let mut w = opened(&dir, &foreign("Object"));
    assert_eq!(w.state().command_enabled("arrange.ungroup"), Ok(()));
    let before = w.state().session().revision();
    click_on(&mut w, "ribbon.Home.ObjectsGroupMenu");
    click_on(&mut w, "menu.ObjectsUngroup");
    w.rest();
    assert!(w.state().element("breakmaster.ok").is_none(), "no question");
    assert!(!shape_ids(&w).contains(&1), "the object is gone");
    assert_eq!((shape_ids(&w).len(), selected(&w)), (2, shape_ids(&w)));
    assert_eq!(w.state().session().revision(), before + 1, "one command");
    assert_eq!(w.state().ui_panics(), 0);

    let dir = TempDir::new("ungroup-ink");
    let w = opened(&dir, &foreign("Ink"));
    assert!(w.state().command_enabled("arrange.ungroup").is_err(), "ink stays");
}

/// A page with an EMF picture that a stencil's master holds.
fn picture_of_a_master() -> Vec<u8> {
    let picture = r#" Type="Foreign""#;
    let cells = r#"<Cell N="PinX" V="3"/><Cell N="PinY" V="4"/><Cell N="Width" V="2"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="1" F="Width*0.5"/><Cell N="LocPinY" V="0.5" F="Height*0.5"/><Cell N="ImgOffsetX" V="0"/><Cell N="ImgOffsetY" V="0"/><Cell N="ImgWidth" V="2" F="Width*1"/><Cell N="ImgHeight" V="1" F="Height*1"/>"#;
    let held = format!(r#"{cells}<ForeignData ForeignType="EnhMetaFile"><Rel r:id="rId1"/></ForeignData>"#);
    let master = shape_with(5, picture, &held);
    let instance = shape_with(1, r#" Type="Foreign" Master="1""#, cells);
    let media = Pkg::new().part(&format!("{DIR}/media/own.emf"), "image/x-emf", two_shapes());
    VsdxBuilder::new()
        .master(MasterSpec::new(1, "Metafile").shapes(&master).rel("rId1", &format!("{OD}image"), "../media/own.emf"))
        .page(PageSpec::new(1, "P").sheet(r#"<Cell N="PageWidth" V="11"/><Cell N="PageHeight" V="8.5"/>"#).shapes(&instance))
        .with(media)
        .build()
}

fn opened(dir: &TempDir, bytes: &[u8]) -> Window {
    let file = dir.file("picture.vsdx");
    std::fs::write(&file, bytes).unwrap();
    let mut session = Session::isolated();
    session.execute("file.open", &json!({"path": file.to_str().unwrap()})).unwrap();
    let mut w = edit_window_on(session, [1280.0, 900.0]);
    w.state_mut().select(&[1]);
    w.rest();
    w
}

#[test]
fn ungroup_of_a_picture_of_a_stencil_asks_before_the_link_is_broken() {
    let dir = TempDir::new("ungroup-master");
    let mut w = opened(&dir, &picture_of_a_master());
    assert_eq!(w.state().command_enabled("arrange.ungroup"), Ok(()));
    let before = w.state().session().revision();
    click_on(&mut w, "ribbon.Home.ObjectsGroupMenu");
    click_on(&mut w, "menu.ObjectsUngroup");
    w.rest();
    assert!(w.state().element("breakmaster.ok").is_some(), "the question");
    assert_eq!(w.state().session().revision(), before, "nothing is done yet");
    click_on(&mut w, "breakmaster.cancel");
    w.rest();
    assert_eq!((shape_ids(&w), w.state().session().revision()), (vec![1], before));
    click_on(&mut w, "ribbon.Home.ObjectsGroupMenu");
    click_on(&mut w, "menu.ObjectsUngroup");
    click_on(&mut w, "breakmaster.ok");
    w.rest();
    assert!(!shape_ids(&w).contains(&1), "the picture is gone");
    assert_eq!(shape_ids(&w).len(), 2);
    assert_eq!(selected(&w), shape_ids(&w));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn a_program_ungroups_a_picture_of_a_stencil_with_break_master_and_is_never_asked() {
    let dir = TempDir::new("ungroup-master-program");
    let file = dir.file("picture.vsdx");
    std::fs::write(&file, picture_of_a_master()).unwrap();
    // The person opens the drawing, and the program asks over the control channel.
    let (mut w, tx) = controlled();
    run_command(&mut w, "file.open", json!({"path": file.to_str().unwrap()}));
    w.state_mut().select(&[1]);
    w.rest();
    let refused = call(&mut w, &tx, "engine.execute", json!({"command": "arrange.ungroup"})).unwrap_err();
    assert!(refused.contains("break_master"), "{refused}");
    w.rest();
    assert!(w.state().element("breakmaster.ok").is_none(), "no question for a program");
    assert_eq!(shape_ids(&w), [1], "nothing is done");
    call(&mut w, &tx, "engine.execute", json!({"command": "arrange.ungroup", "params": {"break_master": true}})).unwrap();
    w.rest();
    assert_eq!(shape_ids(&w).len(), 2);
    assert_eq!(selected(&w), shape_ids(&w));
}
