//! What a save says of dashes, caps and another program's line ends.

use std::sync::Arc;

use diacraft_doc::{Cell, CellAddr, CellName, Document, Owner, RawAttrs, Resolver, Shape, ShapeRef, SheetRef, Value};
use diacraft_odg::{WriteOptions, write_with};

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, num_of, open, open_bytes, part, real, shape_mut};
use crate::write::shapes::write_new::{connector, push_shape, rectangle};
use crate::write::splice::write_markers::{attr, base, markers};
use crate::write::styles::style_ids::replace_part;

/// The patterns that hold a dot.
const DOTTED: [u8; 12] = [3, 4, 5, 6, 10, 11, 12, 13, 17, 18, 19, 20];

/// Another program's dash of 0.2 cm marks and gaps.
const IN_CM: &str = r#"<draw:stroke-dash draw:name="D" draw:style="rect" draw:dots1="1" draw:dots1-length="0.2cm" draw:distance="0.2cm"/>"#;

/// Edits of a dashed line that leave its pattern.
const LINE_EDITS: [&[(&str, f64)]; 5] =
    [&[], &[("LineWeight", 3.0 / 72.0)], &[("LineCap", 0.0)], &[("LineCap", 2.0), ("LineWeight", 0.1)], &[("LineWeight", 0.0)]];

fn set(shape: &mut Shape, name: &str, value: f64) {
    Arc::make_mut(&mut shape.sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()));
}

/// A new connector with `LinePattern` `pattern` and a line of 0.75 pt.
fn patterned(id: u32, pattern: u8) -> Shape {
    let mut c = connector(id, (1.0, 10.0, 8.0, 12.0));
    set(&mut c, "LineWeight", 0.75 / 72.0);
    set(&mut c, "LinePattern", f64::from(pattern));
    c
}

/// The first `draw:stroke-dash` element of `styles.xml` whose name is `name`.
fn dash_element(bytes: &[u8], name: &str) -> String {
    let styles = part(bytes, "styles.xml");
    let from = styles
        .split("<draw:stroke-dash ")
        .skip(1)
        .find(|d| d.contains(&format!("draw:name=\"{name}\"")))
        .unwrap_or_else(|| panic!("no {name}: {styles}"));
    from.split("/>").next().unwrap().to_owned()
}

/// Saves `shape` onto an empty page and gives the bytes.
fn saved(shape: Shape) -> Vec<u8> {
    let mut o = open(&base());
    push_shape(&mut o.doc, shape);
    real(&o.doc, &o.bytes, &o.index).unwrap().bytes
}

/// The one shape of the page read back from `bytes`, after the shape the page already had.
fn new_shape(bytes: &[u8]) -> (f64, f64) {
    let back = open_bytes(bytes.to_vec());
    let read = back.doc.pages.get(0).unwrap().shapes.get(1).unwrap();
    (num_of(read, "LinePattern"), read.sheet.cell("LineCap").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0))
}

#[test]
fn every_dotted_pattern_writes_its_dot_as_1_percent_and_comes_back() {
    for n in DOTTED {
        let o = open(&base());
        let id = o.index.next_id(0).unwrap();
        let bytes = saved(patterned(id, n));
        let element = dash_element(&bytes, &format!("DiaCraft_20_dash_20_{n}"));
        assert!(!element.contains("\"0%\""), "{n}: {element}");
        assert!(element.contains("\"1%\""), "{n}: {element}");
        assert_eq!(new_shape(&bytes), (f64::from(n), 0.0), "{n}: {element}");
    }
}

#[test]
fn a_dash_another_program_saved_with_no_dot_length_comes_back_and_a_file_with_0_percent_reads_as_before() {
    let style = r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="dash" draw:stroke-dash="DiaCraft_20_dash_20_4" svg:stroke-width="0.75pt" svg:stroke-linecap="round"/></style:style>"#;
    for dot in [r#"draw:dots2-length="0%" "#, ""] {
        let dash = format!(
            r#"<draw:stroke-dash draw:name="DiaCraft_20_dash_20_4" draw:style="rect" draw:dots1="1" draw:dots1-length="700%" draw:dots2="1" {dot}draw:distance="500%"/>"#
        );
        let drawing =
            Drawing::a4().common(&dash).auto(style).page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#);
        let (doc, report) = drawing.read();
        assert_eq!(num_of(doc.pages.get(0).unwrap().shapes.get(0).unwrap(), "LinePattern"), 4.0, "{dot}");
        assert_eq!(report.kept("dash"), 0, "{dot}");
    }
}

#[test]
fn a_new_shape_says_its_cap_where_no_style_gives_one() {
    let o = open(&base());
    let id = o.index.next_id(0).unwrap();
    for (shape, expected) in [(patterned(id, 4), "round"), (rectangle(id, "R", (1.0, 1.0, 4.0, 2.0)), "round")] {
        let bytes = saved(shape);
        let after = part(&bytes, "content.xml");
        assert_eq!(attr(&after, "svg:stroke-linecap").as_deref(), Some(expected), "{after}");
    }
}

/// The `LineCap` of the shape saved after the one the page had, read back from `bytes`.
fn cap_cell(bytes: &[u8]) -> Option<f64> {
    let back = open_bytes(bytes.to_vec());
    back.doc.pages.get(0).unwrap().shapes.get(1).unwrap().sheet.cell("LineCap").and_then(|c| c.value.as_ref()?.number())
}

#[test]
fn the_cap_said_for_a_shape_of_another_file_is_no_cell_of_it_and_a_cap_changed_since_is() {
    let o = open(&base());
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (1.0, 1.0, 4.0, 2.0));
    shape.raw = RawAttrs::from_pairs([("UniqueID", "{1}")]);
    let bytes = saved(shape);
    let content = part(&bytes, "content.xml");
    assert_eq!(attr(&content, "svg:stroke-linecap").as_deref(), Some("round"), "{content}");
    assert_eq!(cap_cell(&bytes), None, "the shape holds no cap: {content}");
    let changed = content.replace("svg:stroke-linecap=\"round\"", "svg:stroke-linecap=\"butt\"");
    assert_ne!(changed, content);
    assert_eq!(cap_cell(&replace_part(&bytes, "content.xml", &changed)), Some(1.0), "a cap another program changed is the shape's: {changed}");
}

#[test]
fn a_shape_moved_after_its_save_has_no_cap_of_its_own_still_and_a_cap_changed_since_is() {
    let o = open(&base());
    let id = o.index.next_id(0).unwrap();
    let mut shape = rectangle(id, "R", (1.0, 1.0, 4.0, 2.0));
    shape.raw = RawAttrs::from_pairs([("UniqueID", "{1}")]);
    let mut o = open_bytes(saved(shape));
    // The name is DiaCraft's data too, so the save writes the data of the shape anew.
    for (x, name) in [(5.0, "One"), (6.0, "Two")] {
        let held = shape_mut(&mut o.doc, 0, id);
        set(held, "PinX", x);
        held.name = Some(Arc::from(name));
        let bytes = real(&o.doc, &o.bytes, &o.index).unwrap().bytes;
        let content = part(&bytes, "content.xml");
        assert_eq!(cap_cell(&bytes), None, "{name}: the shape holds no cap: {content}");
        let changed = content.replace("svg:stroke-linecap=\"round\"", "svg:stroke-linecap=\"butt\"");
        assert_ne!(changed, content);
        let another = replace_part(&bytes, "content.xml", &changed);
        assert_eq!(cap_cell(&another), Some(1.0), "{name}: a cap another program changed is the shape's: {changed}");
        o = open_bytes(bytes);
    }
}

/// DiaCraft's data keeps the cap of a dashed shape out of its cells. A copy of the shape, and the drawing written as a file of its own, say the cap again: a reader gives a dash with none flat ends.
#[test]
fn the_cap_that_the_data_keeps_out_of_a_dashed_shape_is_said_again() {
    let o = open(&base());
    let mut shape = rectangle(o.index.next_id(0).unwrap(), "R", (1.0, 1.0, 4.0, 2.0));
    set(&mut shape, "LinePattern", 3.0);
    shape.raw = RawAttrs::from_pairs([("UniqueID", "{1}")]);
    let mut o = open_bytes(saved(shape));
    let mut copy = Shape::clone(o.doc.pages.get(0).unwrap().shapes.get(1).unwrap());
    copy.id = o.index.next_id(0).unwrap();
    push_shape(&mut o.doc, copy);
    let copied = real(&o.doc, &o.bytes, &o.index).unwrap().bytes;
    let anew = write_with(&o.doc, None, &WriteOptions::default()).unwrap().bytes;
    for (what, bytes) in [("a copy", copied), ("a file of its own", anew)] {
        let content = part(&bytes, "content.xml");
        assert_eq!(content.matches("svg:stroke-linecap=\"round\"").count(), 2, "{what}: {content}");
        for shape in open_bytes(bytes).doc.pages.get(0).unwrap().shapes.iter().skip(1) {
            assert_eq!(num_of(shape, "LinePattern"), 3.0, "{what}");
            assert!(shape.sheet.cell("LineCap").is_none(), "{what}: {content}");
        }
    }
}

/// A file with a dashed or a solid line of 0.05 cm and an end of another program.
fn lined(dash: &str, props: &str) -> Open {
    let marker = r#"<draw:marker draw:name="A" svg:viewBox="0 0 20 30" svg:d="M10 0L0 30h20z"/>"#;
    let drawing = Drawing::a4()
        .common(&format!("{marker}{dash}"))
        .auto(&format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties {props}/></style:style>"#))
        .page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#);
    open(&drawing)
}

/// Saves `o` after `edit` of its first shape, and gives the saved bytes and the shape read back.
fn edited(mut o: Open, edit: impl Fn(&mut Shape)) -> (Vec<u8>, Document) {
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    edit(shape_mut(&mut o.doc, 0, id));
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap();
    let back = open_bytes(saved.bytes.clone()).doc;
    (saved.bytes, back)
}

#[test]
fn a_changed_weight_keeps_the_marker_of_another_program_and_the_class_it_had() {
    // V95.
    let props = r#"svg:stroke-width="0cm" draw:marker-end="A" draw:marker-end-width="0.3cm""#;
    let (bytes, back) = edited(lined("", props), |s| set(s, "LineWeight", 0.1 / 2.54));
    let after = part(&bytes, "content.xml");
    assert_eq!(attr(&after, "draw:marker-end").as_deref(), Some("A"), "{after}");
    assert_eq!(attr(&after, "draw:marker-end-width").as_deref(), Some("0.3cm"), "{after}");
    let shape = back.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!((num_of(shape, "EndArrow"), num_of(shape, "EndArrowSize")), (13.0, 4.0), "{after}");
    // A size set by the person writes DiaCraft's own marker of that number.
    let (bytes, back) = edited(lined("", props), |s| set(s, "EndArrowSize", 2.0));
    let after = part(&bytes, "content.xml");
    assert_eq!(attr(&after, "draw:marker-end").as_deref(), Some("DiaCraft_20_end_20_13"), "{after}");
    assert!(markers(&bytes).iter().any(|m| m.contains("DiaCraft_20_end_20_13")), "{:?}", markers(&bytes));
    let shape = back.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!((num_of(shape, "EndArrow"), num_of(shape, "EndArrowSize")), (13.0, 2.0), "{after}");
}

#[test]
fn a_changed_weight_keeps_the_dash_of_another_program_and_the_pattern_it_had() {
    // 197 % and 197 % are pattern 10 at 0.05 cm and would be 2 on a line of no width.
    let dash = r#"<draw:stroke-dash draw:name="D" draw:style="rect" draw:dots1="1" draw:dots1-length="197%" draw:distance="197%"/>"#;
    let props = r#"draw:stroke="dash" draw:stroke-dash="D" svg:stroke-width="0.05cm""#;
    let (bytes, back) = edited(lined(dash, props), |s| set(s, "LineWeight", 0.0));
    let after = part(&bytes, "content.xml");
    assert_eq!(attr(&after, "draw:stroke-dash").as_deref(), Some("D"), "{after}");
    assert_eq!(num_of(back.pages.get(0).unwrap().shapes.get(0).unwrap(), "LinePattern"), 10.0, "{after}");
    // A pattern set by the person writes DiaCraft's dash and, the line having said no cap, the flat one it draws.
    let (bytes, back) = edited(lined(dash, props), |s| set(s, "LinePattern", 3.0));
    let after = part(&bytes, "content.xml");
    assert_eq!(attr(&after, "svg:stroke-linecap").as_deref(), Some("butt"), "{after}");
    let shape = back.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert_eq!((num_of(shape, "LinePattern"), num_of(shape, "LineCap")), (3.0, 1.0), "{after}");
}

#[test]
fn a_pattern_set_on_a_shape_with_no_cap_anywhere_says_the_round_one() {
    let drawing = Drawing::a4()
        .auto(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties draw:stroke="solid" svg:stroke-width="0.05cm"/></style:style>"#)
        .page(r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#);
    let (bytes, back) = edited(open(&drawing), |s| set(s, "LinePattern", 4.0));
    let after = part(&bytes, "content.xml");
    assert_eq!(attr(&after, "svg:stroke-linecap").as_deref(), Some("round"), "{after}");
    let shape = back.pages.get(0).unwrap().shapes.get(0).unwrap();
    // The round cap comes back as said: as a cell of the shape, or as none, which the root style makes round.
    let cap = shape.sheet.cell("LineCap").map_or(0.0, |_| num_of(shape, "LineCap"));
    assert_eq!((num_of(shape, "LinePattern"), cap), (4.0, 0.0), "{after}");
}

/// A dashed outline that names no cap is read with the flat one. It is drawn solid, or not at all: the file says the cap that the shape has, and the corners that its style names stay.
#[test]
fn a_dashed_shape_that_names_no_cap_keeps_the_flat_one_when_it_is_dashed_no_more() {
    let dashed = |corners: &str| {
        let dash = r#"<draw:stroke-dash draw:name="D" draw:style="rect" draw:dots1="1" draw:dots1-length="197%" draw:distance="197%"/>"#;
        let props = format!(r#"draw:stroke="dash" draw:stroke-dash="D" svg:stroke-width="0.05cm"{corners}"#);
        let drawing = Drawing::a4()
            .common(dash)
            .auto(&format!(r#"<style:style style:name="gr1" style:family="graphic"><style:graphic-properties {props}/></style:style>"#))
            .page(r#"<draw:rect draw:style-name="gr1" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#);
        open(&drawing)
    };
    for (corners, joined) in [("", "miter"), (r#" draw:stroke-linejoin="bevel""#, "bevel")] {
        for pattern in [1.0, 0.0] {
            let read = dashed(corners);
            assert_eq!(
                num_of(read.doc.pages.get(0).unwrap().shapes.get(0).unwrap(), "LineCap"),
                1.0,
                "the premise: a dash with no cap has flat ends"
            );
            let (bytes, back) = edited(read, |s| set(s, "LinePattern", pattern));
            let after = part(&bytes, "content.xml");
            assert_eq!(attr(&after, "svg:stroke-linecap").as_deref(), Some("butt"), "{after}");
            assert_eq!(attr(&after, "draw:stroke-linejoin").as_deref(), Some(joined), "{after}");
            let shape = back.pages.get(0).unwrap().shapes.get(0).unwrap();
            assert_eq!((num_of(shape, "LinePattern"), num_of(shape, "LineCap")), (pattern, 1.0), "{after}");
        }
    }
}

/// A line whose marker of another program stands in the common style `above`, which its own style, of the graphic properties `own`, names as its parent; `between` is a common style in the
/// middle, when it says something.
fn inheriting(own: &str, between: Option<&str>) -> Open {
    let marker = ["A", "DiaCraft_20_end_20_4"]
        .map(|name| format!(r#"<draw:marker draw:name="{name}" svg:viewBox="0 0 20 30" svg:d="M10 0L0 30h20z"/>"#))
        .concat();
    let style = |name: &str, parent: &str, props: &str| {
        format!(r#"<style:style style:name="{name}" style:family="graphic"{parent}><style:graphic-properties {props}/></style:style>"#)
    };
    let above = style("above", "", r#"draw:stroke="solid" svg:stroke-width="0cm" draw:marker-end="A" draw:marker-end-width="0.3cm""#);
    let middle = between.map_or_else(String::new, |props| style("between", r#" style:parent-style-name="above""#, props));
    let parent = if between.is_some() { r#" style:parent-style-name="between""# } else { r#" style:parent-style-name="above""# };
    let drawing = Drawing::a4()
        .common(&format!("{marker}{above}{middle}"))
        .auto(&style("gr1", parent, own))
        .page(r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#);
    open(&drawing)
}

/// The number and the size class of the line end that the first shape of `doc` shows.
fn shown_end(doc: &Document) -> (f64, f64) {
    let resolver = Resolver::new(doc);
    let page = doc.pages.get(0).unwrap();
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(page.id), 0));
    let number = |cell: &str| {
        let found = resolver.resolve(&at, &CellAddr::direct(cell)).unwrap_or_else(|| panic!("no {cell}"));
        found.value.cell.and_then(|c| c.value.as_ref()?.number()).unwrap_or_else(|| panic!("no number of {cell}"))
    };
    (number("EndArrow"), number("EndArrowSize"))
}

#[test]
fn a_changed_weight_keeps_the_class_of_a_marker_that_a_common_style_names() {
    // The marker stands in the parent, in the parent's parent, and in the parent with a width of its own nearer the line.
    for (own, between, class) in [
        (r##"svg:stroke-color="#000000""##, None, 4.0),
        (r##"svg:stroke-color="#000000""##, Some(r##"svg:stroke-color="#ff0000""##), 4.0),
        (r#"svg:stroke-width="0cm""#, None, 4.0),
        (r##"svg:stroke-color="#000000""##, Some(r#"draw:marker-end-width="1cm""#), 6.0),
    ] {
        let o = inheriting(own, between);
        assert_eq!(shown_end(&o.doc), (13.0, class), "as read: {own} {between:?}");
        let (bytes, back) = edited(o, |s| set(s, "LineWeight", 0.1 / 2.54));
        let after = part(&bytes, "content.xml");
        assert!(!after.contains("draw:marker-end"), "the file's marker stays in the common style: {after}");
        assert_eq!(shown_end(&back), (13.0, class), "{own} {between:?}: {after}");
    }
}

/// The class of the marker goes by the weight of the line, and the data holds the one that the line had: each save judges it by the weight that it writes.
#[test]
fn a_weight_that_is_changed_again_and_again_keeps_the_class_of_the_marker_of_another_program() {
    let own = || lined("", r#"svg:stroke-width="0cm" draw:marker-end="A""#);
    let above = || inheriting(r##"svg:stroke-color="#000000""##, None);
    for (what, read) in [("the marker of the line", &own as &dyn Fn() -> Open), ("the marker of the common style", &above)] {
        for weights in [[8.0, 0.24, 3.0, 0.5], [0.5, 8.0, 0.24, 8.0], [3.0, 8.0, 0.5, 0.24]] {
            let mut o = read();
            let shown = shown_end(&o.doc);
            for points in weights {
                let (bytes, back) = edited(o, |s| set(s, "LineWeight", points / 72.0));
                assert_eq!(shown_end(&back), shown, "{what}, {points} pt of {weights:?}: {}", part(&bytes, "content.xml"));
                o = open_bytes(bytes);
            }
        }
    }
}

/// A size that is set writes a marker of DiaCraft's own under a style that names another program's of the same number: its width is written again for each weight, and says the size.
#[test]
fn a_weight_keeps_the_size_that_was_set_on_a_line_whose_style_names_a_marker_of_another_program() {
    let source = |doc: &Document| {
        let line = doc.pages.get(0).unwrap().shapes.get(0).unwrap();
        line.sheet.cell("EndArrowSize").and_then(|cell| cell.formula.text().map(str::to_owned))
    };
    for size in [0.0, 1.0, 2.0, 4.0, 6.0] {
        let value = || Some(Value::from_number(size).unwrap());
        for formula in [None, Some(format!("0+{size}"))] {
            let o = inheriting(r##"svg:stroke-color="#000000""##, None);
            let number = shown_end(&o.doc).0;
            let cell = formula.as_ref().map_or_else(|| Cell::constant(value().unwrap()), |text| Cell::with_formula(text, value()));
            let set_size = |s: &mut Shape| {
                Arc::make_mut(&mut s.sheet).cells.insert(CellName::new("EndArrowSize"), cell.clone());
            };
            let mut o = open_bytes(edited(o, set_size).0);
            for points in [3.0, 8.0, 0.24, 8.0, 0.5] {
                let (bytes, back) = edited(o, |s| set(s, "LineWeight", points / 72.0));
                let said = (shown_end(&back), source(&back));
                assert_eq!(said, ((number, size), formula.clone()), "{points} pt: {}", part(&bytes, "content.xml"));
                o = open_bytes(bytes);
            }
        }
    }
}

#[test]
fn a_changed_weight_carries_no_class_for_a_marker_that_is_none_of_another_program() {
    // The middle style names DiaCraft's own marker over the parent's, and a line with a size of its own keeps it.
    let own_marker = r#"draw:marker-end="DiaCraft_20_end_20_4" draw:marker-end-width="7.5pt""#;
    let o = inheriting(r##"svg:stroke-color="#000000""##, Some(own_marker));
    let before = shown_end(&o.doc);
    assert_eq!(before.0, 4.0);
    let (bytes, back) = edited(o, |s| set(s, "LineWeight", 0.1 / 2.54));
    let after = part(&bytes, "content.xml");
    assert!(!after.contains("EndArrowSize"), "{after}");
    assert_eq!(shown_end(&back), before, "{after}");
}

/// What a style says of a dashed line, with what the common styles hold: a dash by its lengths in centimetres and in per cent, one that the file has not, and none; and a dash or a stroke that the style above says. (The last line has
/// the pattern of the style above, and no cell of its own.)
fn dashed_lines() -> [(String, &'static str); 8] {
    let percent = r#"<draw:stroke-dash draw:name="D" draw:style="rect" draw:dots1="1" draw:dots1-length="300%" draw:distance="100%"/>"#;
    let above = format!(
        r#"{IN_CM}<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:stroke="solid" draw:stroke-dash="D"/></style:style>"#
    );
    let stroke_above =
        format!(r#"{IN_CM}<style:style style:name="standard" style:family="graphic"><style:graphic-properties draw:stroke="dash"/></style:style>"#);
    let named = r#"draw:stroke="dash" draw:stroke-dash="D""#;
    [
        (IN_CM.to_owned(), named),
        (IN_CM.to_owned(), r#"draw:stroke="dash" draw:stroke-dash="D" svg:stroke-width="0.05cm" svg:stroke-linecap="round""#),
        (percent.to_owned(), named),
        (String::new(), named),
        (String::new(), r#"draw:stroke="dash""#),
        (above, r#"draw:stroke="dash""#),
        (stroke_above.clone(), r#"draw:stroke-dash="D""#),
        (stroke_above, r#"draw:stroke-dash="Gone""#),
    ]
}

/// The file of [`lined`], whose line's style is based on `standard`.
fn based(common: &str, props: &str) -> Open {
    let style = format!(
        r#"<style:style style:name="gr1" style:family="graphic" style:parent-style-name="standard"><style:graphic-properties {props}/></style:style>"#
    );
    let page = r#"<draw:line draw:style-name="gr1" svg:x1="1cm" svg:y1="1cm" svg:x2="5cm" svg:y2="1cm"/>"#;
    open(&Drawing::a4().common(common).auto(&style).page(page))
}

/// The pattern of the shape at `at` of the first page.
fn pattern_at(doc: &Document, at: usize) -> f64 {
    num_of(doc.pages.get(0).unwrap().shapes.get(at).unwrap(), "LinePattern")
}

#[test]
fn a_dashed_line_that_is_edited_keeps_the_pattern_it_had() {
    for (common, props) in dashed_lines() {
        for edit in LINE_EDITS {
            let o = based(&common, props);
            let was = pattern_at(&o.doc, 0);
            let (bytes, back) = edited(o, |line| edit.iter().for_each(|(name, value)| set(line, name, *value)));
            assert_eq!(pattern_at(&back, 0), was, "{common} {props} {edit:?}: {}", part(&bytes, "content.xml"));
            let o = open_bytes(bytes);
            assert!(!real(&o.doc, &o.bytes, &o.index).unwrap().edited, "{common} {props} {edit:?}");
        }
    }
}

#[test]
fn a_copy_of_a_dashed_line_has_the_pattern_of_the_line_whatever_its_weight_and_cap() {
    for (common, props) in dashed_lines() {
        for edit in LINE_EDITS {
            let mut o = based(&common, props);
            let was = pattern_at(&o.doc, 0);
            let mut copy = Shape::clone(o.doc.pages.get(0).unwrap().shapes.get(0).unwrap());
            copy.id = o.index.next_id(0).unwrap();
            edit.iter().for_each(|(name, value)| set(&mut copy, name, *value));
            push_shape(&mut o.doc, copy);
            let bytes = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{common} {props} {edit:?}: {e}")).bytes;
            let o = open_bytes(bytes);
            let content = part(&o.bytes, "content.xml");
            assert_eq!([0, 1].map(|at| pattern_at(&o.doc, at)), [was; 2], "{common} {props} {edit:?}: {content}");
            assert!(!real(&o.doc, &o.bytes, &o.index).unwrap().edited, "{common} {props} {edit:?}");
            // The drawing written as a file of its own says the same.
            let anew = write_with(&o.doc, None, &WriteOptions::default()).unwrap_or_else(|e| panic!("{common} {props} {edit:?}: {e}")).bytes;
            assert_eq!(
                [0, 1].map(|at| pattern_at(&open_bytes(anew.clone()).doc, at)),
                [was; 2],
                "{common} {props} {edit:?}: {}",
                part(&anew, "content.xml")
            );
        }
    }
}

/// A style names a dash that the file has not, and no stroke. A shape on it that is given a pattern, and a copy of it, are saved, and have that pattern.
#[test]
fn a_pattern_on_a_shape_whose_style_names_a_missing_dash_is_saved() {
    let own = r#"<style:style style:name="Own" style:family="graphic"><style:graphic-properties draw:stroke-dash="Gone"/></style:style>"#;
    let page = r#"<draw:rect draw:style-name="Own" svg:x="1cm" svg:y="1cm" svg:width="4cm" svg:height="2cm"/>"#;
    for pattern in [2.0, 3.0, 9.0, 10.0, 23.0] {
        let mut o = open(&Drawing::a4().common(own).page(page));
        let mut copy = Shape::clone(o.doc.pages.get(0).unwrap().shapes.get(0).unwrap());
        copy.id = o.index.next_id(0).unwrap();
        let first = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
        for shape in [&mut copy, shape_mut(&mut o.doc, 0, first)] {
            [("LinePattern", pattern), ("LineWeight", 1.0 / 72.0), ("LineCap", 1.0)].iter().for_each(|(name, value)| set(shape, name, *value));
        }
        push_shape(&mut o.doc, copy);
        let bytes = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("{pattern}: {e}")).bytes;
        let back = open_bytes(bytes.clone()).doc;
        assert_eq!([0, 1].map(|at| pattern_at(&back, at)), [pattern; 2], "{}", part(&bytes, "content.xml"));
    }
}
