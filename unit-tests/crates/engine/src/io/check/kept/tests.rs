use diacraft_doc::RawNode;

use super::*;

fn held(group: HeldGroup, attrs: &[(&str, &str)]) -> Held {
    Held { group, stamp: None, attrs: RawAttrs::from_pairs(attrs.iter().copied()), kept: Passthrough::new() }
}

fn meter() -> Meter {
    Meter::new(u64::MAX)
}

fn nodes(texts: &[&str]) -> Passthrough {
    Passthrough::from_nodes(texts.iter().map(|t| diacraft_doc::Placed { after: 0, node: RawNode::Text(std::sync::Arc::from(*t)) }).collect())
}

#[test]
fn attributes_that_are_in_the_file_with_more_beside_them_are_kept() {
    let before = RawAttrs::from_pairs([("a", "1")]);
    assert!(attrs_kept(&before, &RawAttrs::from_pairs([("b", "2"), ("a", "1")]), &meter()));
    assert!(!attrs_kept(&before, &RawAttrs::from_pairs([("a", "2")]), &meter()));
    assert!(!attrs_kept(&before, &RawAttrs::new(), &meter()));
    assert!(attrs_kept(&RawAttrs::new(), &RawAttrs::new(), &meter()));
}

#[test]
fn nodes_in_the_same_order_are_kept_in_linear_steps_and_in_another_order_are_paid_for_first() {
    let (before, after) = (nodes(&["a", "b", "c"]), nodes(&["a", "x", "b", "c"]));
    let linear = Meter::new(u64::MAX);
    assert!(nodes_kept(&before, &after, &linear));
    assert_eq!(linear.steps(), 7, "one pass over both lists");
    let shuffled = Meter::new(u64::MAX);
    assert!(nodes_kept(&before, &nodes(&["c", "b", "a"]), &shuffled), "in another order they are still kept");
    assert_eq!(shuffled.steps(), 6 + 9, "the pass, and then the product, charged before the matching");
    assert!(!nodes_kept(&before, &nodes(&["c", "b"]), &meter()));
}

/// The `draw:glue-point` elements a line kept of its file are written again from its rows, whose numbers they name: a row's own, or the one four past it. One that names no row is asked for, and so is
/// every one of a shape with a box, whose rows hold their elements.
#[test]
fn a_glue_point_of_a_line_is_told_by_the_number_of_its_row() {
    let element = |id: &str| {
        let attrs = RawAttrs::from_pairs([("draw:id", id), ("svg:x", "1cm")]);
        diacraft_doc::Placed { after: 0, node: RawNode::Element(RawElement { name: "draw:glue-point".into(), attrs, children: Vec::new() }) }
    };
    let kept = Kept { raw: RawAttrs::new(), kept: Passthrough::from_nodes(["0", "4", "5", "9", "none"].map(element).to_vec()) };
    let mut sheet = Sheet::default();
    let mut points = diacraft_doc::Section::new("Connection", None);
    points.rows = (0..2).map(|ix| std::sync::Arc::new(diacraft_doc::Row { ix: Some(ix), del: ix == 1, ..diacraft_doc::Row::default() })).collect();
    sheet.sections.push(std::sync::Arc::new(points));
    let left = |sheet: &Sheet| without_row_glue_points(&kept, sheet, &meter()).kept.len();
    assert_eq!(left(&sheet), 5, "a shape with a box");
    sheet.cells.insert(diacraft_doc::CellName::new("BeginX"), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("0")));
    assert_eq!(left(&sheet), 3, "the row 0 is named by 0 and by 4; the row 1 is deleted");
    assert_eq!(without_row_glue_points(&kept, &sheet, &Meter::new(1)).kept.len(), 5, "with no room to look, everything is asked for");
}

#[test]
fn a_comparison_past_its_budget_answers_kept_and_leaves_the_walk_to_stop() {
    let meter = Meter::new(8);
    // The product of the two lists is more than the budget has left: no matching is done, and nothing is said to differ.
    assert!(nodes_kept(&nodes(&["a", "b", "c"]), &nodes(&["c", "b", "x"]), &meter));
    assert!(meter.exhausted());
    let meter = Meter::new(3);
    assert!(attrs_kept(&RawAttrs::from_pairs([("a", "1"), ("b", "2")]), &RawAttrs::from_pairs([("a", "9"), ("b", "2")]), &meter));
    assert!(meter.exhausted());
    assert_eq!(held_lost(&[held(HeldGroup::LineEnds, &[])], &vec![held(HeldGroup::Fill, &[]); 5], &Meter::new(2)), 0);
}

#[test]
fn a_held_value_is_in_the_file_once_for_each_time_it_was_held_and_is_told_by_its_group() {
    let line_end = held(HeldGroup::LineEnds, &[("draw:marker-start", "m1")]);
    let gradient = held(HeldGroup::Fill, &[("draw:fill", "gradient"), ("draw:fill-gradient-name", "g1")]);
    let hatch = held(HeldGroup::Fill, &[("draw:fill", "hatch")]);
    let twin = held(HeldGroup::Geometry, &[]);
    let m = meter();
    assert_eq!(held_lost(&[line_end.clone(), gradient.clone()], &[gradient.clone(), line_end.clone()], &m), 0);
    assert_eq!(
        held_lost(&[line_end.clone(), gradient.clone(), hatch], std::slice::from_ref(&line_end), &m),
        Class::Gradients.bit() | Class::StyleContent.bit()
    );
    assert_eq!(held_lost(&[twin.clone(), twin.clone()], std::slice::from_ref(&twin), &m), Class::Geometry.bit(), "two held, one back");
    assert_eq!(held_lost(&[line_end], &[], &m), Class::LineEnds.bit());
    let hyperlink = held(HeldGroup::Link, &[("xlink:href", "http://example.org")]);
    assert_eq!(held_lost(std::slice::from_ref(&hyperlink), std::slice::from_ref(&hyperlink), &m), 0);
    assert_eq!(held_lost(&[hyperlink], &[], &m), Class::Hyperlinks.bit());
}

#[test]
fn only_a_held_value_that_spells_the_cells_is_passed_over_for_them() {
    for spelling in [
        held(HeldGroup::Frame, &[("svg:x1", "1cm"), ("svg:y2", "2cm")]),
        held(HeldGroup::Geometry, &[("svg:viewBox", "0 0 1 1"), ("svg:d", "M 0 0")]),
    ] {
        assert!(spells_the_cells(&spelling), "{spelling:?}");
    }
    for other in [
        held(HeldGroup::Frame, &[("draw:layer", "layout")]),
        held(HeldGroup::Frame, &[("svg:x", "1cm"), ("draw:layer", "layout")]),
        held(HeldGroup::Frame, &[]),
        held(HeldGroup::Geometry, &[("draw:corner-radius", "1cm")]),
        held(HeldGroup::Geometry, &[]),
        held(HeldGroup::Glue, &[("svg:x", "1cm")]),
    ] {
        assert!(!spells_the_cells(&other), "{other:?}");
    }
}

/// The record of a custom shape's element, which held a bare paragraph.
#[test]
fn the_words_of_a_shape_stand_in_place_of_the_empty_paragraph_its_element_held() {
    let element = |name: &str, children: Vec<RawNode>| RawElement { name: std::sync::Arc::from(name), attrs: RawAttrs::new(), children };
    let record = |children: Vec<RawNode>| {
        let node = RawNode::Element(element("draw:custom-shape", children));
        Held { kept: Passthrough::from_nodes(vec![Placed { after: 0, node }]), ..held(HeldGroup::Geometry, &[]) }
    };
    let bare = [record(vec![RawNode::Element(element("text:p", Vec::new()))])];
    let written = [record(Vec::new())];
    let mut shape = Shape::new(1);
    let lost = |shape: &Shape, found: &[Held]| {
        let of = |values| without_bare_paragraph(Cow::Borrowed(values), shape, &meter());
        held_lost(&of(&bare), &of(found), &meter())
    };
    assert_eq!(lost(&shape, &written), Class::Geometry.bit(), "a shape of no words asks for its empty paragraph");
    shape.text = Some(std::sync::Arc::new(Text { parts: vec![TextPart::Chars("quay".into())], ..Text::default() }));
    assert_eq!(lost(&shape, &written), 0, "an element that holds the words");
    assert_eq!(lost(&shape, &bare), 0, "a file that carries the record as it was");
}

#[test]
fn the_formatting_of_as_many_paragraphs_is_asked_for_as_a_text_has_and_held() {
    let chars = |text: &str| TextPart::Chars(text.into());
    for (parts, wanted) in [
        (vec![], 1),
        (vec![chars("ebb")], 1),
        (vec![chars("\n")], 2),
        (vec![chars("ebb\r\nflood\rslack\n")], 4),
        (vec![chars("ebb\r"), TextPart::Cp(1), chars("\nflood")], 2),
        (vec![chars("on "), TextPart::Fld { ix: 0, text: "1\n2".into() }], 2),
    ] {
        let text = Text { parts, ..Text::default() };
        assert_eq!(paragraphs_asked(9, &text), wanted, "{:?}", text.parts);
        assert_eq!(paragraphs_asked(1, &text), 1, "{:?}", text.parts);
    }
}

/// A shape that holds no shadow cell takes its shadow from its master, its style sheet or its page, and a save writes the one it shows now: the shadow the file said before is not asked for. The one that
/// the shape's own cells say is, and so is any other value.
#[test]
fn the_shadow_a_shape_takes_from_another_sheet_is_not_asked_for() {
    let values = [held(HeldGroup::Shadow, &[("draw:shadow", "visible")]), held(HeldGroup::Line, &[("draw:stroke-linejoin", "round")])];
    let asked = |shape: &Shape| without_followed_shadow(Cow::Borrowed(&values), shape, &meter()).iter().map(|held| held.group).collect::<Vec<_>>();
    let mut shape = Shape::new(1);
    assert_eq!(asked(&shape), [HeldGroup::Line]);
    let sheet = std::sync::Arc::make_mut(&mut shape.sheet);
    for name in ["ShdwPattern", "ShapeShdwType"] {
        sheet.cells.insert(diacraft_doc::CellName::new(name), diacraft_doc::Cell::constant(diacraft_doc::Value::from_text("1")));
    }
    assert_eq!(asked(&shape), [HeldGroup::Shadow, HeldGroup::Line]);
}

/// What the writer makes of an outline from the cells is taken out of the geometry element, and nothing else of it, of the element beside it or of an element of another name.
#[test]
fn the_path_is_taken_out_of_the_geometry_element_and_the_rest_is_asked_for() {
    let element = |name: &str, attrs: &[(&str, &str)]| {
        let children = vec![RawNode::Text("child".into())];
        Placed { after: 0, node: RawNode::Element(RawElement { name: name.into(), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children }) }
    };
    let path = [("svg:viewBox", "0 0 21600 21600"), ("draw:type", "non-primitive"), ("draw:enhanced-path", "M 0 0 N"), ("draw:glue-points", "0 0")];
    let rest = [("draw:modifiers", "5"), ("draw:extrusion", "true"), ("ext:note", "kept")];
    let kept = |of: &[(&str, &str)]| Kept {
        raw: RawAttrs::from_pairs([("draw:type", "kept")]),
        kept: Passthrough::from_nodes(vec![element("draw:enhanced-geometry", of), element("svg:title", &path)]),
    };
    let whole = kept(&[&path[..], &rest[..]].concat());
    assert_eq!(without_path_attributes(&whole, &meter()), kept(&rest));
    assert_eq!(without_path_attributes(&kept(&rest), &meter()), kept(&rest));
    assert_eq!(without_path_attributes(&whole, &Meter::new(1)), whole, "with no room to look, everything is asked for");
}
