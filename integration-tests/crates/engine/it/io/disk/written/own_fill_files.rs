//! **The file says of a shape with a color of its own that it has no gradient** (`docs/commands/format.md`), so that a theme chosen in the program that opens the file does not paint over the color: a drawing of
//! an older DiaCraft and one read from another format hold the color alone. The drawing in the window is not changed, and a save with no edit writes the file as it was.

use diacraft_container::zip::{Archive, ArchiveWriter, Method};
use diacraft_container::{Limits, Work};
use diacraft_doc::{Cell, CellAddr, Document, Owner, SheetRef, Value as Held};
use diacraft_engine::Session;
use diacraft_engine::formatting::look_of;
use diacraft_engine::theme::theme_style_id;
use diacraft_testkit::package::{PageSpec, VsdxBuilder, cell, cell_f, shape_with};
use serde_json::{Value, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::formatting::shape_cells::own_fill::{SWITCH, gradients, own, rectangle};
use crate::io::formats::drawiofile::drawio_library::{self, file_of};
use crate::run;
use crate::support::native_common::{Dir, opened, pinned};
use crate::theme::colours::theme_words_file::as_another_program_reads;

fn paint(s: &mut Session, page: u32, id: u32, formula: &str) {
    run(s, "sheet.set_cell", json!({ "page": page, "id": id, "cell": "FillForegnd", "formula": formula }));
}

fn saved(answer: Value) {
    assert_eq!(answer["checked"]["classes"], json!([]), "{answer}");
}

fn save_as(s: &mut Session, dir: &Dir, name: &str) {
    saved(run(s, "file.save_as", json!({ "path": dir.path(name) })));
}

fn move_shape(s: &mut Session, page: u32, id: u32) {
    run(s, "shape.move", json!({ "page": page, "ids": [id], "dx": 0.5, "dy": 0.25 }));
}

/// The switch of shape `id` on page `page`, itself.
fn switch(d: &Document, page: u32, id: u32) -> Option<String> {
    let at = d.find_shape(Owner::Page(page), id).unwrap_or_else(|| panic!("no shape {id} on page {page}"));
    d.shape(&at).unwrap().sheet.cell(SWITCH).map(|cell| cell.value.as_ref().unwrap().text().to_owned())
}

fn parts(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    let mut archive = Archive::read(bytes, &Limits::default()).unwrap();
    let names: Vec<String> = archive.entries().iter().map(|entry| entry.name.clone()).collect();
    names.into_iter().enumerate().map(|(at, name)| (name, archive.inflate(at, &mut Work::default()).unwrap())).collect()
}

/// The file `bytes` without the switches that DiaCraft writes today.
fn as_before(bytes: &[u8]) -> Vec<u8> {
    let mut writer = ArchiveWriter::new();
    for (name, data) in parts(bytes) {
        let data = match String::from_utf8(data) {
            Ok(text) => text.replace("<Cell N=\"FillGradientEnabled\" V=\"0\"/>", "").into_bytes(),
            Err(kept) => kept.into_bytes(),
        };
        writer.add(&name, &data, Method::Deflated).unwrap();
    }
    writer.finish().unwrap()
}

fn part(bytes: &[u8], end: &str) -> Vec<u8> {
    parts(bytes).into_iter().find(|(name, _)| name.ends_with(end)).unwrap().1
}

#[test]
fn a_new_file_says_the_switch_of_an_own_color_and_the_window_does_not() {
    let dir = Dir::new();
    let mut s = pinned();
    let [painted, by_a_formula, plain] = [1.0, 4.0, 7.0].map(|x| rectangle(&mut s, x));
    paint(&mut s, 1, painted, "RGB(255,0,0)");
    paint(&mut s, 1, by_a_formula, "TINT(THEMEVAL(\"AccentColor2\"),20)");
    let held = s.document().cloned();
    save_as(&mut s, &dir, "a.vsdx");
    assert!(s.document().cloned().unwrap().pages == held.unwrap().pages, "the drawing in the window");
    let read = opened(&dir.path("a.vsdx"));
    assert_eq!([painted, by_a_formula, plain].map(|id| switch(doc(&read), 1, id)), [Some("0".to_owned()), None, None]);
    // The save after it, with no edit and with one of another shape.
    let bytes = dir.read("a.vsdx");
    saved(run(&mut s, "file.save", json!({})));
    assert!(dir.read("a.vsdx") == bytes, "a save with no edit");
    move_shape(&mut s, 1, plain);
    saved(run(&mut s, "file.save", json!({})));
    let read = opened(&dir.path("a.vsdx"));
    assert_eq!([painted, by_a_formula, plain].map(|id| switch(doc(&read), 1, id)), [Some("0".to_owned()), None, None]);
    assert_eq!(own(doc(&s), painted, SWITCH), None);
}

/// A theme of another program lays its gradient over the color, and so it does in the file. A gradient that a person gave stays under every theme.
#[test]
fn a_shape_that_shows_a_gradient_keeps_it_in_the_file() {
    let dir = Dir::new();
    let mut s = pinned();
    let [of_the_theme, of_its_own] = [1.0, 4.0].map(|x| rectangle(&mut s, x));
    let stops = json!([{ "position": 0, "color": "#00FF00" }, { "position": 1, "color": "#0000FF" }]);
    run(&mut s, "shape.gradient", json!({ "ids": [of_its_own], "stops": stops }));
    run(&mut s, "theme.apply", gradients());
    paint(&mut s, 1, of_the_theme, "RGB(255,0,0)");
    save_as(&mut s, &dir, "ours.vsdx");
    let read = opened(&dir.path("ours.vsdx"));
    assert_eq!([of_the_theme, of_its_own].map(|id| switch(doc(&read), 1, id)), [Some("0".to_owned()), Some("1".to_owned())]);
    assert_eq!(own(doc(&s), of_the_theme, SWITCH), None);

    let another = as_another_program_reads(doc(&s));
    s.edit("the theme of another program", |d| {
        *d = another;
        Ok(())
    })
    .unwrap();
    save_as(&mut s, &dir, "another.vsdx");
    let read = opened(&dir.path("another.vsdx"));
    assert_eq!([of_the_theme, of_its_own].map(|id| switch(doc(&read), 1, id)), [None, Some("1".to_owned())]);
}

/// A switch that a Quick Style gave back to the theme says nothing of the color that came after it, as an older DiaCraft left the two.
#[test]
fn a_switch_that_is_the_theme_s_is_off_in_the_file_beside_a_fixed_color() {
    let dir = Dir::new();
    let mut s = pinned();
    let [painted, styled] = [1.0, 4.0].map(|x| rectangle(&mut s, x));
    run(&mut s, "theme.apply", json!({ "theme": "tidepool", "variant": 0 }));
    for id in [painted, styled] {
        run(&mut s, "sheet.set_cell", json!({ "page": 1, "id": id, "cell": SWITCH, "formula": "THEMEVAL()" }));
    }
    paint(&mut s, 1, painted, "RGB(255,0,0)");
    run(&mut s, "theme.apply", gradients());
    let held = [painted, styled].map(|id| own(doc(&s), id, SWITCH));
    save_as(&mut s, &dir, "given.vsdx");
    assert_eq!([painted, styled].map(|id| own(doc(&s), id, SWITCH)), held, "the drawing in the window");
    let read = opened(&dir.path("given.vsdx"));
    assert_eq!(switch(doc(&read), 1, painted).as_deref(), Some("0"));
    assert_ne!(switch(doc(&read), 1, styled).as_deref(), Some("0"));
    let bytes = dir.read("given.vsdx");
    saved(run(&mut s, "file.save", json!({})));
    assert!(dir.read("given.vsdx") == bytes, "a save with no edit");
}

/// The first shape of the master numbered `id`.
fn master_switch(d: &Document, id: u32) -> Option<String> {
    let master = d.master(id).unwrap_or_else(|| panic!("no master {id}"));
    master.shapes.get(0).unwrap().sheet.cell(SWITCH).map(|cell| cell.value.as_ref().unwrap().text().to_owned())
}

/// The icons of the masters that the file holds, in their order, as the text of the file.
fn icons(bytes: &[u8]) -> Vec<String> {
    let text = String::from_utf8(part(bytes, "/masters.xml")).unwrap();
    text.split("<Icon>").skip(1).map(|rest| rest.split("</Icon>").next().unwrap().to_owned()).collect()
}

/// A master of a file without the switch, whose icon is none that DiaCraft draws of it: it keeps the icon through every save, though the file holds the switch from the first edit on and the drawing does not.
/// Once its shape has another color the icon is drawn.
#[test]
fn a_master_keeps_the_icon_of_its_file_beside_a_switch_that_a_save_gave() {
    let dir = Dir::new();
    let mut s = pinned();
    let first = entity(&mut s, 2.0);
    run(&mut s, "shape.drop", json!({ "stencil": "yourdon-coad", "master": "Data Process", "page": 1, "x": 5.0, "y": 3.0 }));
    save_as(&mut s, &dir, "entities.vsdx");
    let bytes = as_before(&dir.read("entities.vsdx"));
    let drawn = icons(&bytes);
    assert!(drawn.len() == 2 && drawn[0] != drawn[1], "{} icons", drawn.len());
    let mut writer = ArchiveWriter::new();
    for (name, data) in parts(&bytes) {
        let is_the_list = name.ends_with("/masters.xml");
        let data = if is_the_list { String::from_utf8(data).unwrap().replace(&drawn[0], &drawn[1]).into_bytes() } else { data };
        writer.add(&name, &data, Method::Deflated).unwrap();
    }
    let mut read = opened(&dir.write("theirs.vsdx", &writer.finish().unwrap()));
    let given = vec![drawn[1].clone(), drawn[1].clone()];
    for save in 0..3 {
        move_shape(&mut read, 1, first);
        saved(run(&mut read, "file.save", json!({})));
        let master = master_of(doc(&read), first);
        assert_eq!((master_switch(doc(&read), master), master_switch(doc(&opened(&dir.path("theirs.vsdx"))), master)), (None, Some("0".to_owned())));
        assert!(icons(&dir.read("theirs.vsdx")) == given, "save {save}");
    }
    let master = master_of(doc(&read), first);
    read.edit("another color", |d| {
        let at = d.find_shape(Owner::Master(master), d.master(master).unwrap().shapes.get(0).unwrap().id).unwrap();
        let blue = Cell::with_formula("RGB(0,0,255)", Some(Held::from_text("#0000ff")));
        d.counted_mut(&SheetRef::Shape(at)).unwrap().set_cell(&CellAddr::direct("FillForegnd"), blue).unwrap();
        Ok(())
    })
    .unwrap();
    saved(run(&mut read, "file.save", json!({})));
    let now = icons(&dir.read("theirs.vsdx"));
    assert!(now[0] != given[0] && now[1] == given[1], "the icon of the master that changed");
}

/// A shape of a master that has a color of its own.
fn entity(s: &mut Session, x: f64) -> u32 {
    id_of(&run(s, "shape.drop", json!({ "stencil": "yourdon-coad", "master": "External Entity", "page": 1, "x": x, "y": 3.0 })))
}

fn master_of(d: &Document, id: u32) -> u32 {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().master.unwrap()
}

/// The masters hold the switch and their instances take it from there. An instance whose own color is the theme's goes on following the theme.
#[test]
fn the_masters_of_a_file_say_the_switch_for_their_instances() {
    let dir = Dir::new();
    let mut s = pinned();
    let [plain, painted, themed] = [1.0, 4.0, 7.0].map(|x| entity(&mut s, x));
    paint(&mut s, 1, painted, "RGB(255,0,0)");
    run(&mut s, "theme.apply", gradients());
    paint(&mut s, 1, themed, "THEMEVAL()");
    let gradient = |d: &Document, id: u32| look_of(d, 1, &[id]).unwrap().remove(0).fx.gradient.is_some();
    let shown = |d: &Document| [plain, painted, themed].map(|id| gradient(d, id));
    assert_eq!(shown(doc(&s)), [false, false, true]);
    let master = master_of(doc(&s), plain);
    let held = s.document().cloned().unwrap();
    save_as(&mut s, &dir, "entities.vsdx");
    assert!(doc(&s).pages == held.pages && master_switch(doc(&s), master).is_none(), "the drawing in the window");
    let read = opened(&dir.path("entities.vsdx"));
    let d = doc(&read);
    assert_eq!(master_switch(d, master).as_deref(), Some("0"));
    assert_eq!([plain, painted, themed].map(|id| switch(d, 1, id)), [None, None, Some("Themed".to_owned())]);
    assert_eq!(shown(d), [false, false, true], "the file reads as the drawing");
    assert_eq!(shown(&as_another_program_reads(d)), [false, false, true], "by the lists of the theme alone");
    // A save with no edit, and one more shape from the stencil: it takes the master that is there.
    let bytes = dir.read("entities.vsdx");
    saved(run(&mut s, "file.save", json!({})));
    assert!(dir.read("entities.vsdx") == bytes, "a save with no edit");
    for (what, session) in [("the drawing", &mut s), ("the file read again", &mut opened(&dir.path("entities.vsdx")))] {
        let answer = run(session, "drawing.compare", json!({ "other": dir.path("entities.vsdx") }));
        assert_eq!(answer["same"], true, "{what}: with the file {answer:#}");
        let more = entity(session, 5.0);
        assert_eq!(master_of(doc(session), more), master, "{what}: the same master");
    }
}

/// A comparison takes a switch that a save gave as no change, whichever of the two drawings holds it. Another color beside it is told.
#[test]
fn a_comparison_tells_no_switch_that_a_save_gave() {
    let dir = Dir::new();
    let mut s = pinned();
    let painted = rectangle(&mut s, 1.0);
    paint(&mut s, 1, painted, "RGB(255,0,0)");
    run(&mut s, "theme.apply", gradients());
    save_as(&mut s, &dir, "a.vsdx");
    let mut read = opened(&dir.path("a.vsdx"));
    assert_eq!(switch(doc(&read), 1, painted).as_deref(), Some("0"));
    run(&mut s, "file.save_as", json!({ "path": dir.path("b.diacraft") }));
    let same = |s: &mut Session, name: &str| run(s, "drawing.compare", json!({ "other": dir.path(name) }))["same"].clone();
    assert_eq!([same(&mut s, "a.vsdx"), same(&mut read, "b.diacraft"), same(&mut read, "a.vsdx")], [json!(true), json!(true), json!(true)]);
    run(&mut s, "shape.format", json!({ "ids": [painted], "fill": "#0000FF" }));
    assert_eq!(same(&mut s, "a.vsdx"), json!(false), "another color");
}

/// A color from a style of a person's that stands on the style of the theme: each shape that has it from there says the switch, and the style says what it said.
#[test]
fn a_shape_with_the_color_of_a_style_says_the_switch_in_the_file() {
    let dir = Dir::new();
    let mut s = pinned();
    let [styled, plain] = [1.0, 4.0].map(|x| rectangle(&mut s, x));
    run(&mut s, "theme.apply", gradients());
    let theme = theme_style_id(doc(&s)).unwrap();
    let style = id_of(&run(&mut s, "style.add", json!({ "name": "Own", "based_on": theme })));
    run(&mut s, "sheet.set_cell", json!({ "style": style, "cell": "FillForegnd", "formula": "RGB(255,0,0)" }));
    run(&mut s, "style.apply", json!({ "id": style, "ids": [styled], "page": 1 }));
    save_as(&mut s, &dir, "styled.vsdx");
    let read = opened(&dir.path("styled.vsdx"));
    assert_eq!([styled, plain].map(|id| switch(doc(&read), 1, id)), [Some("0".to_owned()), None]);
    assert!(doc(&read).styles.iter().filter(|style| style.name.as_deref() == Some("Own")).all(|style| style.sheet.cell(SWITCH).is_none()));
    assert_eq!(own(doc(&s), styled, SWITCH), None);
}

/// The members of a master that take the color of their group: where a person gives a group of the page a color of the theme, its members go on following the theme, in the file too.
#[test]
fn a_member_goes_by_the_color_of_its_own_group_in_the_file() {
    let dir = Dir::new();
    let mut s = pinned();
    let [plain, themed] = [2.0, 5.0]
        .map(|x| id_of(&run(&mut s, "shape.drop", json!({ "stencil": "cloud-compute", "master": "GPU instance", "page": 1, "x": x, "y": 3.0 }))));
    run(&mut s, "theme.apply", gradients());
    paint(&mut s, 1, themed, "THEMEVAL()");
    let members = |d: &Document, id: u32| -> Vec<(bool, Option<String>)> {
        let group = d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap();
        group.children.iter().map(|member| (look_of(d, 1, &[member.id]).unwrap().remove(0).fx.gradient.is_some(), switch(d, 1, member.id))).collect()
    };
    let shown = |d: &Document| [plain, themed].map(|id| members(d, id).into_iter().map(|(gradient, _)| gradient).collect::<Vec<_>>());
    let here = shown(doc(&s));
    assert!(here[0].iter().filter(|gradient| **gradient).count() < here[1].iter().filter(|gradient| **gradient).count(), "{here:?}");
    save_as(&mut s, &dir, "icons.vsdx");
    let read = opened(&dir.path("icons.vsdx"));
    assert_eq!(shown(doc(&read)), here, "the file reads as the drawing");
    assert_eq!(shown(&as_another_program_reads(doc(&read))), here, "by the lists of the theme alone");
    assert!(members(doc(&read), themed).iter().any(|(gradient, held)| *gradient && held.as_deref() == Some("Themed")));
}

/// In a drawing with the theme of another program a master keeps its gradient there and here.
#[test]
fn the_masters_of_a_drawing_with_the_theme_of_another_program_are_left_alone() {
    let dir = Dir::new();
    let mut s = pinned();
    let id = entity(&mut s, 2.0);
    run(&mut s, "theme.apply", gradients());
    let another = as_another_program_reads(doc(&s));
    s.edit("the theme of another program", |d| {
        *d = another;
        Ok(())
    })
    .unwrap();
    save_as(&mut s, &dir, "another.vsdx");
    let read = opened(&dir.path("another.vsdx"));
    let master = master_of(doc(&read), id);
    assert_eq!((master_switch(doc(&read), master), switch(doc(&read), 1, id)), (None, None));
    let mut read = read;
    let more = entity(&mut read, 5.0);
    assert_eq!(master_of(doc(&read), more), master, "one more takes the master that is there");
}

#[test]
fn an_older_file_of_ours_gets_the_switch_with_the_first_edit_that_is_saved() {
    let dir = Dir::new();
    let mut s = pinned();
    let [first, second] = [1.0, 4.0].map(|x| rectangle(&mut s, x));
    let page = u32::try_from(run(&mut s, "page.add", json!({}))["id"].as_u64().unwrap()).unwrap();
    let there = u32::try_from(
        run(&mut s, "shape.draw", json!({ "page": page, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.0]] }))["id"].as_u64().unwrap(),
    )
    .unwrap();
    for (page, id) in [(1, first), (page, there)] {
        paint(&mut s, page, id, "RGB(255,0,0)");
    }
    save_as(&mut s, &dir, "new.vsdx");
    let old = as_before(&dir.read("new.vsdx"));
    let mut read = opened(&dir.write("old.vsdx", &old));
    assert_eq!(switch(doc(&read), 1, first), None);
    saved(run(&mut read, "file.save", json!({})));
    assert_eq!(part(&dir.read("old.vsdx"), "/page1.xml"), part(&old, "/page1.xml"), "a save with no edit");
    move_shape(&mut read, 1, second);
    saved(run(&mut read, "file.save", json!({})));
    let of_the_file = opened(&dir.path("old.vsdx"));
    let d = doc(&of_the_file);
    assert_eq!((switch(d, 1, first), switch(d, 1, second), switch(d, page, there)), (Some("0".to_owned()), None, Some("0".to_owned())));
    assert_eq!((switch(doc(&read), 1, first), switch(doc(&read), page, there)), (None, None), "the drawing in the window");
    let bytes = dir.read("old.vsdx");
    saved(run(&mut read, "file.save", json!({})));
    assert!(dir.read("old.vsdx") == bytes, "a save after it with no edit");
    // A color that is taken away takes its switch with it.
    paint(&mut read, 1, first, "THEMEVAL()");
    saved(run(&mut read, "file.save", json!({})));
    assert_eq!(switch(doc(&opened(&dir.path("old.vsdx"))), 1, first), None);
}

/// Another program's file: a shape that is edited gets the cell, one that is not stays as the file has it, and so does a page that nobody touched.
#[test]
fn a_file_of_another_program_is_given_the_switch_on_edited_shapes_alone() {
    let dir = Dir::new();
    let red = |id: u32| {
        let held: String = [("PinX", "2"), ("PinY", "2"), ("Width", "1"), ("Height", "1")].iter().map(|(name, value)| cell(name, value)).collect();
        shape_with(id, r#" Type="Shape""#, &(held + &cell_f("FillForegnd", "#ff0000", "RGB(255,0,0)")))
    };
    let pages = [(1, red(1) + &red(2)), (2, red(1))].map(|(id, shapes)| PageSpec::new(id, &format!("Page {id}")).shapes(&shapes));
    let file = pages.into_iter().fold(VsdxBuilder::new(), VsdxBuilder::page).build();
    let mut read = opened(&dir.write("foreign.vsdx", &file));
    move_shape(&mut read, 1, 1);
    saved(run(&mut read, "file.save", json!({})));
    let bytes = dir.read("foreign.vsdx");
    assert_eq!(part(&bytes, "/page2.xml"), part(&file, "/page2.xml"));
    let of_the_file = opened(&dir.path("foreign.vsdx"));
    let d = doc(&of_the_file);
    assert_eq!((switch(d, 1, 1), switch(d, 1, 2), switch(d, 2, 1)), (Some("0".to_owned()), None, None));
    assert_eq!(own(doc(&read), 1, SWITCH), None);
}

#[test]
fn a_drawing_of_another_format_keeps_its_colors_under_a_theme_here_and_there() {
    let shape = r##"<mxCell id="2" value="" style="rounded=0;html=1;fillColor=#ff0000;" vertex="1" parent="1"><mxGeometry x="40" y="40" width="120" height="60" as="geometry"/></mxCell>"##;
    let (mut s, dir, _) = drawio_library::opened("colors.drawio", &file_of(shape));
    let page = doc(&s).first_foreground_page().unwrap();
    let (page, id) = (page.id, page.shapes.get(0).unwrap().id);
    save_as(&mut s, &dir, "colors.vsdx");
    assert_eq!(switch(doc(&opened(&dir.path("colors.vsdx"))), page, id).as_deref(), Some("0"));
    run(&mut s, "theme.apply", gradients());
    assert_eq!(switch(doc(&s), page, id), None, "the theme writes nothing");
    let look = look_of(doc(&s), page, &[id]).unwrap().remove(0);
    assert!(look.fx.gradient.is_none() && look.fill.is_some_and(|fill| (fill.0, fill.1, fill.2) == (255, 0, 0)), "{:?}", look.fill);
}
