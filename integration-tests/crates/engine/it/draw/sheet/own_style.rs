//! A style given to a shape of a stencil goes before what its master holds: by command, with the formatting kept or not, changed, deleted and undone. A command
//! that makes an instance gives it no link, for a link would hide what its master holds.

use diacraft_doc::{CellAddr, Document, Links, Owner, Resolver, RowKey, SheetRef, Source};
use diacraft_engine::Session;
use diacraft_engine::theme::theme_style_id;
use diacraft_render::View;
use serde_json::{Value, json};

use crate::draw::copy::clip_shapes::fragment_of;
use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::io::formats::drawiofile::drawio_library::{file_of, lab};
use crate::support::native_common::{Dir, opened};
use crate::{blank_session, run, snapshot};

const POINT: f64 = 1.0 / 72.0;

/// The number that shape `id` of page 1 reads at `addr`, in points.
pub(crate) fn points(d: &Document, id: u32, addr: &CellAddr) -> f64 {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id}"));
    let found = Resolver::new(d).resolve(&SheetRef::Shape(at), addr).and_then(|found| found.value.cell);
    let number = found.and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number);
    (number.unwrap_or_else(|| panic!("shape {id} reads no number at {addr:?}")) / POINT * 1.0e6).round() / 1.0e6
}

pub(crate) fn weight(d: &Document, id: u32) -> f64 {
    points(d, id, &CellAddr::direct("LineWeight"))
}

pub(crate) fn letters(d: &Document, id: u32) -> f64 {
    points(d, id, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size"))
}

pub(crate) fn links(d: &Document, id: u32) -> Links {
    d.shape(&d.find_shape(Owner::Page(1), id).unwrap()).unwrap().sheet.links
}

/// Whether shape `id` holds the cell itself, by a formula or a value of its own.
pub(crate) fn holds(d: &Document, id: u32, addr: &CellAddr) -> bool {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    matches!(d.shape(&at).unwrap().sheet.lookup(addr), diacraft_doc::Lookup::Found(_))
}

/// Page 1 of the drawing, drawn.
pub(crate) fn drawn(d: &Document) -> Vec<u8> {
    let view = View::fit_page(d, 1, 60.0).expect("the page has a size");
    crate::support::untimed::renderer().render(d, 1, &view).rgba_premul
}

/// A style on the root with a red line of 6 pt and letters of 24 pt.
pub(crate) fn heavy(s: &mut Session) -> u32 {
    heavy_named(s, "Heavy")
}

fn heavy_named(s: &mut Session, name: &str) -> u32 {
    let looks = json!({ "name": name, "shape_format": { "weight": 6.0, "line": "#FF0000" }, "text_format": { "size": 24 } });
    id_of(&run(s, "style.add", looks))
}

pub(crate) fn give(s: &mut Session, style: u32, ids: &[u32], preserve: bool) -> Value {
    run(s, "style.apply", json!({ "id": style, "ids": ids, "page": 1, "preserve": preserve }))
}

fn all(style: u32) -> Links {
    Links { line: Some(style), fill: Some(style), text: Some(style) }
}

#[test]
fn a_stencils_shape_takes_the_weight_and_the_letters_of_the_style_it_is_given() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let (thin, small) = (weight(doc(&s), shape), letters(doc(&s), shape));
    assert!(thin < 1.0 && small < 24.0, "the master's: {thin} pt, {small} pt");
    let style = heavy(&mut s);
    let before = snapshot(&s);
    give(&mut s, style, &[shape], false);
    let d = doc(&s);
    assert_eq!((links(d, shape), weight(d, shape), letters(d, shape)), (all(style), 6.0, 24.0));
    assert!(!holds(d, shape, &CellAddr::direct("LineWeight")), "the shape holds nothing of it");
    assert!(!holds(d, shape, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")));
    let after = snapshot(&s);
    run(&mut s, "edit.undo", json!({}));
    assert!(s.document() == before.document.as_ref(), "one step takes it back, to the bit");
    run(&mut s, "edit.redo", json!({}));
    assert!(s.document() == after.document.as_ref(), "and one gives it again");
}

/// What the shape shows from a plain value of its master is its own then, and what it holds itself stays.
#[test]
fn a_style_given_with_the_formatting_kept_leaves_what_the_master_holds_as_a_value_and_what_the_shape_holds() {
    let mut s = blank_session();
    let plain = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let formatted = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    run(&mut s, "shape.format", json!({ "ids": [formatted], "page": 1, "weight": 2.0 }));
    let small = letters(doc(&s), plain);
    let style = heavy(&mut s);
    give(&mut s, style, &[plain, formatted], true);
    let d = doc(&s);
    assert_eq!((letters(d, plain), letters(d, formatted)), (small, small));
    assert!(holds(d, plain, &CellAddr::in_row("Character", None, RowKey::Ix(0), "Size")), "the size is the shape's own");
    assert_eq!(weight(d, formatted), 2.0, "the shape's own weight stays");
    assert_eq!((links(d, plain), links(d, formatted)), (all(style), all(style)));
}

#[test]
fn a_change_of_the_style_reaches_the_shapes_that_have_it() {
    let mut s = blank_session();
    let [given, bare] = [3.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 3.0));
    let thin = weight(doc(&s), bare);
    let style = heavy(&mut s);
    give(&mut s, style, &[given], false);
    run(&mut s, "style.set", json!({ "id": style, "shape_format": { "weight": 3.0 } }));
    assert_eq!((weight(doc(&s), given), weight(doc(&s), bare)), (3.0, thin));
}

/// The value that shape `id` reads for the cell `name`, and the `ID` of the style that says it.
pub(crate) fn said_by(d: &Document, id: u32, name: &str) -> (Option<String>, Option<u32>) {
    let at = d.find_shape(Owner::Page(1), id).unwrap();
    let resolver = Resolver::new(d);
    let found = resolver.resolve(&SheetRef::Shape(at), &CellAddr::direct(name)).unwrap();
    let style = if let Source::Style { id, .. } = &found.formula.source { Some(*id) } else { None };
    (found.value.cell.and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned()), style)
}

/// The links go to the style that the deleted one was based on, and No Style goes before the master as any style does.
#[test]
fn a_shape_whose_style_is_deleted_is_on_no_style_and_has_not_its_masters_look() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let style = heavy(&mut s);
    let dropped = weight(doc(&s), shape);
    give(&mut s, style, &[shape], false);
    run(&mut s, "style.delete", json!({ "id": style }));
    let d = doc(&s);
    assert_eq!(links(d, shape), all(0));
    let of_the_root =
        d.style(0).unwrap().sheet.cell("LineWeight").and_then(|cell| cell.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
    assert!((weight(d, shape) - of_the_root / POINT).abs() < 1.0e-6, "{}", weight(d, shape));
    assert_ne!(weight(d, shape), dropped);
    assert_eq!(said_by(d, shape, "FillForegnd").1, Some(0));
}

/// A style that includes the fill and names none ends at No Style, whose fill it gives.
#[test]
fn a_style_that_includes_a_fill_and_names_none_takes_the_fill_of_the_theme_away() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let [given, bare] = [3.0, 6.0].map(|x| drop_shape(&mut s, "rectangle", x, 3.0));
    let style = heavy(&mut s);
    give(&mut s, style, &[given], false);
    let d = doc(&s);
    let of_the_root = d.style(0).unwrap().sheet.cell("FillForegnd").and_then(|cell| cell.value.as_ref()).map(|value| value.text().to_owned());
    assert_eq!(said_by(d, given, "FillForegnd"), (of_the_root, Some(0)));
    assert_eq!(said_by(d, bare, "FillForegnd").1, theme_style_id(d), "the other has the theme's");
}

/// What a style includes, as the command takes it, and the links that it gives.
fn boxes(style: u32) -> [(&'static str, Links); 3] {
    let none = Links::default();
    [("line", Links { line: Some(style), ..none }), ("fill", Links { fill: Some(style), ..none }), ("text", Links { text: Some(style), ..none })]
}

/// Makes `style` include the family `only` and no other.
fn include_only(s: &mut Session, style: u32, only: &str) {
    let on = |name: &str| name == only;
    let params = json!({ "id": style, "includes_line": on("line"), "includes_fill": on("fill"), "includes_text": on("text") });
    run(s, "style.set", params);
}

#[test]
fn a_style_gives_a_link_for_each_family_that_it_includes_and_leaves_the_formatting_of_the_others() {
    let mut s = blank_session();
    let style = heavy(&mut s);
    for (only, wanted) in boxes(style) {
        include_only(&mut s, style, only);
        let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
        run(&mut s, "shape.format", json!({ "ids": [shape], "page": 1, "weight": 2.0, "fill": "#00FF00" }));
        run(&mut s, "text.format", json!({ "ids": [shape], "page": 1, "size": 14 }));
        give(&mut s, style, &[shape], false);
        let d = doc(&s);
        assert_eq!(links(d, shape), wanted, "{only}");
        assert_eq!(weight(d, shape), if only == "line" { 6.0 } else { 2.0 }, "{only}");
        assert_eq!(letters(d, shape), if only == "text" { 24.0 } else { 14.0 }, "{only}");
        assert_eq!(holds(d, shape, &CellAddr::direct("FillForegnd")), only != "fill", "{only}");
        // A style that leaves the family out has no part in the link that the shape has for it, given or deleted.
        let other = heavy_named(&mut s, &format!("Other {only}"));
        give(&mut s, other, &[shape], false);
        give(&mut s, style, &[shape], false);
        let merged = Links { line: wanted.line.or(Some(other)), fill: wanted.fill.or(Some(other)), text: wanted.text.or(Some(other)) };
        assert_eq!(links(doc(&s), shape), merged, "{only}");
    }
}

#[test]
fn a_deleted_style_that_left_the_fill_out_leaves_a_shape_that_had_no_link_for_it_with_none() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let style = heavy(&mut s);
    run(&mut s, "style.set", json!({ "id": style, "includes_fill": false }));
    give(&mut s, style, &[shape], false);
    assert_eq!(links(doc(&s), shape), Links { fill: None, ..all(style) });
    let fill = said_by(doc(&s), shape, "FillForegnd");
    run(&mut s, "style.delete", json!({ "id": style }));
    assert_eq!((links(doc(&s), shape), said_by(doc(&s), shape, "FillForegnd")), (Links { fill: None, ..all(0) }, fill));
}

/// A style based on another gives its shapes to that one, which the shape had no part in: its look is what it takes then.
#[test]
fn a_deleted_style_that_was_based_on_another_leaves_its_shapes_on_that_one() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let base = heavy(&mut s);
    let style = id_of(&run(&mut s, "style.add", json!({ "name": "Thin", "based_on": base, "shape_format": { "weight": 1.0 } })));
    give(&mut s, style, &[shape], false);
    assert_eq!((weight(doc(&s), shape), letters(doc(&s), shape)), (1.0, 24.0));
    run(&mut s, "style.delete", json!({ "id": style }));
    assert_eq!((links(doc(&s), shape), weight(doc(&s), shape)), (all(base), 6.0));
}

#[test]
fn the_members_of_a_group_of_a_stencil_each_take_the_style() {
    let mut s = blank_session();
    let group = drop_shape(&mut s, "uml-class.class", 4.0, 4.0);
    let style = heavy(&mut s);
    give(&mut s, style, &[group], false);
    let d = doc(&s);
    let at = d.find_shape(Owner::Page(1), group).unwrap();
    let members: Vec<u32> = d.shape(&at).unwrap().children.iter().filter(|member| !member.del).map(|member| member.id).collect();
    assert!(!members.is_empty());
    for member in members {
        assert_eq!((links(d, member), weight(d, member)), (all(style), 6.0), "member {member}");
    }
}

/// A dash is a pattern and a cap of the shape's own, and no style: nothing else of the master's line goes.
#[test]
fn a_dash_of_the_gallery_gives_no_link_and_leaves_the_rest_of_the_masters_line() {
    let mut s = blank_session();
    let shape = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let thin = weight(doc(&s), shape);
    run(&mut s, "shape.format", json!({ "ids": [shape], "page": 1, "dash_style": "reed-pulse" }));
    let d = doc(&s);
    assert_eq!((links(d, shape), weight(d, shape)), (Links::default(), thin));
}

/// The links of every instance of page 1 and of what is inside it, by the `ID` of the shape: those that have one.
fn linked_instances(d: &Document) -> Vec<(u32, Links)> {
    let mut found = Vec::new();
    let mut open: Vec<_> = d.page(1).unwrap().shapes.iter().map(|shape| (shape, false)).collect();
    while let Some((shape, inside)) = open.pop() {
        let of_a_master = shape.master.is_some() || (inside && shape.master_shape.is_some());
        if of_a_master && shape.sheet.links != Links::default() {
            found.push((shape.id, shape.sheet.links));
        }
        open.extend(shape.children.iter().map(|member| (member, inside || shape.master.is_some())));
    }
    found
}

#[test]
fn no_command_that_makes_an_instance_gives_it_a_link() {
    let mut s = blank_session();
    let first = drop_shape(&mut s, "rectangle", 2.0, 2.0);
    let group = drop_shape(&mut s, "uml-class.class", 5.0, 2.0);
    run(&mut s, "shape.duplicate", json!({ "page": 1, "ids": [first, group] }));
    run(&mut s, "edit.copy", json!({ "page": 1, "ids": [first, group] }));
    run(&mut s, "edit.paste", json!({ "page": 1 }));
    let to = drop_shape(&mut s, "circle", 8.0, 2.0);
    run(&mut s, "connector.add", json!({ "from": { "id": first }, "to": { "id": to } }));
    let drawn = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 6.0], [4.0, 7.0]] })));
    assert_ne!(links(doc(&s), drawn), Links::default(), "a drawn shape has links to the root");
    run(&mut s, "shape.change", json!({ "page": 1, "ids": [drawn, to], "master": "decision" }));
    assert_eq!(linked_instances(doc(&s)), Vec::new());
}

/// A group of instances made and taken apart, and a stencil's group taken apart.
#[test]
fn an_instance_that_goes_into_a_group_and_out_of_it_gets_no_link() {
    let mut s = blank_session();
    let ids = [2.0, 5.0].map(|x| drop_shape(&mut s, "rectangle", x, 2.0));
    let class = drop_shape(&mut s, "uml-class.class", 5.0, 6.0);
    let looks = ids.map(|id| (weight(doc(&s), id), letters(doc(&s), id)));
    let group = id_of(&run(&mut s, "shape.group", json!({ "page": 1, "ids": ids })));
    assert_eq!(linked_instances(doc(&s)), Vec::new(), "in a group");
    run(&mut s, "shape.ungroup", json!({ "page": 1, "ids": [group, class] }));
    assert_eq!(linked_instances(doc(&s)), Vec::new(), "and out of it");
    assert_eq!(ids.map(|id| (weight(doc(&s), id), letters(doc(&s), id))), looks);
}

/// A new drawing gets the masters with the shapes, on a page with a theme and on one without.
#[test]
fn an_instance_pasted_into_another_drawing_gets_no_link() {
    for theme in [None, Some("tidepool")] {
        let mut s = blank_session();
        let ids = [("rectangle", 2.0), ("uml-class.class", 5.0), ("cube", 8.0)].map(|(master, x)| drop_shape(&mut s, master, x, 2.0));
        run(&mut s, "edit.copy", json!({ "page": 1, "ids": ids }));
        let bytes = fragment_of(&s);
        let mut s = blank_session();
        s.receive_clipboard(diacraft_engine::ClipboardOffer::Shapes(&bytes)).expect("the shapes are read");
        if let Some(theme) = theme {
            run(&mut s, "theme.apply", json!({ "theme": theme }));
        }
        run(&mut s, "edit.paste", json!({ "page": 1 }));
        assert!(doc(&s).page(1).unwrap().shapes.len() >= 3, "{theme:?}: the class brings its rows");
        assert_eq!(linked_instances(doc(&s)), Vec::new(), "{theme:?}");
    }
}

/// The drawings of a data graphic, and the nodes of a diagram that is no drawing of ours.
#[test]
fn an_instance_that_a_data_graphic_or_an_opened_diagram_makes_has_no_link() {
    let mut s = blank_session();
    let host = drop_shape(&mut s, "rectangle", 3.0, 3.0);
    let said = run(&mut s, "data_graphic.apply", json!({ "design": "cove-signal", "ids": [host] }));
    assert_eq!(linked_instances(doc(&s)), Vec::new(), "{said}");

    let dir = Dir::new();
    let nodes = b"flowchart TD\nA[Start] --> B{Decide}\nB --> C([End])".to_vec();
    let of_a_library = file_of(&lab("note", "shape=mxgraph.flowchart.annotation_1;html=1;", "Words", 100.0, 100.0, 50.0, 100.0));
    for (name, bytes) in [("flow.mmd", nodes), ("library.drawio", of_a_library)] {
        let read = opened(&dir.write(name, &bytes));
        let page = doc(&read).pages.get(0).unwrap();
        assert!(page.shapes.iter().any(|shape| shape.master.is_some()), "{name}: a shape is an instance");
        assert!(page.shapes.iter().filter(|shape| shape.master.is_some()).all(|shape| shape.sheet.links == Links::default()), "{name}");
    }
}

/// A shape drawn on a page with a theme follows the theme by links of its own. Changed to a shape of a stencil, it has what the new master holds and the theme's colors.
#[test]
fn a_drawn_shape_of_a_themed_page_that_is_changed_shows_what_its_new_master_holds() {
    let mut s = blank_session();
    run(&mut s, "theme.apply", json!({ "theme": "tidepool" }));
    let drawn_one = id_of(&run(&mut s, "shape.draw", json!({ "page": 1, "tool": "rectangle", "points": [[2.0, 2.0], [4.0, 3.0]] })));
    let changed = run(&mut s, "shape.change", json!({ "page": 1, "ids": [drawn_one], "master": "rectangle" }));
    let now = changed["renumbered"][0]["now"].as_u64().map_or(drawn_one, |id| u32::try_from(id).unwrap());
    let dropped = drop_shape(&mut s, "rectangle", 6.0, 3.0);
    let d = doc(&s);
    assert_eq!((weight(d, now), letters(d, now)), (weight(d, dropped), letters(d, dropped)));
}
