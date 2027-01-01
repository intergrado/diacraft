use diacraft_container::Work;
use diacraft_doc::{RawAttrs, RawElement, RawNode};

use super::*;
use crate::ext::fingerprint::{Fp, kept_outline_fp};
use crate::limits::Limits;

const HEAD: &str =
    r#"xmlns:draw="urn:oasis:names:tc:opendocument:xmlns:drawing:1.0" xmlns:svg="urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0""#;
const DRAW: &str = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
const SVG: &str = "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0";

/// The fingerprint of the outline of the root element of `xml` as `kind` reads it.
fn fp(xml: &str, kind: OutlineKind) -> Option<Fp> {
    let limits = Limits::default();
    let tree = diacraft_container::xml::parse_counted(xml.as_bytes(), &limits.container.xml, &mut Work::default()).unwrap();
    let mut names = Names::default();
    let mark = names.enter(&tree);
    let mut r = Reader::new(&limits);
    let made = outline_of(&mut r, &mut names, &tree, kind).unwrap();
    names.leave(mark);
    made.map(|parts| parts.whole)
}

/// A custom shape whose geometry element holds `children`.
fn custom(children: &str) -> Option<Fp> {
    fp(
        &format!(
            r#"<draw:custom-shape {HEAD}><draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 Z N">{children}</draw:enhanced-geometry></draw:custom-shape>"#
        ),
        OutlineKind::Custom,
    )
}

/// The equations of the geometry are part of its outline: the name and the formula of each, in order; a removed one, a changed one and a swapped pair are other outlines.
#[test]
fn an_equation_changed_removed_or_moved_is_another_outline() {
    let two = r#"<draw:equation draw:name="f0" draw:formula="$0 +1"/><draw:equation draw:name="f1" draw:formula="?f0 *2"/>"#;
    let same = custom(two);
    assert!(same.is_some() && same == custom(two));
    assert_ne!(same, custom(r#"<draw:equation draw:name="f0" draw:formula="$0 +1"/>"#), "one removed");
    assert_ne!(same, custom(""), "all removed");
    assert_ne!(same, custom(&two.replace("?f0 *2", "?f0 *3")), "a formula");
    assert_ne!(same, custom(&two.replace(r#"draw:name="f1""#, r#"draw:name="f2""#)), "a name");
    let swapped = r#"<draw:equation draw:name="f1" draw:formula="?f0 *2"/><draw:equation draw:name="f0" draw:formula="$0 +1"/>"#;
    assert_ne!(same, custom(swapped), "the order");
    // An element that is no equation, and another attribute of an equation, are not part of it.
    assert_eq!(same, custom(&format!(r#"<draw:other draw:name="x"/>{two}"#)));
    assert_eq!(same, custom(&two.replace(r#"draw:name="f0""#, r#"draw:name="f0" draw:note="n""#)));
}

/// The handles of the geometry are part of its outline: each one's attributes (in any order of writing), its removal, and a change of one value.
#[test]
fn a_handle_changed_or_removed_is_another_outline() {
    let one = r#"<draw:handle draw:handle-position="$0 top" draw:handle-range-x-minimum="0"/>"#;
    let same = custom(one);
    assert!(same.is_some() && same == custom(one));
    assert_ne!(same, custom(""), "removed");
    assert_ne!(same, custom(&one.replace("$0 top", "$0 bottom")), "a value");
    assert_ne!(same, custom(&format!("{one}{one}")), "another handle");
    assert_ne!(same, custom(r#"<draw:handle draw:handle-position="$0 top"/>"#), "an attribute removed");
    assert_eq!(
        same,
        custom(r#"<draw:handle draw:handle-range-x-minimum="0" draw:handle-position="$0 top"/>"#),
        "the attributes are told by name, not by the order they are written in"
    );
    // A handle is not an equation: the same attributes on an equation make another outline.
    assert_ne!(custom(one), custom(&one.replace("draw:handle", "draw:equation")));
}

/// A path is read by its `svg:d` and a polygon by its `draw:points`, and each by its view box; the other's attribute is no part of the outline.
#[test]
fn a_path_is_read_by_its_d_and_a_polygon_by_its_points() {
    let shape = |d: &str, points: &str, view_box: &str| format!(r#"<draw:path {HEAD} svg:d="{d}" draw:points="{points}" svg:viewBox="{view_box}"/>"#);
    let path = |d: &str, points: &str, view_box: &str| fp(&shape(d, points, view_box), OutlineKind::Path);
    let points = |d: &str, points: &str, view_box: &str| fp(&shape(d, points, view_box), OutlineKind::Points);
    let base = ("M 0 0", "0,0 1,1", "0 0 9 9");
    assert!(path(base.0, base.1, base.2).is_some());
    assert_eq!(path(base.0, base.1, base.2), path(base.0, "5,5 6,6", base.2), "a path is no polygon: its points are not read");
    assert_ne!(path(base.0, base.1, base.2), path("M 1 1", base.1, base.2), "its d is");
    assert_ne!(path(base.0, base.1, base.2), path(base.0, base.1, "0 0 8 8"), "its view box is");
    assert_eq!(points(base.0, base.1, base.2), points("M 9 9", base.1, base.2), "a polygon is no path: its d is not read");
    assert_ne!(points(base.0, base.1, base.2), points(base.0, "5,5 6,6", base.2), "its points are");
    assert_ne!(points(base.0, base.1, base.2), points(base.0, base.1, "0 0 8 8"), "its view box is");
    assert_ne!(path(base.0, base.1, base.2), points(base.0, base.1, base.2), "the kinds are not each other");
}

/// A custom shape with no geometry element has no outline; the work is charged for each element looked at and for each attribute of a handle.
#[test]
fn a_custom_shape_with_no_geometry_has_no_outline_and_the_elements_looked_at_are_charged() {
    assert_eq!(fp(&format!(r#"<draw:custom-shape {HEAD}><draw:other/></draw:custom-shape>"#), OutlineKind::Custom), None);
    // The items the work counts for a shape made of `before` (elements ahead of the geometry) and `inside` (its children).
    let cost = |before: &str, inside: &str| {
        let limits = Limits::default();
        let xml = format!(
            r#"<draw:custom-shape {HEAD}>{before}<draw:enhanced-geometry svg:viewBox="0 0 1 1">{inside}</draw:enhanced-geometry></draw:custom-shape>"#
        );
        let tree = diacraft_container::xml::parse_counted(xml.as_bytes(), &limits.container.xml, &mut Work::default()).unwrap();
        let mut names = Names::default();
        let mark = names.enter(&tree);
        let mut r = Reader::new(&limits);
        assert!(outline_of(&mut r, &mut names, &tree, OutlineKind::Custom).unwrap().is_some());
        names.leave(mark);
        r.report.work.items
    };
    let base = cost("", "");
    assert_eq!(cost("<draw:other/>", "") - base, 1, "an element looked at before the geometry is an item");
    assert_eq!(cost("<draw:other/><draw:other/>", "") - base, 2);
    assert_eq!(
        cost("", r#"<draw:equation draw:name="a" draw:formula="1"/>"#) - base,
        1,
        "a child of the geometry is an item (its attributes are not)"
    );
    assert_eq!(cost("", r#"<draw:handle draw:a="1"/>"#) - cost("", "<draw:other/>"), 1, "a handle's one attribute is an item");
    assert_eq!(cost("", r#"<draw:handle draw:a="1" draw:b="2" draw:c="3"/>"#) - cost("", "<draw:other/>"), 3, "and each of three is");
}

/// The bytes a custom outline hashes are charged before they are: the path, the view box, the type, the modifiers, each equation's text and
/// each attribute of a handle, at one item for [`ITEM_BYTES`] bytes.
#[test]
fn the_bytes_a_custom_outline_hashes_are_charged_before_they_are() {
    use crate::read::ITEM_BYTES;
    let cost = |attrs: &str, children: &str| {
        let limits = Limits::default();
        let xml = format!(
            r#"<draw:custom-shape {HEAD}><draw:enhanced-geometry svg:viewBox="0 0 1 1" {attrs}>{children}</draw:enhanced-geometry></draw:custom-shape>"#
        );
        let tree = diacraft_container::xml::parse_counted(xml.as_bytes(), &limits.container.xml, &mut Work::default()).unwrap();
        let mut names = Names::default();
        let mark = names.enter(&tree);
        let mut r = Reader::new(&limits);
        assert!(outline_of(&mut r, &mut names, &tree, OutlineKind::Custom).unwrap().is_some());
        names.leave(mark);
        r.report.work.items
    };
    let base = cost("", "");
    let block = "x".repeat(ITEM_BYTES * 64);
    for (what, attrs, children) in [
        ("the path", format!(r#"draw:enhanced-path="{block}""#), String::new()),
        ("the type", format!(r#"draw:type="{block}""#), String::new()),
        ("the modifiers", format!(r#"draw:modifiers="{block}""#), String::new()),
        ("an equation's formula", String::new(), format!(r#"<draw:equation draw:name="a" draw:formula="{block}"/>"#)),
        ("a handle's attribute", String::new(), format!(r#"<draw:handle draw:v="{block}"/>"#)),
    ] {
        let grown = cost(&attrs, &children) - cost("", &children.replace(&block, ""));
        assert_eq!(grown, 64, "{what}: the bytes are 64 items' worth");
    }
    assert!(base > 0);
}

/// **A shadow is judged by what the shape's own style says of it**, an attribute that the style above it says as well among it, and by what a read leaves of that for the shape: DiaCraft's data that a
/// save stamped with either holds, and none that was stamped with another shadow.
#[test]
fn a_shadow_that_the_style_above_says_as_well_is_judged_by_what_the_shapes_own_style_says() {
    let sheet = |cells: &[(&str, &str)]| {
        let mut sheet = Sheet::default();
        for (name, value) in cells {
            sheet.cells.insert(diacraft_doc::CellName::new(name), Cell::constant(diacraft_doc::Value::from_text(value)));
        }
        sheet
    };
    let own = sheet(&[
        ("ShdwPattern", "0"),
        ("ShdwForegnd", "#808080"),
        ("ShdwForegndTrans", "0.6"),
        ("ShapeShdwOffsetX", "0.1"),
        ("ShapeShdwOffsetY", "-0.1"),
    ]);
    let left = sheet(&[("ShapeShdwOffsetX", "0.1")]);
    let other = sheet(&[("ShdwPattern", "1"), ("ShdwForegnd", "#112233"), ("ShdwForegndTrans", "0.3"), ("ShapeShdwOffsetX", "0.2")]);
    let mut local = Out::default();
    local.said.shadow = Some(own.clone());
    for name in crate::ext::fingerprint::SHADOW_CELLS {
        let said = said_of(name, &left, &local);
        assert_eq!(said.own, shadow_fp(name, &own), "{name}");
        assert!(said.holds(shadow_fp(name, &own)) && said.holds(shadow_fp(name, &left)), "{name}");
        assert!(!said.holds(shadow_fp(name, &other)), "{name}");
        // A style with no data of DiaCraft's is not asked for what it says itself.
        assert_eq!(said_of(name, &left, &Out::default()).own, shadow_fp(name, &left), "{name}");
    }
}

/// What the place where an element is written binds: the usual prefixes, and `d` and `s` for the same namespaces.
fn bound(prefix: &str) -> Option<String> {
    match prefix {
        "draw" | "d" => Some(DRAW.to_owned()),
        "svg" | "s" => Some(SVG.to_owned()),
        "other" => Some("urn:example:other".to_owned()),
        _ => None,
    }
}

/// The outline that the writer says of the geometry element `text`, and the one that the reader makes of a shape that holds it.
fn both(text: &str) -> (Option<Fp>, Option<Fp>) {
    let limits = Limits::default();
    let shape = format!(
        r#"<draw:custom-shape xmlns:draw="{DRAW}" xmlns:d="{DRAW}" xmlns:svg="{SVG}" xmlns:s="{SVG}" xmlns:other="urn:example:other">{text}</draw:custom-shape>"#
    );
    let tree = diacraft_container::xml::parse_counted(shape.as_bytes(), &limits.container.xml, &mut Work::default()).unwrap();
    let mut names = Names::default();
    let mark = names.enter(&tree);
    let mut r = Reader::new(&limits);
    let read = outline_of(&mut r, &mut names, &tree, OutlineKind::Custom).unwrap().map(|parts| parts.whole);
    names.leave(mark);
    let held = diacraft_sheetxml::passthrough::raw_element(tree.elements().next().unwrap());
    (kept_outline_fp(&held, bound, &mut 0), read)
}

/// The stamp of DiaCraft's data and the reader's judgement of it are of one outline, whatever the element says and however it names it.
#[test]
fn a_geometry_element_written_as_it_was_has_the_outline_that_the_reader_finds() {
    let equations = r#"<draw:equation draw:name="f0" draw:formula="$0 +1"/><draw:equation draw:formula="?f0 *2" draw:name="f1"/>"#;
    let handle = r#"<draw:handle draw:handle-position="$0 top" other:more="1" plain="2" draw:handle-range-x-minimum="0"/>"#;
    for text in [
        r#"<draw:enhanced-geometry/>"#.to_owned(),
        r#"<draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:type="rectangle" draw:enhanced-path="M 0 0 L 10 0 Z N"/>"#.to_owned(),
        r#"<draw:enhanced-geometry svg:viewBox=" 0 0  10 10" draw:modifiers="5400" draw:mirror-horizontal="true" draw:enhanced-path="M 0 0 Z N"/>"#.to_owned(),
        format!(r#"<draw:enhanced-geometry svg:viewBox="0 0 10 10" draw:enhanced-path="M 0 0 Z N">{equations}{handle}{handle}</draw:enhanced-geometry>"#),
        // Another prefix for the same namespace, one that the element declares itself, and one that a child declares.
        r#"<d:enhanced-geometry s:viewBox="0 0 10 10" d:enhanced-path="M 0 0 Z N"/>"#.to_owned(),
        format!(r#"<g:enhanced-geometry xmlns:g="{DRAW}" xmlns:v="{SVG}" v:viewBox="0 0 10 10" g:enhanced-path="M 0 0 Z N"><g:handle g:handle-position="1 2"/></g:enhanced-geometry>"#),
        format!(r#"<draw:enhanced-geometry draw:enhanced-path="M 0 0 Z N"><h:equation xmlns:h="{DRAW}" h:name="f" h:formula="1"/></draw:enhanced-geometry>"#),
        // The same words in another namespace are no part of it, and of an attribute said under two prefixes the first is.
        r#"<draw:enhanced-geometry other:enhanced-path="M 1 1 Z N" enhanced-path="M 2 2 Z N"><other:equation draw:name="f"/></draw:enhanced-geometry>"#.to_owned(),
        r#"<draw:enhanced-geometry draw:type="rectangle" d:type="ellipse"/>"#.to_owned(),
    ] {
        let (written, read) = both(&text);
        assert!(read.is_some(), "{text}");
        assert_eq!(written, read, "{text}");
    }
}

/// An outline with a name of no known namespace is not guessed.
#[test]
fn a_geometry_element_with_a_name_of_no_known_namespace_has_no_outline() {
    let of = |attrs: &[(&str, &str)]| {
        let el = RawElement { name: "draw:enhanced-geometry".into(), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() };
        kept_outline_fp(&el, bound, &mut 0)
    };
    assert!(of(&[("draw:type", "rectangle")]).is_some());
    assert_eq!(of(&[("draw:type", "rectangle"), ("unknown:type", "ellipse")]), None);
}

/// However many names a kept element has, the place where it is written is asked once for each prefix, and each attribute and each node is counted.
#[test]
fn the_outline_of_a_kept_element_asks_for_each_prefix_once() {
    let many = 500;
    let declarations = (0..many).map(|n| (format!("xmlns:p{n}"), "urn:example:other".to_owned()));
    let attributes = (0..many).map(|n| (format!("p{n}:more"), "1".to_owned())).chain((0..many).map(|n| (format!("draw:more{n}"), "1".to_owned())));
    let handle = RawElement { name: "draw:handle".into(), attrs: RawAttrs::from_pairs([("draw:handle-position", "1 2")]), children: Vec::new() };
    let el = RawElement {
        name: "draw:enhanced-geometry".into(),
        attrs: RawAttrs::from_pairs(declarations.chain(attributes)),
        children: vec![RawNode::Element(handle); many],
    };
    let asked = std::cell::RefCell::new(Vec::new());
    let mut steps = 0;
    let uri_of = |prefix: &str| {
        asked.borrow_mut().push(prefix.to_owned());
        bound(prefix)
    };
    assert!(kept_outline_fp(&el, uri_of, &mut steps).is_some());
    assert_eq!(*asked.borrow(), ["draw"]);
    assert_eq!(steps, 5 * many);
}
