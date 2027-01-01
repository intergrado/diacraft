//! **A line jump that a line of an `.odg` gets is drawn when the file is opened again** (`docs/commands/file.md`). A connector's path has no place for a jump,
//! so the save keeps the path that the file has and says so, and the rows with the jump ride in DiaCraft's data beside it. They are stamped with that path: once another program writes another, they
//! are left out.
//!
//! The page here: box A on the left and box B on the right with the line `L` between them, boxes C above and D below it, and an upright line `U` that stands apart, glued to nothing.

use diacraft_doc::{Document, Shape};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, VsdxBuilder};
use serde_json::{Value, json};

use crate::io::formats::odgfile::odg_file::{assert_saves_again_as_no_edit, save_loose};
use crate::io::formats::odgfile::odg_from_vsdx::{cells, lines, page, root_style, shape};
use crate::io::formats::odgfile::odg_page_drawn::{bows, drawn, drawn_again};
use crate::io::formats::odgfile::odg_untouched_routes::connector_named;
use crate::run;
use crate::support::odg_build::{DRAWING, Dir, Drawing, content_of, open_bytes_in, open_drawing, package, part_bytes, part_names, rect};

macro_rules! a_law_for {
    ($($name:ident: $more:expr, $ends:expr;)*) => {$(
        #[test]
        fn $name() {
            law(&$more, $ends);
        }
    )*};
}

a_law_for! {
    a_standard_connector: format!("{GLUED} {LEVEL}"), BETWEEN;
    a_standard_connector_with_no_path: GLUED, BETWEEN;
    a_straight_connector: format!(r#"draw:type="line" {GLUED} {LEVEL}"#), BETWEEN;
    a_straight_connector_with_no_path: format!(r#"draw:type="line" {GLUED}"#), BETWEEN;
    a_line_glued_to_nothing: format!(r#"draw:type="line" {LEVEL}"#), BETWEEN;
    a_line_that_is_not_quite_level: r#"svg:d="M4000 10000l9000-3" svg:viewBox="0 0 9001 4""#, (4.0, 10.0, 13.0, 9.997);
    a_connector_with_corners: r#"svg:d="M4000 10000h2000v3000h7000" svg:viewBox="0 0 9001 3001""#, (4.0, 10.0, 13.0, 13.0);
    a_connector_of_the_kind_lines: format!(r#"draw:type="lines" {GLUED} svg:d="M4000 10000h500 8000 500" svg:viewBox="0 0 9001 1""#), BETWEEN;
}

/// The glue from the right side of A to the left side of B.
const GLUED: &str = r#"draw:start-shape="a" draw:start-glue-point="1" draw:end-shape="b" draw:end-glue-point="3""#;
const LEVEL: &str = r#"svg:d="M4000 10000h9000" svg:viewBox="0 0 9001 1""#;

/// What a connector that DiaCraft made holds: its route has line jumps.
const ROUTED: &str = r#"<Section N="User"><Row N="DiaCraftRoute"><Cell N="Value" V="1"/></Row></Section>"#;

/// The outline of a box an inch wide and high.
const SQUARE: [(f64, f64); 5] = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];

/// What is done to a page where a new line crosses `L`, each followed by a save, and by the deletion of what was made.
const EDITS: [Edit; 11] = [
    ("nothing more", |_| ()),
    ("a line pasted", |s| pasted(s, "U", (4.4, 7.756))),
    ("the line pasted", |s| pasted(s, "L", (2.4, 2.4))),
    ("A moved", |s| moved(s, "A", (0.3, -0.4))),
    ("C moved off", |s| moved(s, "C", (3.0, 0.0))),
    ("larger jumps", |s| line_jumps(s, json!({ "code": 1, "factor_x": 1.5, "factor_y": 1.5 }))),
    ("gaps", |s| line_jumps(s, json!({ "code": 1, "style": 2 }))),
    ("the upright lines jump", |s| line_jumps(s, json!({ "code": 2 }))),
    ("no jumps", |s| line_jumps(s, json!({ "code": 0 }))),
    ("a theme", |s| drop(run(s, "theme.apply", json!({ "theme": "fernwood", "scope": "all" })))),
    ("A and B grouped", |s| {
        let ids = [id(s, "A"), id(s, "B")];
        run(s, "shape.group", json!({ "ids": ids }));
    }),
];

const BETWEEN: Place = (4.0, 10.0, 13.0, 10.0);

type Place = (f64, f64, f64, f64);

type Edit = (&'static str, fn(&mut Session));

fn boxes() -> String {
    let shape = |name: &str, id: &str, x: f64, y: f64| {
        rect(name, (x, y, 3.0, 2.0), "").replacen("<draw:custom-shape ", &format!("<draw:custom-shape draw:id=\"{id}\" xml:id=\"{id}\" "), 1)
    };
    [shape("A", "a", 1.0, 9.0), shape("B", "b", 13.0, 9.0), shape("C", "c", 7.0, 3.0), shape("D", "d", 7.0, 17.0)].concat()
}

/// A connector from one place of the page to another (centimetres), with the attributes `more`: its kind, its glue and its path.
fn line(name: &str, (x1, y1, x2, y2): Place, more: &str) -> String {
    format!(
        r#"<draw:connector draw:style-name="gr1" draw:layer="layout" draw:name="{name}" svg:x1="{x1}cm" svg:y1="{y1}cm" svg:x2="{x2}cm" svg:y2="{y2}cm" {more}/>"#
    )
}

/// The page with the line `l`, which is alone or a member of a group, and `U`.
fn with(l: &str, in_a_group: bool) -> Drawing {
    let upright = line("U", (5.0, 20.0, 5.0, 27.0), r#"draw:type="line" svg:d="M5000 20000v7000" svg:viewBox="0 0 1 7001""#);
    let l = if in_a_group { format!(r#"<draw:g draw:name="Group">{}{l}</draw:g>"#, rect("E", (16.0, 24.0, 2.0, 1.0), "")) } else { l.to_owned() };
    Drawing::jumping().page(&[boxes(), l, upright].concat())
}

fn level(more: &str) -> String {
    line("L", (4.0, 10.0, 13.0, 10.0), more)
}

/// The first shape called `name` on the first page, at any depth: a copy stands after the shape it was made of.
fn named<'a>(doc: &'a Document, name: &str) -> &'a Shape {
    let called = |shape: &&Shape| shape.name_u.as_deref() == Some(name) || shape.name.as_deref() == Some(name);
    let mut shapes =
        doc.pages.get(0).unwrap().shapes.iter().flat_map(|shape| std::iter::once(&**shape).chain(shape.children.iter().map(|member| &**member)));
    shapes.find(called).unwrap_or_else(|| panic!("no shape {name}"))
}

fn id(s: &Session, name: &str) -> u32 {
    named(s.document().unwrap(), name).id
}

/// Whether the route of the connector `name` has a line jump: a row past the first that is no straight leg.
fn jumps(s: &Session, name: &str) -> bool {
    let route = named(s.document().unwrap(), name).sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    route.rows.iter().skip(1).any(|row| row.row_type.as_deref() != Some("LineTo"))
}

/// The `ID`s of the lines on the page itself that stand in front of `last`, the last shape of the file: what the edits made.
fn made(s: &Session, last: &str) -> Vec<u32> {
    let last = id(s, last);
    let shapes = s.document().unwrap().pages.get(0).unwrap().shapes.iter().skip_while(|shape| shape.id != last).skip(1);
    shapes.filter(|shape| shape.sheet.cell("BeginX").is_some()).map(|shape| shape.id).collect()
}

/// A line from C down to D, which crosses `L`.
fn cross(s: &mut Session) {
    let (from, to) = (id(s, "C"), id(s, "D"));
    run(s, "connector.add", json!({ "from": { "id": from }, "to": { "id": to } }));
}

/// The start tag of the connector `name` in the file, without the name of its style.
fn tag(bytes: &[u8], name: &str) -> String {
    unstyled(connector_named(&content_of(bytes), name).split_once('>').unwrap().0)
}

/// An element without the name of its graphic style: the rows of a jump ride on the style, so a save that takes them out or puts them in gives the element another.
pub(crate) fn unstyled(element: &str) -> String {
    let (before, rest) = element.split_once("draw:style-name=\"").unwrap();
    [before, rest.split_once('"').unwrap().1].concat()
}

/// The file `bytes` with its content as `edit` makes it: what another program that wrote it would leave.
pub(crate) fn edited(bytes: &[u8], edit: impl Fn(&str) -> String) -> Vec<u8> {
    let parts = part_names(bytes).into_iter().filter(|name| name != "mimetype" && name != "META-INF/manifest.xml");
    let files = parts.map(|name| {
        let part = part_bytes(bytes, &name).unwrap();
        let part = if name == "content.xml" { edit(std::str::from_utf8(&part).unwrap()).into_bytes() } else { part };
        (name, part)
    });
    package(DRAWING, files.collect())
}

/// A line of the file that a new line crosses: the jump is there again, and so are the path of the file, its skew and the words of the save.
#[test]
fn a_line_that_a_new_line_crosses_keeps_its_jump() {
    let dir = Dir::new();
    let skewed = format!(r#"{GLUED} draw:line-skew="0.2cm" {LEVEL}"#);
    let mut s = open_drawing(&dir, &with(&level(&skewed), false));
    let was = tag(&dir.read("a.odg"), "L");
    cross(&mut s);
    assert!(jumps(&s, "L"), "the new line crosses L");
    let saved = save_loose(&mut s);
    assert_eq!(saved["warning_count"], 1, "{saved}");
    assert_eq!(saved["checked"]["classes"], json!([]), "the check of the save finds the drawing that was saved: {saved}");
    assert_eq!(tag(&dir.read("a.odg"), "L"), was, "the path of the file and its skew stay");
    assert_saves_again_as_no_edit(&dir, &mut s, "a.odg");
    let mut again = drawn_again(&mut s, &dir, "a line between two boxes");
    assert!(jumps(&again, "L"));
    assert_saves_again_as_no_edit(&dir, &mut again, "a.odg");
}

/// An edit of another shape leaves the element of the line and its data as they are, before the line has a jump and after.
#[test]
fn an_edit_of_another_shape_leaves_the_line_as_it_is() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &with(&level(&format!("{GLUED} {LEVEL}")), false));
    let element = |dir: &Dir| connector_named(&content_of(&dir.read("a.odg")), "L").split_once('>').unwrap().0.to_owned();
    let (first, u) = (element(&dir), id(&s, "U"));
    run(&mut s, "shape.set_text", json!({ "id": u, "text": "Words" }));
    save_loose(&mut s);
    assert_eq!(element(&dir), first);
    cross(&mut s);
    save_loose(&mut s);
    let with_a_jump = element(&dir);
    run(&mut s, "shape.set_text", json!({ "id": u, "text": "Others" }));
    save_loose(&mut s);
    assert_eq!(element(&dir), with_a_jump);
    drop(drawn_again(&mut s, &dir, "after the edits of U"));
}

/// The two ways a paste makes a jump: the line that is pasted crosses one of the file, and is crossed by one.
#[test]
fn a_paste_across_a_line_keeps_the_jump() {
    let dir = Dir::new();
    let path = r#"draw:type="line" svg:d="M4000 10000h9000" svg:viewBox="0 0 9001 1""#;
    let mut s = open_drawing(&dir, &with(&level(path), false));
    let u = id(&s, "U");
    run(&mut s, "edit.copy", json!({ "ids": [u] }));
    run(&mut s, "edit.paste", json!({ "x": 10.0 / 2.54, "y": 19.7 / 2.54 }));
    assert!(jumps(&s, "L"), "the pasted line crosses L");
    let mut s = drawn_again(&mut s, &dir, "a line pasted across a line of the file");
    assert!(jumps(&s, "L"));
    let l = id(&s, "L");
    run(&mut s, "edit.copy", json!({ "ids": [l] }));
    run(&mut s, "edit.paste", json!({ "x": 6.0 / 2.54, "y": 5.7 / 2.54 }));
    let page = drawn(&mut s, &dir);
    assert_eq!(bows(&page), 2, "the pasted line jumps U: {page:#?}");
    drop(drawn_again(&mut s, &dir, "a line of the file pasted across another"));
}

/// A member of a group, whose path the file has as well.
#[test]
fn a_member_of_a_group_keeps_its_jump() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &with(&level(&format!("{GLUED} {LEVEL}")), true));
    cross(&mut s);
    assert!(jumps(&s, "L"), "the new line crosses the member");
    let again = drawn_again(&mut s, &dir, "a line in a group");
    assert!(jumps(&again, "L"));
}

/// A group of a master with a box and a level connector that is glued to nothing, at the pin (4, 6), an upright connector beside it and a box.
fn of_a_master() -> Vec<u8> {
    let frame = |w: f64, h: f64| cells(&[("Width", w, ""), ("Height", h, ""), ("LocPinX", w / 2.0, "Width*0.5"), ("LocPinY", h / 2.0, "Height*0.5")]);
    let member_box = [cells(&[("PinX", 0.5, ""), ("PinY", 0.5, "")]), frame(1.0, 1.0), lines(&SQUARE)].concat();
    let ends = [
        ("PinX", 3.5, "(BeginX+EndX)/2"),
        ("PinY", 0.5, "(BeginY+EndY)/2"),
        ("BeginX", 1.0, ""),
        ("BeginY", 0.5, ""),
        ("EndX", 6.0, ""),
        ("EndY", 0.5, ""),
    ];
    let routed = [("Angle", 0.0, ""), ("ObjType", 2.0, ""), ("ShapeRouteStyle", 16.0, ""), ("ConLineRouteExt", 1.0, "")];
    let member_line = [cells(&ends), frame(5.0, 0.0), cells(&routed), ROUTED.to_owned(), lines(&[(0.0, 0.0), (5.0, 0.0)])].concat();
    let members =
        [shape(16, r#"Type="Shape" NameU="Box" Name="Box""#, &member_box), shape(17, r#"Type="Shape" NameU="L" Name="L""#, &member_line)].concat();
    let master = shape(
        15,
        r#"Type="Group" NameU="Pair" Name="Pair""#,
        &format!("{}{}<Shapes>{members}</Shapes>", cells(&[("PinX", 3.0, ""), ("PinY", 0.5, "")]), frame(6.0, 1.0)),
    );
    let member = |id: u32, name: &str, of: u32| format!(r#"<Shape ID="{id}" Type="Shape" NameU="{name}" Name="{name}" MasterShape="{of}"/>"#);
    let instance = format!(
        r#"<Shape ID="5" Type="Group" NameU="Pair" Name="Pair" Master="1">{}<Shapes>{}{}</Shapes></Shape>"#,
        cells(&[("PinX", 4.0, ""), ("PinY", 6.0, "")]),
        member(6, "Box", 16),
        member(7, "L", 17)
    );
    let down = [("PinX", 10.0, ""), ("PinY", 6.0, ""), ("BeginX", 10.0, ""), ("BeginY", 8.0, ""), ("EndX", 10.0, ""), ("EndY", 4.0, "")];
    let turned = [("Angle", -std::f64::consts::FRAC_PI_2, ""), ("ObjType", 2.0, ""), ("ShapeRouteStyle", 16.0, "")];
    let upright = [cells(&down), frame(4.0, 0.0), cells(&turned), ROUTED.to_owned(), lines(&[(0.0, 0.0), (4.0, 0.0)])].concat();
    let plain = [cells(&[("PinX", 10.0, ""), ("PinY", 2.0, "")]), frame(1.0, 1.0), lines(&SQUARE)].concat();
    let shapes =
        [instance, shape(8, r#"Type="Shape" NameU="U" Name="U""#, &upright), shape(9, r#"Type="Shape" NameU="D" Name="D""#, &plain)].concat();
    VsdxBuilder::new().styles(&root_style("")).master(MasterSpec::new(1, "Pair").shapes(&master)).page(page("", &shapes)).build()
}

/// A line in a group of a master, whose rows are the master's until it has a jump: in a drawing saved as an `.odg`, opened, and crossed.
#[test]
fn a_line_in_a_group_of_a_master_keeps_its_jump() {
    let dir = Dir::new();
    let mut first = Session::isolated();
    run(&mut first, "file.open", json!({ "path": dir.write("a.vsdx", &of_a_master()) }));
    run(&mut first, "file.save_as", json!({ "path": dir.path("a.odg") }));
    let mut s = open_bytes_in(&dir, "a.odg", &dir.read("a.odg"));
    assert!(named(s.document().unwrap(), "L").master_shape.is_some(), "the line is the master's");
    pasted(&mut s, "U", (4.0, 6.0));
    assert!(jumps(&s, "L"), "the pasted line crosses the member");
    let mut again = drawn_again(&mut s, &dir, "a line in a group of a master");
    assert!(jumps(&again, "L"));
    let new = made(&again, "D");
    run(&mut again, "shape.delete", json!({ "ids": new }));
    assert!(!jumps(&again, "L"));
    let last = drawn_again(&mut again, &dir, "the crossing line deleted");
    assert!(!jumps(&last, "L"));
}

/// The line that makes the jump is deleted, in the session that made it and in one that opened the file: the jump goes, and the path of the file and its skew stay. So it is for a member of a group.
#[test]
fn a_jump_that_goes_is_gone_when_the_file_is_opened_again() {
    for in_a_group in [false, true] {
        let dir = Dir::new();
        let mut s = open_drawing(&dir, &with(&level(&format!(r#"{GLUED} draw:line-skew="0.2cm" {LEVEL}"#)), in_a_group));
        let was = tag(&dir.read("a.odg"), "L");
        cross(&mut s);
        drop(drawn_again(&mut s, &dir, "crossed"));
        let mut opened = open_bytes_in(&dir, "b.odg", &dir.read("a.odg"));
        for (what, file, s) in [("in the same session", "a.odg", &mut s), ("after the file was opened again", "b.odg", &mut opened)] {
            let new = made(s, "U");
            run(s, "shape.delete", json!({ "ids": new }));
            assert!(!jumps(s, "L"), "{what}, in a group {in_a_group}");
            let again = drawn_again(s, &dir, what);
            assert!(!jumps(&again, "L"), "{what}, in a group {in_a_group}");
            assert_eq!(tag(&dir.read(file), "L"), was, "{what}, in a group {in_a_group}");
        }
    }
}

/// **Another program that routes the line anew writes another path**: the file draws that one, with no jump of a route that is gone, and nothing is said of the jump.
#[test]
fn a_path_that_another_program_wrote_has_no_jump_of_the_one_before() {
    let dir = Dir::new();
    let mut s = open_drawing(&dir, &with(&level(&format!("{GLUED} {LEVEL}")), false));
    cross(&mut s);
    save_loose(&mut s);
    let bytes = dir.read("a.odg");
    let other = edited(&bytes, |content| content.replacen(r#"svg:d="M4000 10000h9000""#, r#"svg:d="M4000 10000h2000v3000h5000v-3000h2000""#, 1));
    let opened = open_bytes_in(&dir, "b.odg", &other);
    assert!(!jumps(&opened, "L"));
    let route = named(opened.document().unwrap(), "L").sheet.sections.iter().find(|section| section.name.as_str() == "Geometry").unwrap();
    assert_eq!(route.rows.len(), 6, "the path of the other program");
    let (_, report) = diacraft_odg::read(&other, &diacraft_odg::Limits::default()).unwrap();
    assert_eq!(report.warning_counts.get("diacraft_stale"), None, "{:?}", report.warnings);
    // The same path moved as a whole, as with a page that another program made higher, is the same route.
    let shifted = edited(&bytes, |content| content.replacen("M4000 10000h9000", "M4000 10100h9000", 1));
    assert!(jumps(&open_bytes_in(&dir, "c.odg", &shifted), "L"));
}

/// The box that the line is glued to moves in the edit that makes the jump, so its ends are elsewhere: it is drawn between them, with the jump.
#[test]
fn a_line_whose_ends_move_with_the_jump_is_drawn_between_its_new_ends() {
    for more in [LEVEL, ""] {
        for in_a_group in [false, true] {
            let dir = Dir::new();
            let mut s = open_drawing(&dir, &with(&level(&format!("{GLUED} {more}")), in_a_group));
            cross(&mut s);
            for name in ["A", "B"] {
                let moved = id(&s, name);
                run(&mut s, "shape.move", json!({ "ids": [moved], "dx": 0.0, "dy": -0.6 }));
            }
            assert!(jumps(&s, "L"), "{more} {in_a_group}: L is level again, lower");
            let again = drawn_again(&mut s, &dir, &format!("path {more:?}, in a group {in_a_group}"));
            assert!(jumps(&again, "L"));
        }
    }
}

fn moved(s: &mut Session, name: &str, by: (f64, f64)) {
    let moved = id(s, name);
    run(s, "shape.move", json!({ "ids": [moved], "dx": by.0, "dy": by.1 }));
}

fn pasted(s: &mut Session, name: &str, at: (f64, f64)) {
    let copied = id(s, name);
    run(s, "edit.copy", json!({ "ids": [copied] }));
    run(s, "edit.paste", json!({ "x": at.0, "y": at.1 }));
}

fn line_jumps(s: &mut Session, params: Value) {
    run(s, "connector.line_jumps", params);
}

/// **The law**: whatever line the file has and whatever is done, the file opened again draws the page that the session draws. After a line that crosses `L`, after the edit, and after what was made is
/// deleted; in one session, and with the file opened again between the edits.
fn law(more: &str, ends: Place) {
    let mut with_a_jump = 0;
    for in_a_group in [false, true] {
        for (edit, done) in EDITS {
            for open_between in [false, true] {
                let what = |step: &str| format!("{more}, in a group {in_a_group}, {edit}, opened between {open_between}: {step}");
                let dir = Dir::new();
                let mut s = open_drawing(&dir, &with(&line("L", ends, more), in_a_group));
                cross(&mut s);
                with_a_jump += usize::from(jumps(&s, "L"));
                let again = drawn_again(&mut s, &dir, &what("crossed"));
                s = if open_between { again } else { s };
                done(&mut s);
                let again = drawn_again(&mut s, &dir, &what("edited"));
                s = if open_between { again } else { s };
                let new = made(&s, "U");
                run(&mut s, "shape.delete", json!({ "ids": new }));
                drop(drawn_again(&mut s, &dir, &what("deleted")));
            }
        }
    }
    assert!(with_a_jump >= EDITS.len() * 2, "{more}: {with_a_jump} pages where L has a jump");
}
