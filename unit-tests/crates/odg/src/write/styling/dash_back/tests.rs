//! What a reader makes of a dashed line on the style sheets of a drawing.

use diacraft_doc::{
    Cell, CellName, Definition, Ext, Held, HeldGroup, KeptStyle, Links, OdfStyle, Passthrough, RawAttrs, RawElement, RawNode, Sheet, Value,
};

use super::*;
use crate::read::styling::dash::DashRead;
use crate::read::values::names::Ns;
use crate::read::{HeldEnd, HeldValue};
use crate::write::styling::stylemap::{GRAPHIC, Val};

/// The weight of the lines here, in inches (0.05 cm).
const W: f64 = 0.05 / 2.54;

/// The dash `name` of marks and gaps of `length`, as a file defines it.
fn definition(name: &str, length: &str) -> Definition {
    let attrs = [("draw:name", name), ("draw:style", "rect"), ("draw:dots1", "1"), ("draw:dots1-length", length), ("draw:distance", length)];
    let element = RawElement { name: Arc::from("draw:stroke-dash"), attrs: RawAttrs::from_pairs(attrs), children: Vec::new() };
    Definition { family: DefFamily::StrokeDash, name: Arc::from(name), element: Arc::new(element), bytes: None }
}

/// A common graphic style `id` based on `on`, with the numbers `cells`, whose own graphic properties hold what `held` says of the line.
fn sheet(id: u32, on: u32, cells: &[(&str, f64)], held: &[(&str, &str)]) -> Arc<Style> {
    let mut sheet = Sheet { links: Links { line: Some(on), fill: Some(on), text: Some(on) }, ..Sheet::default() };
    for (name, value) in cells {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(*value).unwrap()));
    }
    let mut ext: Ext<OdfStyle> = Ext::default();
    let odf = &mut ext.make_mut().odf;
    odf.name = Some(Arc::from(format!("style{id}")));
    odf.held = held
        .iter()
        .map(|pair| {
            let stamp = match pair.0 {
                "draw:stroke" => HeldValue::DashStroke.stamp(&sheet),
                "draw:marker-end" => HeldValue::ForeignMarker(HeldEnd::End).stamp(&sheet),
                _ => None,
            };
            Held { group: HeldGroup::Line, stamp, attrs: RawAttrs::from_pairs([*pair]), kept: Passthrough::default() }
        })
        .collect();
    Arc::new(Style { id, sheet: Arc::new(sheet), ext, ..Style::default() })
}

fn drawing(sheets: Vec<Arc<Style>>, definitions: Vec<Definition>) -> Document {
    let mut doc = Document::new_blank();
    sheets.into_iter().for_each(|sheet| doc.styles.push(sheet));
    doc.ext.make_mut().odf.definitions = definitions;
    doc
}

/// The attributes that a new element's style is written with.
fn line(dash: Option<&str>, weight: Option<f64>, cap: Option<&str>) -> Vec<Op> {
    let text = |ns: Ns, local: &'static str, text: &str| Op { prop: GRAPHIC, ns, local, val: Val::Text(text.to_owned()) };
    let weight = weight.map(|inches| Op { prop: GRAPHIC, ns: Ns::Svg, local: "stroke-width", val: Val::Length(inches) });
    let dash = dash.map(|name| text(Ns::Draw, "stroke-dash", name));
    let stroke = Some(text(Ns::Draw, "stroke", "dash"));
    [stroke, dash, weight, cap.map(|cap| text(Ns::Svg, "stroke-linecap", cap))].into_iter().flatten().collect()
}

fn pattern(doc: &Document, ops: &[Op], sheet: u32) -> u8 {
    DashBack::default().pattern(doc, ops, sheet, &mut 0).unwrap()
}

/// The dash `D` of the drawings here, as a reader matches it on a line of `weight` inches.
fn direct(weight: f64, capped: bool) -> u8 {
    let said = |local: &str| match local {
        "dots1" => Some("1"),
        "dots1-length" | "distance" => Some("0.2cm"),
        _ => None,
    };
    DashRead::of(Some(&Dash::of("D", said)), weight, capped).pattern
}

#[test]
fn a_dash_of_the_file_goes_by_the_weight_and_the_cap_of_the_line() {
    let doc = drawing(Vec::new(), vec![definition("D", "0.2cm")]);
    let of = |weight: f64, cap: &str| pattern(&doc, &line(Some("D"), Some(weight), Some(cap)), 0);
    // Marks and gaps of 4 weights, of 4 thirds, and of 5 and 3 with the ends of a round cap.
    assert_eq!([of(W, "butt"), of(3.0 * W, "butt"), of(W, "round")], [2, 10, 9]);
}

#[test]
fn a_dash_that_the_file_has_not_is_read_as_none_and_one_of_diacraft_s_by_its_name() {
    let doc = drawing(Vec::new(), vec![definition("D", "0.2cm")]);
    let of = |name: Option<&str>| pattern(&doc, &line(name, Some(1.0 / 72.0), None), 0);
    assert_eq!([of(Some("Gone")), of(None)], [DashRead::of(None, 1.0 / 72.0, false).pattern; 2]);
    assert_eq!([of(Some("DiaCraft_20_dash_20_5")), of(Some("DiaCraft_20_dash_20_16_20_flat"))], [5, 16]);
}

#[test]
fn the_nearest_style_that_says_a_thing_of_the_line_counts() {
    let far = sheet(41, 0, &[("LineWeight", 3.0 * W), ("LineCap", 0.0)], &[("draw:stroke-dash", "D")]);
    let near = sheet(42, 41, &[("LineWeight", W), ("LineCap", 1.0)], &[]);
    let doc = drawing(vec![far, near], vec![definition("D", "0.2cm")]);
    assert_eq!(pattern(&doc, &line(None, None, None), 42), direct(W, false));
    assert_eq!(pattern(&doc, &line(None, None, None), 41), direct(3.0 * W, true));
    assert_eq!(pattern(&doc, &line(None, Some(2.0 * W), Some("square")), 42), direct(2.0 * W, true));
}

#[test]
fn a_style_sheet_with_a_pattern_of_its_own_says_a_dash_of_diacraft_s() {
    // One whose pattern the file's dash gave names that dash; one that was given a pattern since says that one.
    let read = sheet(41, 0, &[("LinePattern", 9.0), ("LineWeight", W)], &[("draw:stroke", "dash"), ("draw:stroke-dash", "D")]);
    let mut set = Style::clone(&sheet(42, 0, &[("LinePattern", 9.0), ("LineWeight", W)], &[("draw:stroke", "dash"), ("draw:stroke-dash", "D")]));
    Arc::make_mut(&mut set.sheet).cells.insert(CellName::new("LinePattern"), Cell::constant(Value::from_number(4.0).unwrap()));
    let own = sheet(43, 0, &[("LinePattern", 7.0)], &[]);
    let doc = drawing(vec![read, Arc::new(set), own], vec![definition("D", "0.2cm")]);
    assert_eq!([41, 42, 43].map(|id| pattern(&doc, &line(None, Some(3.0 * W), None), id)), [10, 4, 7]);
}

#[test]
fn the_nearest_style_that_says_the_stroke_says_whether_the_line_has_a_dash() {
    let dashed = sheet(41, 0, &[("LinePattern", 9.0), ("LineWeight", W)], &[("draw:stroke", "dash")]);
    let solid = sheet(42, 41, &[("LinePattern", 1.0)], &[]);
    let doc = drawing(vec![dashed, solid], vec![definition("D", "0.2cm")]);
    let only_the_dash = [Op { prop: GRAPHIC, ns: Ns::Draw, local: "stroke-dash", val: Val::Text("D".to_owned()) }];
    let of = |ops: &[Op], sheet: u32| DashBack::default().pattern(&doc, ops, sheet, &mut 0);
    assert_eq!([of(&only_the_dash, 41), of(&only_the_dash, 42), of(&only_the_dash, 0)], [Some(direct(W, false)), None, None]);
    assert_eq!(of(&line(Some("D"), None, None), 42), Some(direct(W, false)));
}

#[test]
fn the_default_style_of_the_file_is_the_last_that_is_asked() {
    let mut doc = drawing(vec![sheet(41, 0, &[], &[])], vec![definition("D", "0.2cm")]);
    let attrs = [("draw:stroke-dash", "D"), ("svg:stroke-width", "0.15cm"), ("svg:stroke-linecap", "square")];
    let properties = RawElement { name: Arc::from("style:graphic-properties"), attrs: RawAttrs::from_pairs(attrs), children: Vec::new() };
    let element = RawElement { name: Arc::from("style:default-style"), attrs: RawAttrs::new(), children: vec![RawNode::Element(properties)] };
    doc.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from("common:graphic"), name: Arc::from(""), element: Arc::new(element) });
    for sheet in [0, 41] {
        assert_eq!(pattern(&doc, &line(None, None, None), sheet), direct(3.0 * W, true));
        assert_eq!(DashBack::default().pattern(&doc, &[], sheet, &mut 0), None);
    }
}

#[test]
fn a_chain_of_style_sheets_that_comes_back_to_itself_ends() {
    let doc = drawing(vec![sheet(41, 42, &[], &[]), sheet(42, 41, &[], &[])], Vec::new());
    let mut steps = 0;
    DashBack::default().pattern(&doc, &[], 41, &mut steps);
    assert!(steps <= 64 + doc.styles.len() as u64, "{steps}");
}

/// The size class that a reader gives the marker at the end of a line of `weight` inches whose own style says `width` and names `marker`.
fn end_read(doc: &Document, marker: Option<&str>, width: Option<&str>, weight: Option<f64>, sheet: u32) -> Option<u32> {
    let said = |local: &'static str, text: Option<&str>| text.map(|text| Op { prop: GRAPHIC, ns: Ns::Draw, local, val: Val::Text(text.to_owned()) });
    let ends = said("marker-end", marker).into_iter().chain(said("marker-end-width", width));
    let ops: Vec<Op> = line(None, weight, None).into_iter().chain(ends).collect();
    DashBack::default().size_of_the_end(doc, &ops, sheet, (1, || Some(13)), &Default::default(), &mut 0)
}

/// The same for a line whose own style names another program's marker.
fn end_size(doc: &Document, width: Option<&str>, weight: Option<f64>, sheet: u32) -> Option<u32> {
    end_read(doc, Some("Tip"), width, weight, sheet)
}

#[test]
fn a_marker_goes_by_the_weight_and_the_nearest_width() {
    let far = sheet(41, 0, &[], &[("draw:marker-end-width", "1cm")]);
    let near = sheet(42, 41, &[("LineWeight", 0.1 / 2.54)], &[("draw:marker-start-width", "0.3cm")]);
    let doc = drawing(vec![far, near], Vec::new());
    // The sizes, a width of 0.3 cm on lines of 0 and of 0.1 cm, and one of 1 cm.
    assert_eq!([end_size(&doc, Some("0.3cm"), Some(0.0), 0), end_size(&doc, Some("0.3cm"), None, 42)], [Some(4), Some(0)]);
    assert_eq!([end_size(&doc, None, Some(0.0), 42), end_size(&doc, None, Some(0.0), 41)], [Some(6), Some(6)], "the width of a style above");
    assert_eq!(end_size(&doc, None, Some(0.0), 0), end_size(&doc, Some("0.2cm"), Some(0.0), 0), "no width is 0.2 cm");
    assert_eq!(end_size(&doc, Some("0cm"), Some(0.0), 42), None, "a marker of no width is not drawn");
}

/// A style above can name the marker. A reader gives the line a size of its own where the line's own style says how wide the marker is, and for another program's marker also where it says the weight.
#[test]
fn a_marker_that_a_style_above_names_has_the_size_that_the_line_s_own_style_makes_of_it() {
    let foreign = sheet(41, 0, &[("EndArrow", 13.0)], &[("draw:marker-end", "Tip")]);
    let ours = sheet(42, 0, &[("EndArrow", 13.0)], &[]);
    let none = sheet(43, 0, &[("EndArrow", 0.0)], &[]);
    let doc = drawing(vec![foreign, ours, none], Vec::new());
    let wide = |sheet: u32, width: Option<&str>, weight: Option<f64>| end_read(&doc, None, width, weight, sheet);
    let named = |width: Option<&str>, weight: Option<f64>| end_size(&doc, width, weight, 0);
    for weight in [0.0, 0.1 / 2.54] {
        assert_eq!(wide(41, Some("0.3cm"), Some(weight)), named(Some("0.3cm"), Some(weight)), "{weight}");
        assert_eq!(wide(42, Some("0.3cm"), Some(weight)), named(Some("0.3cm"), Some(weight)), "{weight}");
        assert_eq!(wide(41, None, Some(weight)), named(None, Some(weight)), "{weight}: 0.2 cm");
        assert_eq!(wide(42, None, Some(weight)), None, "{weight}: the size of the style above");
        assert_eq!(wide(43, Some("0.3cm"), Some(weight)), None, "{weight}: no marker");
        assert_eq!(
            end_read(&doc, Some("DiaCraft_20_end_20_13"), Some("0.3cm"), Some(weight), 41),
            None,
            "{weight}: its width is written for the size"
        );
        assert_eq!(end_read(&doc, Some(""), Some("0.3cm"), Some(weight), 41), None, "{weight}: the line has no end");
    }
    assert_eq!(wide(41, None, None), None, "a line that says nothing of its end or its weight");
}
