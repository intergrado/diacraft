//! What a reader leaves out of a shape of a file, under a style that is an empty common style there.

use diacraft_doc::{CellName, Document, Ext, KeptStyle, Links, OdfStyle, Owner, RawAttrs, RawElement, RawNode, Shape, ShapeRef, Style, Value};

use super::*;

/// The style of the theme, and the common style of the file it is based on.
const THEME: u32 = 7;
const STANDARD: u32 = 5;

const SAID: [(&str, &str); 5] =
    [("FillPattern", "1"), ("FillForegnd", "#FFFFFF"), ("LineColor", "#000000"), ("LineWeight", "0.01"), ("VerticalAlign", "0")];
const THEMED: [&str; 5] = ["FillPattern", "FillForegnd", "FillGradientEnabled", "LineColor", "LineWeight"];

fn cell(value: &str) -> Cell {
    Cell::constant(value.parse::<f64>().ok().and_then(Value::from_number).unwrap_or_else(|| Value::from_text(value)))
}

/// A sheet on the style `on`, with the cells `direct` and a row 0 of `Character` with the cells `letters`.
fn sheet(on: Option<u32>, direct: &[(&str, &str)], letters: &[(&str, &str)]) -> Sheet {
    let mut sheet = Sheet { links: Links { line: on, fill: on, text: on }, ..Sheet::default() };
    for (name, value) in direct {
        sheet.cells.insert(CellName::new(name), cell(value));
    }
    if !letters.is_empty() {
        let mut row = Row { ix: Some(0), ..Row::default() };
        for (name, value) in letters {
            row.cells.insert(CellName::new(name), cell(value));
        }
        let mut section = Section::new("Character", None);
        section.rows.push(Arc::new(row));
        sheet.sections.push(Arc::new(section));
    }
    sheet
}

fn style(id: u32, sheet: Sheet, of_the_file: bool) -> Arc<Style> {
    let mut ext: Ext<OdfStyle> = Ext::default();
    if of_the_file {
        ext.make_mut().odf.name = Some(Arc::from(format!("style{id}")));
    }
    Arc::new(Style { id, sheet: Arc::new(sheet), ext, ..Style::default() })
}

/// The drawing whose common style of the file says `said` and `letters`, under a style of a theme that gives `themed` cells and a face of its own.
fn drawing(said: &[(&str, &str)], letters: &[(&str, &str)], themed: &[&str], of_the_file: bool) -> Document {
    let mut doc = Document::new_blank();
    let themed: Vec<(&str, &str)> = themed.iter().map(|name| (*name, "Themed")).collect();
    doc.styles.push(style(STANDARD, sheet(Some(0), said, letters), of_the_file));
    doc.styles.push(style(THEME, sheet(Some(STANDARD), &themed, &[("Font", "Themed")]), true));
    doc
}

/// Puts `shape` on the page.
fn push(doc: &mut Document, shape: Shape) {
    let mut page = (**doc.pages.get(0).unwrap()).clone();
    page.shapes.push(Arc::new(shape));
    doc.pages = std::iter::once(Arc::new(page)).collect();
}

/// What is left out of a shape on the style `on` with the cells `own` and `letters`: its cells, and whether a row of its text holds one.
fn left_out(doc: &mut Document, on: u32, own: &[(&str, &str)], letters: &[(&str, &str)]) -> (Vec<&'static str>, bool) {
    let shape = Shape { id: 1, sheet: Arc::new(sheet(Some(on), own, letters)), ..Shape::default() };
    let sheet = Arc::clone(&shape.sheet);
    push(doc, shape);
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).unwrap().id), 0));
    let (res, left, mut steps) = (Resolver::new(doc), LeftOut::default(), 0);
    (left.cells((&res, &at), (&sheet, None), &mut steps), left.of_the_text((&res, &at), (&sheet, None), &mut steps))
}

#[test]
fn a_value_that_the_style_of_the_file_says_too_is_left_out_under_a_theme() {
    let own = [
        ("FillPattern", "1"),
        ("FillGradientEnabled", "0"),
        ("FillForegnd", "#ffffff"),
        ("LineColor", "#cc0000"),
        ("LineWeight", "0.01"),
        ("VerticalAlign", "0"),
    ];
    let (cells, text) = left_out(&mut drawing(&SAID, &[("Font", "Arial")], &THEMED, true), THEME, &own, &[("Font", "Arial")]);
    // The line has another colour than the style, and the theme says nothing of the place of the words.
    assert_eq!((cells, text), (vec!["FillPattern", "FillGradientEnabled", "FillForegnd", "LineWeight"], true));
}

#[test]
fn nothing_is_left_out_where_the_shape_shows_the_value_without_its_cell() {
    let own = [("FillPattern", "1"), ("FillGradientEnabled", "0"), ("FillForegnd", "#ffffff")];
    let (cells, text) = left_out(&mut drawing(&SAID, &[("Font", "Arial")], &THEMED, true), STANDARD, &own, &[("Font", "Arial")]);
    assert_eq!((cells, text), (vec![], false));
}

#[test]
fn a_style_sheet_that_no_file_gave_says_nothing_there() {
    let (cells, text) = left_out(&mut drawing(&SAID, &[("Font", "Arial")], &THEMED, false), THEME, &SAID, &[("Font", "Arial")]);
    assert_eq!((cells, text), (vec![], false));
}

#[test]
fn a_formula_and_a_value_of_the_theme_are_not_left_out() {
    let mut doc = drawing(&SAID, &[], &THEMED, true);
    let mut own = sheet(Some(THEME), &[("FillForegnd", "Themed")], &[]);
    own.cells.insert(CellName::new("FillPattern"), Cell::with_formula("GUARD(1)", Value::from_number(1.0)));
    push(&mut doc, Shape { id: 1, sheet: Arc::new(own.clone()), ..Shape::default() });
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).unwrap().id), 0));
    assert_eq!(LeftOut::default().cells((&Resolver::new(&doc), &at), (&own, None), &mut 0), Vec::<&str>::new());
}

/// The engine's copy of a shape holds the look of its style sheet for the markup, and that is none of the shape's.
#[test]
fn what_a_shape_holds_for_the_markup_alone_is_not_left_out() {
    let mut doc = drawing(&SAID, &[("Font", "Arial")], &THEMED, true);
    let own = sheet(Some(THEME), &SAID, &[("Font", "Arial")]);
    push(&mut doc, Shape { id: 1, sheet: Arc::new(own.clone()), ..Shape::default() });
    let at = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).unwrap().id), 0));
    let themed = vec![(CellName::new("LineColor"), cell("Themed"))];
    let look = StyleLook { cells: vec![CellName::new("FillForegnd")], themed, words_alone: false, text: Some(Vec::new()) };
    let (res, left) = (Resolver::new(&doc), LeftOut::default());
    assert_eq!(left.cells((&res, &at), (&own, Some(&look)), &mut 0), ["FillPattern", "LineWeight"]);
    assert!(!left.of_the_text((&res, &at), (&own, Some(&look)), &mut 0));
}

/// The root holds the values of the default style, and one that the default style does not name is no word of the file.
/// A style of the file under the theme's names a cap: a read gives a line below it that one, and no flat one of its own.
#[test]
fn a_cap_is_found_above_a_shape_where_a_style_of_the_file_names_it() {
    let above = |said: &[(&str, &str)], of_the_file: bool, on: u32| {
        let mut doc = drawing(said, &[], &THEMED, of_the_file);
        let shape = Shape { id: 1, sheet: Arc::new(sheet(Some(on), &[("LineCap", "1")], &[])), ..Shape::default() };
        let sheet = Arc::clone(&shape.sheet);
        push(&mut doc, shape);
        let at = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).unwrap().id), 0));
        LeftOut::has_a_cap_above((&Resolver::new(&doc), &at), &sheet, &mut 0)
    };
    let cap = [("LineCap", "2")];
    assert_eq!([above(&cap, true, THEME), above(&cap, true, STANDARD), above(&cap, true, 0)], [true, true, false]);
    assert_eq!([above(&SAID, true, THEME), above(&cap, false, THEME)], [false, false]);
}

#[test]
fn the_default_style_says_what_it_names() {
    for (attribute, expected) in [("draw:fill-color", vec!["FillForegnd"]), ("svg:stroke-color", vec![])] {
        let mut doc = drawing(&[], &[], &THEMED, true);
        let root = doc.styles.iter().position(|style| style.id == 0).unwrap();
        let mut root = Arc::clone(doc.styles.get(root).unwrap());
        let mut of_the_root = (*root.sheet).clone();
        of_the_root.cells.insert(CellName::new("FillForegnd"), cell("#ffffff"));
        Arc::make_mut(&mut root).sheet = Arc::new(of_the_root);
        doc.styles = std::iter::once(root).chain(doc.styles.iter().filter(|style| style.id != 0).cloned()).collect();
        let properties =
            RawElement { name: Arc::from("style:graphic-properties"), attrs: RawAttrs::from_pairs([(attribute, "x")]), children: Vec::new() };
        let element = RawElement { name: Arc::from("style:default-style"), attrs: RawAttrs::default(), children: vec![RawNode::Element(properties)] };
        doc.ext.make_mut().odf.styles = vec![KeptStyle { family: Arc::from("common:graphic"), name: Arc::from(""), element: Arc::new(element) }];
        assert_eq!(left_out(&mut doc, THEME, &[("FillForegnd", "#ffffff")], &[]).0, expected, "{attribute}");
    }
}

/// A sheet on the style `on` with a gradient between the two colours.
fn gradient(on: u32, colours: [&str; 2]) -> Sheet {
    let mut held = sheet(Some(on), &[("FillGradientDir", "0"), ("FillGradientAngle", "1")], &[]);
    let mut stops = Section::new("FillGradient", None);
    for (ix, (colour, position)) in (0..).zip(colours.into_iter().zip(["0", "1"])) {
        let mut row = Row { ix: Some(ix), ..Row::default() };
        row.cells.insert(CellName::new("GradientStopColor"), cell(colour));
        row.cells.insert(CellName::new("GradientStopPosition"), cell(position));
        stops.rows.push(Arc::new(row));
    }
    held.sections.push(Arc::new(stops));
    held
}

/// The stops of a gradient are left out together, where a style of the file has the same and a theme others. The rows that a read deletes past them, up to the longest gradient of the file, count for
/// nothing.
#[test]
fn the_stops_of_a_gradient_are_left_out_together() {
    let (one, other) = (["#FF0000", "#0000FF"], ["#FF0000", "#00FF00"]);
    let cases = [(one, Some(other), true), (other, Some(other), false), (one, None, false), (other, Some(one), false)];
    for ((said, themed, expected), deleted) in cases.into_iter().flat_map(|case| [(case, [0, 0]), (case, [2, 2]), (case, [0, 2])]) {
        let with_deleted = |mut held: Sheet, count: u32| {
            let rows = (2..2 + count).map(|ix| Arc::new(Row { ix: Some(ix), del: true, ..Row::default() }));
            Arc::make_mut(&mut held.sections[0]).rows.extend(rows);
            held
        };
        let mut doc = Document::new_blank();
        doc.styles.push(style(STANDARD, with_deleted(gradient(0, said), deleted[0]), true));
        let theme = themed.map_or_else(|| sheet(Some(STANDARD), &[], &[]), |stops| gradient(STANDARD, stops));
        doc.styles.push(style(THEME, theme, true));
        let own = with_deleted(gradient(THEME, one), deleted[1]);
        push(&mut doc, Shape { id: 1, sheet: Arc::new(own.clone()), ..Shape::default() });
        let at = SheetRef::Shape(ShapeRef::top(Owner::Page(doc.pages.get(0).unwrap().id), 0));
        assert_eq!(
            LeftOut::default().stops((&Resolver::new(&doc), &at), &own, &mut 0),
            expected,
            "{said:?} under {themed:?}, {deleted:?} rows deleted"
        );
    }
}

/// The shadow of a shape is left out by each of its cells.
#[test]
fn the_shadow_that_the_style_of_the_file_says_too_is_left_out_under_a_theme() {
    let said = [("ShdwPattern", "1"), ("ShapeShdwType", "1"), ("ShdwForegnd", "#808080"), ("ShapeShdwOffsetX", "0.1")];
    let own = [("ShdwPattern", "1"), ("ShapeShdwType", "1"), ("ShdwForegnd", "#CC0000"), ("ShapeShdwOffsetX", "0.1")];
    let mut doc = drawing(&said, &[], &["ShdwPattern", "ShapeShdwType", "ShdwForegnd", "ShapeShdwOffsetX"], true);
    assert_eq!(left_out(&mut doc, THEME, &own, &[]).0, ["ShdwPattern", "ShapeShdwType", "ShapeShdwOffsetX"]);
}
