//! An end glued to a point of a shape that the page no longer holds: its formula names the number of the missing shape, and no other shape of the file may read under that number, or the end would be
//! glued to it. The first writing finds that out, and the file is written again with the numbers on the shapes that something names.

use std::sync::Arc;

use diacraft_doc::Document;
use diacraft_odg::Written;

use super::super::write_glue::glue_end;
use super::{JOINED, connector, joined};
use crate::package::flat::Flat;
use crate::support::drawing::Drawing;
use crate::write::plan::write_core::{Open, custom, open, open_bytes, part, real};

/// A place on the page for an end, centimetres from its lower left.
const PLACE: (f64, f64) = (6.0, 20.0);

/// The first shape of the drawing with a glue point of its own, to which the connector's begin is glued.
fn with_a_point_of_its_own() -> String {
    JOINED.replacen("<draw:enhanced-geometry", r#"<draw:glue-point draw:id="5" svg:x="-2cm" svg:y="0.5cm"/><draw:enhanced-geometry"#, 1).replacen(
        r#"draw:start-glue-point="1""#,
        r#"draw:start-glue-point="5""#,
        1,
    )
}

/// The first shape of [`JOINED`], the second, and the connector.
fn elements() -> [&'static str; 3] {
    let end = |from: usize| from + JOINED[from..].find("</draw:custom-shape>").unwrap() + "</draw:custom-shape>".len();
    let (first, second) = (end(0), end(end(0)));
    [&JOINED[..first], &JOINED[first..second], &JOINED[second..]]
}

/// The first shape of [`JOINED`] in a group, a shape, and the rest: the group is 1, the first shape 2, the shape 4, the second shape 5 and the connector 6.
fn in_a_group() -> String {
    let [first, second, connector] = elements();
    format!(r#"<draw:g draw:name="G">{first}{}</draw:g>{}{second}{connector}"#, custom("m", "15cm"), custom("d", "17cm"))
}

/// A shape, the first shape of [`JOINED`], the second in a group, and the connector: 1, 2, the group 3 with the second shape 4, and 6.
fn before_a_group() -> String {
    let [first, second, connector] = elements();
    format!(r#"{}{first}<draw:g draw:name="G">{second}{}</draw:g>{connector}"#, custom("d", "17cm"), custom("m", "15cm"))
}

/// Takes the shape `id` of the page away, and leaves every formula and every connection that names it.
fn take_away(doc: &mut Document, id: u32) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let at = page.shapes.iter().position(|shape| shape.id == id).unwrap();
    page.shapes.remove(at);
}

/// The formula of the cell `name` of the connector `id`.
fn formula(doc: &Document, id: u32, name: &str) -> Option<String> {
    let page = doc.pages.get(0).unwrap();
    let shape = page.shapes.iter().find(|shape| shape.id == id).unwrap();
    shape.sheet.cell(name).and_then(|cell| cell.formula.text().map(str::to_owned))
}

/// Saves the drawing, holds the file to it, and gives what was written: no shape has the number `gone`, the connections are those of the model, and a save of the same drawing, or of the file read
/// again, is no edit.
#[track_caller]
fn keeps(case: &str, o: &Open, gone: u32) -> Written {
    let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{case}: {refused}"));
    let again = real(&o.doc, &saved.bytes, &saved.index).unwrap_or_else(|refused| panic!("{case}, saved again: {refused}"));
    assert!(!again.edited && again.bytes == saved.bytes, "{case}: the same drawing, saved into the file it made");
    let back = open_bytes(saved.bytes.clone());
    assert!(back.doc.pages.get(0).unwrap().shapes.iter().all(|shape| shape.id != gone), "{case}: a shape took the number {gone}");
    assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited, "{case}: the file read again is no edit");
    saved
}

/// **Both ends of a connector on one shape, and the shape taken away**: the end that was glued to it anew keeps the formula that names it, and the shape behind it on the page does not take its number.
#[test]
fn an_end_glued_anew_to_a_shape_taken_away_is_glued_to_no_other() {
    for (case, markup) in [("the four points", JOINED.to_owned()), ("a point of its own", with_a_point_of_its_own())] {
        for row in 0..4 {
            let case = format!("{case}, row {row}");
            let mut o = open(&Drawing::a4().page(&markup));
            glue_end(&mut o.doc, 3, false, Some((1, 100 + row)), PLACE);
            take_away(&mut o.doc, 1);
            let saved = keeps(&case, &o, 1);
            let back = open_bytes(saved.bytes);
            assert_eq!(joined(&back.doc), [(3, 1), (3, 1)], "{case}");
            assert_eq!(formula(&back.doc, 3, "EndX"), formula(&o.doc, 3, "EndX"), "{case}");
        }
    }
}

/// The same of the begin alone, with the other end free, on its shape, and glued to the whole of the shape taken away.
#[test]
fn a_begin_glued_anew_to_a_shape_taken_away_is_glued_to_no_other_whatever_the_end_is() {
    for (case, end) in
        [("on its shape", Some(Some((2, 103)))), ("free", Some(None)), ("on the whole of the shape", Some(Some((1, 3)))), ("as it was", None)]
    {
        let mut o = open(&Drawing::a4().page(JOINED));
        glue_end(&mut o.doc, 3, true, Some((1, 100)), PLACE);
        if let Some(to) = end {
            glue_end(&mut o.doc, 3, false, to, PLACE);
        }
        take_away(&mut o.doc, 1);
        let want = joined(&o.doc);
        let saved = keeps(case, &o, 1);
        assert_eq!(joined(&open_bytes(saved.bytes).doc), want, "{case}");
    }
}

/// The shape that would take the number is turned, mirrored, a member of a group, or behind a group that the shape taken away was a member of.
#[test]
fn the_shapes_that_would_take_the_number_are_of_any_kind() {
    let turned = JOINED.replacen(r#"svg:x="10cm" svg:y="3cm""#, r#"draw:transform="rotate(0.5) translate(10cm 3cm)""#, 1);
    let mirrored = {
        let at = JOINED.find(r#"draw:name="B""#).unwrap();
        format!(
            "{}{}",
            &JOINED[..at],
            JOINED[at..].replacen("<draw:enhanced-geometry", r#"<draw:enhanced-geometry draw:mirror-horizontal="true""#, 1)
        )
    };
    for (case, markup) in [("turned", turned), ("mirrored", mirrored)] {
        let mut o = open(&Drawing::a4().page(&markup));
        glue_end(&mut o.doc, 3, false, Some((1, 101)), PLACE);
        take_away(&mut o.doc, 1);
        keeps(case, &o, 1);
    }
    for (case, markup, gone) in [("a member of the group taken away", in_a_group(), vec![1]), ("before a group", before_a_group(), vec![1, 2])] {
        let mut o = open(&Drawing::a4().page(&markup));
        glue_end(&mut o.doc, 6, false, Some((2, 101)), PLACE);
        for id in gone {
            take_away(&mut o.doc, id);
        }
        let saved = keeps(case, &o, 2);
        let (back, was) = (open_bytes(saved.bytes), joined(&o.doc));
        assert!(was.contains(&(6, 2)), "{case}: {was:?}");
        assert_eq!(joined(&back.doc), was, "{case}");
    }
}

/// A connector that the file does not hold (a copy of one of the file is such) has its glue to the shape that stays, whatever that is numbered in the first writing.
#[test]
fn a_new_connector_keeps_its_glue_beside_an_end_on_a_shape_taken_away() {
    let mut o = open(&Drawing::a4().page(JOINED));
    let page = Arc::make_mut(o.doc.pages.get_mut(0).unwrap());
    page.shapes.push(Arc::new(connector(4, (12.0, 26.7, 10.0, 25.7))));
    glue_end(&mut o.doc, 4, true, Some((2, 100)), (12.0, 26.7));
    glue_end(&mut o.doc, 4, false, Some((2, 101)), (10.0, 25.7));
    glue_end(&mut o.doc, 3, false, Some((1, 101)), PLACE);
    take_away(&mut o.doc, 1);
    let saved = keeps("a new connector", &o, 1);
    assert_eq!(joined(&open_bytes(saved.bytes).doc), [(3, 1), (3, 1), (4, 2), (4, 2)]);
}

/// A flat drawing has no place for a connection to a missing shape: the end is glued to nothing, and still no other shape takes the number.
#[test]
fn a_flat_drawing_glues_such_an_end_to_no_other_shape() {
    let mut o = open_bytes(Flat::of(&Drawing::a4().page(JOINED)).bytes());
    glue_end(&mut o.doc, 3, false, Some((1, 101)), PLACE);
    take_away(&mut o.doc, 1);
    let saved = keeps("flat", &o, 1);
    assert_eq!(joined(&open_bytes(saved.bytes).doc), []);
}

/// The shape comes back (an undo) after such a save, and the drawing is saved into that file: the connector is glued to it at both ends, as before it was taken away. The same with a save between the
/// glue and the delete.
#[test]
fn a_shape_put_back_after_such_a_save_has_its_glue() {
    let mut o = open(&Drawing::a4().page(JOINED));
    glue_end(&mut o.doc, 3, false, Some((1, 101)), PLACE);
    let whole = o.doc.clone();
    take_away(&mut o.doc, 1);
    let first = keeps("taken away", &o, 1);
    let undone = real(&whole, &first.bytes, &first.index).unwrap();
    let content = part(&undone.bytes, "content.xml");
    assert_eq!(joined(&open_bytes(undone.bytes.clone()).doc), [(3, 1), (3, 1)], "{content}");
    assert!(content.contains(r#"draw:start-shape="#) && content.contains(r#"draw:end-shape="#), "{content}");
    assert!(!real(&whole, &undone.bytes, &undone.index).unwrap().edited, "the drawing put back, saved again");

    let glued = real(&whole, &open(&Drawing::a4().page(JOINED)).bytes, &open(&Drawing::a4().page(JOINED)).index).unwrap();
    let mut o = open_bytes(glued.bytes);
    take_away(&mut o.doc, 1);
    keeps("glued in one save and taken away in the next", &o, 1);
}

/// Takes the connections of the end off, and leaves its formulas: what a formula typed into the cells of an end that no connection glues is.
fn by_its_formula_alone(doc: &mut Document, end: &str) {
    let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
    let rest: Vec<_> = page.connects.iter().filter(|row| row.from_cell.as_deref() != Some(end)).cloned().collect();
    page.connects = diacraft_doc::Connects::from_vec(rest);
}

/// **An end that no connection of the drawing glues and whose formulas name a point of a shape of the page** (a person let the end go and typed them) is glued to that shape by the open, as a drawing of
/// another kind with the same formulas is, whatever number the shapes have in the first writing.
#[test]
fn an_end_let_go_whose_formulas_name_a_point_is_glued_to_it_when_the_file_is_opened() {
    let page = format!("{JOINED}{}", custom("d", "15cm"));
    for moved in [false, true] {
        for (begin, end, to) in [(true, "BeginX", 2), (false, "EndX", 4), (true, "BeginX", 4)] {
            let case = format!("{end} to {to}, a shape before it taken away: {moved}");
            let mut o = open(&Drawing::a4().page(&page));
            glue_end(&mut o.doc, 3, begin, Some((to, 101)), PLACE);
            by_its_formula_alone(&mut o.doc, end);
            if moved {
                glue_end(&mut o.doc, 3, !begin, None, PLACE);
                take_away(&mut o.doc, 1);
            }
            let saved = real(&o.doc, &o.bytes, &o.index).unwrap_or_else(|refused| panic!("{case}: {refused}"));
            let back = open_bytes(saved.bytes.clone());
            assert!(joined(&back.doc).contains(&(3, to)), "{case}: {:?}", joined(&back.doc));
            assert_eq!(formula(&back.doc, 3, end), formula(&o.doc, 3, end), "{case}");
            assert!(!real(&o.doc, &saved.bytes, &saved.index).unwrap().edited, "{case}: the same drawing, saved into the file it made");
            assert!(!real(&back.doc, &saved.bytes, &back.index).unwrap().edited, "{case}: the file read again is no edit");
        }
    }
}
