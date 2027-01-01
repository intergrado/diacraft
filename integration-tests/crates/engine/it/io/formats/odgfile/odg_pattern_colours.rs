//! An `.odg` holds a fill pattern as a picture of its tile in the colors of the shape that wears it: one picture for each pattern and pair of colors, with no clear part, the transparency of the whole
//! fill said beside it, and every color cell comes back as it was.

use std::collections::BTreeSet;
use std::io::Cursor;

use diacraft_doc::{FormulaSlot, Owner};
use diacraft_engine::Session;
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape};
use crate::run;
use crate::stencil::store::stencil_open::{Dir, ids};
use crate::support::odg_build::{Drawing, id_of, part_bytes, part_of, rect_on};

/// The pixels of a picture, straight (not premultiplied) RGBA, and its size.
pub(super) struct Picture {
    pub pixels: Vec<[u8; 4]>,
    width: usize,
    height: usize,
}

impl Picture {
    pub(super) fn middle(&self) -> [u8; 4] {
        self.pixels[(self.height / 2) * self.width + self.width / 2]
    }
}

/// A fill pattern master `Dots`: one black circle of 0.25 inch on a page of 8.5 by 11.
fn dots() -> MasterSpec {
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let circle = r##"<Cell N="PinX" V="4.25"/><Cell N="PinY" V="5.5"/><Cell N="Width" V="0.25"/><Cell N="Height" V="0.25"/><Cell N="LocPinX" V="0.125"/><Cell N="LocPinY" V="0.125"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#000000"/><Cell N="LinePattern" V="0"/><Section N="Geometry" IX="0"><Row T="Ellipse" IX="1"><Cell N="X" V="0.125"/><Cell N="Y" V="0.125"/><Cell N="A" V="0.25"/><Cell N="B" V="0.125"/><Cell N="C" V="0.125"/><Cell N="D" V="0.25"/></Row></Section>"##;
    let attrs = format!("{} PatternFlags=\"4\"", ids(301, 401));
    MasterSpec { sheet: Some(sheet.to_owned()), ..MasterSpec::new(1, "Dots").attrs(&attrs).shapes(&shape(5, circle)) }
}

/// [`dots`] with its circle white and a black line round it: the white fill stands for the first color of a shape, and the line for the second.
pub(super) fn dots_in_white_and_black() -> MasterSpec {
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let circle = r##"<Cell N="PinX" V="4.25"/><Cell N="PinY" V="5.5"/><Cell N="Width" V="0.25"/><Cell N="Height" V="0.25"/><Cell N="LocPinX" V="0.125"/><Cell N="LocPinY" V="0.125"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#FFFFFF"/><Cell N="LinePattern" V="1"/><Cell N="LineColor" V="#000000"/><Cell N="LineWeight" V="0.02"/><Section N="Geometry" IX="0"><Row T="Ellipse" IX="1"><Cell N="X" V="0.125"/><Cell N="Y" V="0.125"/><Cell N="A" V="0.25"/><Cell N="B" V="0.125"/><Cell N="C" V="0.125"/><Cell N="D" V="0.25"/></Row></Section>"##;
    let attrs = format!("{} PatternFlags=\"4\"", ids(301, 401));
    MasterSpec { sheet: Some(sheet.to_owned()), ..MasterSpec::new(1, "Dots").attrs(&attrs).shapes(&shape(5, circle)) }
}

/// A rectangle of 1 by 1 inch with its pin at `x`, that wears `Dots` in `first` and `second`, each with its transparency.
pub(super) fn wearing(id: u32, x: f64, colors: (&str, &str), transparencies: (f64, f64)) -> String {
    shape(id, &worn_frame(x, colors, transparencies))
}

/// The cells and the geometry of [`wearing`].
pub(super) fn worn_frame(x: f64, (first, second): (&str, &str), (first_trans, second_trans): (f64, f64)) -> String {
    let frame = format!(
        r##"<Cell N="PinX" V="{x}"/><Cell N="PinY" V="1"/><Cell N="Width" V="1"/><Cell N="Height" V="1"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="FillPattern" V="254" F="USE(&quot;Dots&quot;)"/><Cell N="FillForegnd" V="{first}"/><Cell N="FillForegndTrans" V="{first_trans}"/><Cell N="FillBkgnd" V="{second}"/><Cell N="FillBkgndTrans" V="{second_trans}"/><Cell N="LinePattern" V="0"/><Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="1"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="1"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="1"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"##
    );
    frame
}

/// Opens a `.vsdx` of `shapes` wearing `Dots`, and saves it as `case.odg`.
fn saved(dir: &Dir, shapes: &str) -> Session {
    saved_with(dir, dots(), shapes)
}

/// [`saved`] with `master` as `Dots`.
pub(super) fn saved_with(dir: &Dir, master: MasterSpec, shapes: &str) -> Session {
    let sheet = r#"<Cell N="PageWidth" V="8"/><Cell N="PageHeight" V="4"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let page = PageSpec { sheet: Some(sheet.to_owned()), ..PageSpec::new(1, "Page-1").shapes(shapes) };
    let bytes = VsdxBuilder::new().master(master).page(page).build();
    let opened = dir.write("case.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": opened}));
    run(&mut s, "file.save_as", json!({"path": dir.path("case.odg")}));
    s
}

pub(super) fn odg(dir: &Dir) -> Vec<u8> {
    std::fs::read(dir.path("case.odg")).expect("the saved .odg")
}

/// `rest` as far as the end of the tag it begins in: the data of the file in an attribute holds `>` of its own.
fn in_the_tag(rest: &str) -> &str {
    let mut quoted = false;
    let end = rest.char_indices().find(|&(_, c)| {
        quoted ^= c == '"';
        c == '>' && !quoted
    });
    &rest[..end.map_or(rest.len(), |(at, _)| at)]
}

/// Every graphic style of `content.xml` that fills with a picture.
pub(super) fn bitmap_styles(content: &str) -> Vec<String> {
    content
        .split("<style:graphic-properties")
        .skip(1)
        .map(|rest| in_the_tag(rest).to_owned())
        .filter(|props| props.contains("draw:fill=\"bitmap\""))
        .collect()
}

pub(super) fn attribute<'a>(text: &'a str, name: &str) -> Option<&'a str> {
    let start = text.find(&format!("{name}=\""))? + name.len() + 2;
    let end = start + text[start..].find('"')?;
    Some(&text[start..end])
}

/// The names of the fill images that the styles of the drawing fill with.
pub(super) fn images(bytes: &[u8]) -> BTreeSet<String> {
    let content = part_of(bytes, "content.xml");
    bitmap_styles(&content).iter().filter_map(|props| attribute(props, "draw:fill-image-name")).map(str::to_owned).collect()
}

/// The picture of the fill image `name` of the drawing.
pub(super) fn picture_pixels(bytes: &[u8], name: &str) -> Picture {
    let hash = name.strip_prefix("DiaCraft_20_tile_20_").expect("a tile of ours");
    let png = part_bytes(bytes, &format!("Pictures/DiaCraft_tile_{hash}.png")).expect("the picture is in the package");
    let mut reader = png::Decoder::new(Cursor::new(png.as_slice())).read_info().expect("a PNG");
    let mut pixels = vec![0; reader.output_buffer_size().expect("a size")];
    let info = reader.next_frame(&mut pixels).expect("its pixels");
    assert_eq!(info.color_type, png::ColorType::Rgba);
    let (width, height) = (info.width as usize, info.height as usize);
    let pixels = pixels.as_chunks::<4>().0.iter().take(width * height).copied().collect();
    Picture { pixels, width, height }
}

/// What the shape `id` of page 1 holds of the cells of its fill: the value of each, and the formula of the pattern.
pub(super) fn fill_cells(s: &Session, id: u32) -> (Vec<String>, Option<String>) {
    let d = doc(s);
    let shape = d.shape(&d.find_shape(Owner::Page(1), id).expect("the shape")).expect("the shape");
    let text = |name: &str| {
        let value = shape.sheet.cell(name).and_then(|c| c.value.as_ref()).map(|v| v.text().to_owned()).unwrap_or_default();
        value.parse::<f64>().map_or_else(|_| value.to_ascii_lowercase(), |n| format!("{n}"))
    };
    let names = ["FillPattern", "FillForegnd", "FillForegndTrans", "FillBkgnd", "FillBkgndTrans"];
    let formula = shape.sheet.cell("FillPattern").and_then(|c| match &c.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    });
    (names.iter().map(|name| text(name)).collect(), formula)
}

fn expect(s: &Session, id: u32, values: [&str; 4]) {
    let (cells, formula) = fill_cells(s, id);
    assert_eq!(cells, ["254", values[0], values[1], values[2], values[3]], "shape {id}");
    assert_eq!(formula.as_deref(), Some("USE(\"Dots\")"), "shape {id}");
}

#[test]
fn two_pairs_of_colors_give_two_pictures_and_every_cell_comes_back() {
    let dir = Dir::new();
    let shapes = [
        wearing(1, 0.5, ("#ffff00", "#0000ff"), (0.0, 0.0)),
        wearing(2, 2.0, ("#ff0000", "#00ff00"), (0.5, 0.25)),
        wearing(3, 3.5, ("#ffff00", "#0000ff"), (0.0, 0.0)),
    ]
    .concat();
    saved(&dir, &shapes);
    let bytes = odg(&dir);
    let names = images(&bytes);
    assert_eq!(names.len(), 2, "one for each pair: {names:?}");
    let seen: BTreeSet<[u8; 4]> = names.iter().map(|name| picture_pixels(&bytes, name).middle()).collect();
    // The circle is black in the pattern: the second color, the only one the marks are painted in, so its transparency is the fill's and is said beside the picture.
    assert_eq!(seen, BTreeSet::from([[0, 0, 255, 255], [0, 255, 0, 255]]));
    let content = part_of(&bytes, "content.xml");
    let said: BTreeSet<Option<String>> = bitmap_styles(&content).iter().map(|props| attribute(props, "draw:opacity").map(str::to_owned)).collect();
    assert_eq!(said, BTreeSet::from([None, Some("75%".to_owned())]));
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("case.odg")}));
    expect(&back, 1, ["#ffff00", "0", "#0000ff", "0"]);
    expect(&back, 2, ["#ff0000", "0.5", "#00ff00", "0.25"]);
    expect(&back, 3, ["#ffff00", "0", "#0000ff", "0"]);
    run(&mut back, "file.save", json!({}));
    assert!(odg(&dir) == bytes, "a second save with no edit writes the same bytes");
}

#[test]
fn three_shapes_of_one_pair_give_one_picture() {
    let dir = Dir::new();
    let shapes: String = [(1, 0.5), (2, 2.0), (3, 3.5)].map(|(id, x)| wearing(id, x, ("#ffff00", "#0000ff"), (0.0, 0.0))).concat();
    saved(&dir, &shapes);
    let bytes = odg(&dir);
    let names = images(&bytes);
    assert_eq!(names.len(), 1, "{names:?}");
    assert_eq!(part_of(&bytes, "styles.xml").matches("<draw:fill-image ").count(), 1);
}

#[test]
fn a_change_of_colors_in_an_opened_drawing_draws_a_new_picture() {
    let dir = Dir::new();
    saved(&dir, &wearing(1, 0.5, ("#ffff00", "#0000ff"), (0.0, 0.0)));
    let before = images(&odg(&dir));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("case.odg")}));
    run(&mut s, "shape.format", json!({"ids": [1], "fill_background": "#00FF00", "fill_transparency": 50}));
    run(&mut s, "file.save", json!({}));
    let bytes = odg(&dir);
    let now = images(&bytes);
    assert!(now.len() == 1 && now != before, "a picture of the new colors: {before:?} then {now:?}");
    assert_eq!(picture_pixels(&bytes, now.first().unwrap()).middle(), [0, 255, 0, 255]);
    // (The fill's transparency control sets the first color of a master's pattern alone, which no mark of `Dots` takes: the marks stay solid.)
    let content = part_of(&bytes, "content.xml");
    for props in bitmap_styles(&content) {
        assert_eq!(attribute(&props, "draw:opacity"), None, "the marks are solid: {props}");
    }
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("case.odg")}));
    let (cells, formula) = fill_cells(&back, 1);
    assert_eq!(cells[3], "#00ff00", "{cells:?}");
    assert_eq!(cells[2], "0.5", "{cells:?}");
    assert_eq!(formula.as_deref(), Some("USE(\"Dots\")"));
    // The second color seen through is that of the marks, and the fill says it beside the solid picture.
    run(&mut back, "sheet.set_cell", json!({"id": 1, "cell": "FillBkgndTrans", "formula": "0.5"}));
    run(&mut back, "file.save", json!({}));
    let bytes = odg(&dir);
    for props in bitmap_styles(&part_of(&bytes, "content.xml")) {
        assert_eq!(attribute(&props, "draw:opacity"), Some("50%"), "beside the solid picture: {props}");
    }
    let mut again = Session::isolated();
    run(&mut again, "file.open", json!({"path": dir.path("case.odg")}));
    assert_eq!(fill_cells(&again, 1).0[4], "0.5");
}

/// The picture's style states no opacity of its own, so a shape that leaves its pattern has to say its transparency by `draw:opacity` again.
#[test]
fn a_shape_that_leaves_its_pattern_says_its_transparency_again() {
    let dir = Dir::new();
    saved(&dir, &wearing(1, 0.5, ("#ffff00", "#0000ff"), (0.5, 0.0)));
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": dir.path("case.odg")}));
    run(&mut s, "shape.format", json!({"ids": [1], "fill_pattern": 1}));
    run(&mut s, "file.save", json!({}));
    let bytes = odg(&dir);
    assert_eq!(images(&bytes), BTreeSet::new(), "no picture is filled with");
    let content = part_of(&bytes, "content.xml");
    assert!(content.contains("draw:opacity=\"50%\""), "the yellow is half clear for another program: {content}");
    let mut back = Session::isolated();
    run(&mut back, "file.open", json!({"path": dir.path("case.odg")}));
    let (cells, _) = fill_cells(&back, 1);
    assert_eq!(cells[..3], ["1", "#ffff00", "0.5"], "{cells:?}");
}

/// A drawing of another program: a rectangle `A`, a line `L` and a connector `K` on a style that takes half a transparency from the style `Half` above it, and
/// a style `Blue` that nothing uses.
fn under_a_see_through_style() -> Vec<u8> {
    let styles = r##"<style:style style:name="Half" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#ff0000" draw:opacity="50%"/></style:style><style:style style:name="Blue" style:family="graphic"><style:graphic-properties draw:fill="solid" draw:fill-color="#0000ff"/></style:style>"##;
    let under = r#"<style:style style:name="gr9" style:family="graphic" style:parent-style-name="Half"/>"#;
    let line = r#"<draw:line draw:style-name="gr9" draw:name="L" svg:x1="2cm" svg:y1="8cm" svg:x2="9cm" svg:y2="10cm"/>"#;
    let connector =
        r#"<draw:connector draw:style-name="gr9" draw:name="K" draw:type="standard" svg:x1="2cm" svg:y1="12cm" svg:x2="9cm" svg:y2="14cm"/>"#;
    let mut drawing = Drawing::new().common(styles).page(&[&rect_on("gr9", "A", (2.0, 2.0, 4.0, 3.0), ""), line, connector].concat());
    drawing.auto.push_str(under);
    drawing.bytes()
}

/// The `ID`s of the three shapes of [`under_a_see_through_style`].
fn three(s: &Session) -> [u32; 3] {
    ["A", "L", "K"].map(|name| id_of(doc(s), 0, name))
}

/// The transparency that each of the three holds itself.
fn own_shares(s: &Session) -> [Option<String>; 3] {
    let d = doc(s);
    let page = d.pages.get(0).expect("the page").id;
    three(s).map(|id| {
        let shape = d.shape(&d.find_shape(Owner::Page(page), id).expect("the shape")).expect("the shape");
        shape.sheet.cell("FillForegndTrans").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned())
    })
}

/// Gives `shapes` a fill pattern of the drawing's own: a white square, which is painted in the first color of a shape.
fn give_a_pattern(s: &mut Session, shapes: &[u32]) {
    run(s, "pattern.new", json!({"kind": "fill", "name": "Square"}));
    run(s, "master.edit", json!({"stencil": "document", "master": "Square"}));
    let square = drop_shape(s, "rectangle", 1.0, 1.0);
    run(s, "shape.format", json!({"ids": [square], "fill": "#FFFFFF", "line": "none"}));
    run(s, "master.close", json!({"update": true}));
    run(s, "shape.format", json!({"ids": shapes, "fill_pattern_master": "Square", "pattern_stencil": "document"}));
}

fn opened(path: &str) -> Session {
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": path}));
    s
}

/// The style of a shape that wears a picture says 100% over the transparency of a style above. That is the picture's, and no cell of the shape: read as one, it left the shape opaque.
#[test]
fn a_shape_under_a_see_through_style_goes_on_taking_its_transparency_from_there() {
    let dir = Dir::new();
    let path = dir.write("half.odg", &under_a_see_through_style());
    let mut s = opened(&path);
    let ids = three(&s);
    give_a_pattern(&mut s, &ids);
    run(&mut s, "file.save", json!({}));
    let bytes = std::fs::read(&path).expect("the saved .odg");
    assert!(!bitmap_styles(&part_of(&bytes, "content.xml")).is_empty(), "the shapes wear a picture");
    let mut back = opened(&path);
    assert_eq!(own_shares(&back), [None, None, None], "beside the picture");
    // And with a plain fill again the file says no transparency over the style's.
    run(&mut back, "shape.format", json!({"ids": ids, "fill_pattern": 1}));
    run(&mut back, "file.save", json!({}));
    let bytes = std::fs::read(&path).expect("the saved .odg");
    assert!(!part_of(&bytes, "content.xml").contains("draw:opacity"), "{}", part_of(&bytes, "content.xml"));
    assert_eq!(own_shares(&opened(&path)), [None, None, None], "with a plain fill again");
}

/// A shape that gets another style shows its picture in the colors of that one, to other programs too.
#[test]
fn a_shape_that_gets_another_style_wears_a_picture_in_its_colors() {
    let dir = Dir::new();
    let path = dir.write("half.odg", &under_a_see_through_style());
    let mut s = opened(&path);
    let a = three(&s)[0];
    give_a_pattern(&mut s, &[a]);
    run(&mut s, "file.save", json!({}));
    let before = images(&std::fs::read(&path).expect("the saved .odg"));
    let mut s = opened(&path);
    run(&mut s, "style.apply", json!({"name": "Blue", "ids": [a], "preserve": true}));
    run(&mut s, "file.save", json!({}));
    let now = images(&std::fs::read(&path).expect("the saved .odg"));
    assert!(now.len() == 1 && now != before, "a picture of the new color: {before:?} then {now:?}");
    assert_eq!(own_shares(&opened(&path)), [None, None, None]);
}

/// The same for the elements of a file that is written from the drawing alone: a line's and a connector's as a rectangle's.
#[test]
fn a_new_element_under_a_see_through_style_holds_no_transparency_of_its_own() {
    let dir = Dir::new();
    let mut s = opened(&dir.write("half.odg", &under_a_see_through_style()));
    let ids = three(&s);
    give_a_pattern(&mut s, &ids);
    run(&mut s, "file.save_as", json!({"path": dir.path("half.diacraft")}));
    let mut s = opened(&dir.path("half.diacraft"));
    run(&mut s, "file.save_as", json!({"path": dir.path("anew.odg")}));
    assert_eq!(own_shares(&opened(&dir.path("anew.odg"))), [None, None, None]);
}

/// Opens the window of the pattern `Square` of the drawing, writes `formula` into the cell `cell` of its one shape, and closes it with the change taken.
fn edit_the_pattern(s: &mut Session, cell: &str, formula: &str) {
    run(s, "master.edit", json!({"stencil": "document", "master": "Square"}));
    let square = doc(s).pages.get(0).expect("the page of the window").shapes.iter().next().expect("the square").id;
    run(s, "sheet.set_cell", json!({"id": square, "cell": cell, "formula": formula}));
    run(s, "master.close", json!({"update": true}));
}

/// An edit of a pattern changes no cell of the shapes that wear it, and the file holds their fill as a picture: it is drawn anew, or every other program shows the pattern as it
/// was.
#[test]
fn a_pattern_that_is_edited_is_drawn_anew_on_the_shapes_that_wear_it() {
    let dir = Dir::new();
    let path = dir.write("half.odg", &under_a_see_through_style());
    let mut s = opened(&path);
    let a = three(&s)[0];
    give_a_pattern(&mut s, &[a]);
    run(&mut s, "file.save", json!({}));
    let before = images(&std::fs::read(&path).expect("the saved .odg"));
    let mut s = opened(&path);
    edit_the_pattern(&mut s, "FillForegnd", "RGB(0,0,255)");
    run(&mut s, "file.save", json!({}));
    let bytes = std::fs::read(&path).expect("the saved .odg");
    let now = images(&bytes);
    assert!(now.len() == 1 && now != before, "a picture of the edited pattern: {before:?} then {now:?}");
    assert_eq!(picture_pixels(&bytes, now.first().unwrap()).middle(), [0, 0, 255, 255]);
    // And so with the way the pattern covers, in the same window.
    run(&mut s, "pattern.properties", json!({"pattern": "Square", "mode": "centered"}));
    run(&mut s, "file.save", json!({}));
    let bytes = std::fs::read(&path).expect("the saved .odg");
    for props in bitmap_styles(&part_of(&bytes, "content.xml")) {
        assert_eq!(attribute(&props, "style:repeat"), Some("no-repeat"), "{props}");
    }
    let mut back = opened(&path);
    assert_eq!(own_shares(&back), [None, None, None]);
    run(&mut back, "file.save", json!({}));
    assert!(std::fs::read(&path).expect("the saved .odg") == bytes, "a second save with no edit writes the same bytes");
}

/// The file is compared with the drawing as it was last saved: an edit of a pattern that is undone after a save draws the picture as it was, and one that is made again the new
/// one.
#[test]
fn a_pattern_that_is_edited_and_saved_and_then_undone_is_drawn_as_it_was() {
    let dir = Dir::new();
    let path = dir.write("half.odg", &under_a_see_through_style());
    let mut s = opened(&path);
    let a = three(&s)[0];
    give_a_pattern(&mut s, &[a]);
    let saved = |s: &mut Session| {
        run(s, "file.save", json!({}));
        let bytes = std::fs::read(&path).expect("the saved .odg");
        let covers = bitmap_styles(&part_of(&bytes, "content.xml")).iter().map(|props| attribute(props, "style:repeat").map(str::to_owned)).collect();
        (images(&bytes), covers)
    };
    let first: (BTreeSet<String>, Vec<Option<String>>) = saved(&mut s);
    edit_the_pattern(&mut s, "FillForegnd", "RGB(0,0,255)");
    let blue = saved(&mut s);
    assert!(blue.0.len() == 1 && blue.0 != first.0, "{first:?} then {blue:?}");
    run(&mut s, "pattern.properties", json!({"pattern": "Square", "mode": "centered"}));
    let centred = saved(&mut s);
    assert_ne!(centred.1, blue.1, "the way it covers");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(saved(&mut s), blue, "the way it covers, undone");
    run(&mut s, "edit.undo", json!({}));
    assert_eq!(saved(&mut s), first, "the color, undone");
    run(&mut s, "edit.redo", json!({}));
    assert_eq!(saved(&mut s), blue, "the color, made again");
}

/// A pattern whose mark is seen through says so beside its picture, and says nothing once the mark is solid. Neither is a transparency of the shape.
#[test]
fn a_pattern_that_is_made_solid_leaves_no_transparency_on_the_shape() {
    let dir = Dir::new();
    let mut s = Session::isolated();
    run(&mut s, "file.new", json!({}));
    let id = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    give_a_pattern(&mut s, &[id]);
    let own = |s: &Session| fill_cells(s, id);
    let at_first = own(&s);
    let path = dir.path("solid.odg");
    edit_the_pattern(&mut s, "FillForegndTrans", "0.5");
    run(&mut s, "file.save_as", json!({"path": path}));
    let said = |path: &str| {
        let bytes = std::fs::read(path).expect("the saved .odg");
        let styles = bitmap_styles(&part_of(&bytes, "content.xml"));
        styles.iter().map(|props| attribute(props, "draw:opacity").map(str::to_owned)).collect::<Vec<_>>()
    };
    assert_eq!(said(&path), [Some("50%".to_owned())]);
    let mut s = opened(&path);
    assert_eq!(own(&s).0[2], at_first.0[2], "the transparency is the pattern's");
    edit_the_pattern(&mut s, "FillForegndTrans", "0");
    run(&mut s, "file.save", json!({}));
    assert_eq!(said(&path), [None]);
    assert_eq!(own(&opened(&path)).0[2], at_first.0[2]);
}
