//! What a save looks at when a page, a master or a style sheet gives its shapes another shadow, and what it leaves to the style sheets of the file.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Links, Sheet, Style, Value};
use diacraft_odg::Written;

use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, open, open_bytes, part, real, shape_mut};

/// The shapes of a page that is large and still quick to save.
const MANY: usize = 5_000;

/// A rectangle on the style `style`, in a place of its own.
fn rect(name: &str, style: &str, at: usize) -> String {
    let (x, y) = (at % 100, at / 100);
    format!(
        "<draw:rect draw:name=\"{name}\" draw:style-name=\"{style}\" svg:x=\"0.{x:02}cm\" svg:y=\"{y}cm\" svg:width=\"1cm\" svg:height=\"0.5cm\"><text:p/></draw:rect>"
    )
}

/// An automatic graphic style `name` on the common style `parent`, with `properties` beside its fill.
fn on(parent: &str, name: &str, properties: &str) -> String {
    format!(
        "<style:style style:name=\"{name}\" style:family=\"graphic\" style:parent-style-name=\"{parent}\"><style:graphic-properties draw:fill=\"solid\" {properties}/></style:style>"
    )
}

fn put(sheet: &mut Arc<Sheet>, cells: &[(&str, &str)]) {
    for (name, value) in cells {
        Arc::make_mut(sheet).cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
    }
}

fn put_on_page(doc: &mut Document, cells: &[(&str, &str)]) {
    put(&mut Arc::make_mut(doc.pages.get_mut(0).unwrap()).sheet, cells);
}

fn saved(o: &Open) -> Written {
    real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|e| panic!("not saved: {e}"))
}

/// The start tag of the graphic properties of the style `name`: up to the first `>` that is in no attribute's value.
fn properties(content: &str, name: &str) -> String {
    let style = &content[content.find(&format!("style:name=\"{name}\"")).unwrap_or_else(|| panic!("no style {name}: {content}"))..];
    let tag = &style[style.find("<style:graphic-properties").expect("graphic properties")..];
    let mut quoted = false;
    let end = tag.find(|c: char| {
        quoted ^= c == '"';
        c == '>' && !quoted
    });
    tag[..end.expect("the end of the tag")].to_owned()
}

/// **A save that changes nothing that gives a shape its shadow asks no shape what it shows**, whatever else it changes; one that changes such a cell of the page asks each shape once, and writes
/// none of those that show no other shadow.
#[test]
fn a_shape_is_asked_for_its_shadow_once_and_only_when_what_gives_it_one_changed() {
    let shapes: String = (0..MANY).map(|at| rect(&format!("s{at}"), "gr1", at)).collect();
    let mut o =
        open(&Drawing::a4().common(r#"<style:style style:name="Standard" style:family="graphic"/>"#).auto(&on("Standard", "gr1", "")).page(&shapes));
    assert_eq!(o.doc.pages.get(0).unwrap().shapes.len(), MANY);

    let unedited = saved(&o);
    assert_eq!((unedited.edited, unedited.work.shadows_compared), (false, 0));

    put_on_page(&mut o.doc, &[("PlaceStyle", "1")]);
    let first = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    put(&mut shape_mut(&mut o.doc, 0, first).sheet, &[("ShdwPattern", "1"), ("ShdwForegnd", "#aa0000")]);
    let edited = saved(&o);
    assert_eq!((edited.edited, edited.work.shadows_compared), (true, 0), "a shadow of a shape's own is told by its cells");

    let content = part(&edited.bytes, "content.xml");
    put_on_page(&mut o.doc, &[("ShdwOffsetX", "0.2")]);
    let mut again = Open { bytes: edited.bytes, doc: o.doc, index: edited.index };
    let asked = saved(&again);
    assert_eq!((asked.edited, asked.work.shadows_compared), (true, MANY as u64), "each shape of the page, once");
    let now = part(&asked.bytes, "content.xml");
    for at in [1, 2, MANY - 1] {
        assert!(now.contains(&format!("draw:name=\"s{at}\" draw:style-name=\"gr1\"")), "a shape that shows no shadow keeps its style: s{at}");
    }
    assert_ne!(now, content, "the first shape takes the page's offset, since its type is the page's");

    (again.bytes, again.index) = (asked.bytes, asked.index);
    let after = saved(&again);
    assert_eq!((after.edited, after.work.shadows_compared), (false, 0), "the next save finds nothing changed");
}

/// **A shadow that the file's own style sheet says is left to it**: the parent of the shape's style shows the shadow to every program, and an edit of the shape's transparency writes that alone.
#[test]
fn what_the_markup_of_a_style_sheet_says_is_not_written_on_the_shape() {
    let look = r##"<style:style style:name="Look" style:family="graphic"><style:graphic-properties draw:shadow="visible" draw:shadow-color="#00aa00" draw:shadow-offset-x="0.3cm" draw:shadow-offset-y="0.3cm"/></style:style>"##;
    let mut o = open(&Drawing::a4().common(look).auto(&on("Look", "gr1", "")).page(&rect("a", "gr1", 0)));
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    put(&mut shape_mut(&mut o.doc, 0, id).sheet, &[("ShdwForegndTrans", "0.5")]);
    let style = properties(&part(&saved(&o).bytes, "content.xml"), "gr1");
    assert!(style.contains("draw:shadow-opacity=\"50%\""), "{style}");
    for said in ["draw:shadow=", "draw:shadow-color=", "draw:shadow-offset-x="] {
        assert!(!style.contains(said), "{said}: {style}");
    }
}

/// **A style sheet that DiaCraft adds is an empty common style in the file**, so the shape that names it says the shadow it gives, in the save that adds it and in one that changes it.
#[test]
fn what_a_style_sheet_of_diacraft_gives_is_written_on_the_shape_that_names_it() {
    let mut o = open(
        &Drawing::a4()
            .common(r#"<style:style style:name="Standard" style:family="graphic"/>"#)
            .auto(&on("Standard", "gr1", ""))
            .page(&rect("a", "gr1", 0)),
    );
    let id = o.doc.pages.get(0).unwrap().shapes.get(0).unwrap().id;
    let style = u32::try_from(o.doc.styles.len()).unwrap();
    let links = |id: u32| Links { line: Some(id), fill: Some(id), text: Some(id) };
    let mut sheet = Arc::new(Sheet { links: links(0), ..Sheet::default() });
    put(
        &mut sheet,
        &[("ShdwPattern", "1"), ("ShapeShdwType", "1"), ("ShdwForegnd", "#aa0000"), ("ShapeShdwOffsetX", "0.1"), ("ShapeShdwOffsetY", "-0.1")],
    );
    let name = Some(Arc::from("Shadow"));
    o.doc.styles.push(Arc::new(Style { id: style, name: name.clone(), name_u: name, sheet, ..Style::default() }));
    Arc::make_mut(&mut shape_mut(&mut o.doc, 0, id).sheet).links = links(style);
    let first = saved(&o);
    let said = properties(&part(&first.bytes, "content.xml"), "gr1");
    assert!(said.contains("draw:shadow=\"visible\"") && said.contains("draw:shadow-color=\"#aa0000\""), "{said}");

    let mut again = open_bytes(first.bytes);
    let shape = again.doc.pages.get(0).unwrap().shapes.get(0).unwrap();
    assert!(shape.sheet.cells.iter().all(|(name, _)| !name.as_str().contains("Shdw")), "the shape holds no shadow cell: {:?}", shape.sheet.cells);
    assert_eq!(shape.sheet.links.fill, Some(style));
    put(&mut Arc::make_mut(again.doc.styles.get_mut(style as usize).unwrap()).sheet, &[("ShdwForegnd", "#0000aa")]);
    let second = saved(&again);
    let said = properties(&part(&second.bytes, "content.xml"), "gr1");
    assert!(said.contains("draw:shadow-color=\"#0000aa\""), "{said}");
    assert!(!saved(&Open { bytes: second.bytes, doc: again.doc, index: second.index }).edited, "a second save is no edit");
}
