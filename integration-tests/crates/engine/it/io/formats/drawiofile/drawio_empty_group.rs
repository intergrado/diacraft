//! A group with no members, as Convert to Group makes of a plain shape, saved as a draw.io file: it is written as the shape it draws, a vertex or an edge with its
//! outline, its words and its glue, and opens as that shape.

use diacraft_engine::Session;
use serde_json::{Value as Json, json};

use crate::draw::shapes::edit::{doc, id_of};
use crate::io::formats::drawiofile::drawio_save_shapes::{cell, reopen, save, style_of};
use crate::{blank_session, run};

fn draw(s: &mut Session, tool: &str, points: Json) -> u32 {
    id_of(&run(s, "shape.draw", json!({"page": 1, "tool": tool, "points": points})))
}

/// The file the drawing is saved as, before and after the shapes `ids` are converted to groups: a group with no members is written as the shape it draws, so the two are the same.
fn assert_saved_as_the_plain_shapes(s: &mut Session, ids: &[u32]) -> String {
    let (plain, _) = save(doc(s));
    run(s, "shape.convert_to_group", json!({"ids": ids}));
    let (converted, saved) = save(doc(s));
    assert_eq!(converted, plain, "{:?}", saved.written.notes);
    converted
}

#[test]
fn an_empty_group_with_words_is_a_vertex_with_its_outline_and_words() {
    let mut s = blank_session();
    let r = draw(&mut s, "rectangle", json!([[1.0, 1.0], [3.0, 2.0]]));
    run(&mut s, "shape.set_text", json!({"id": r, "text": "plain"}));
    let xml = assert_saved_as_the_plain_shapes(&mut s, &[r]);
    let id = format!("s{r}");
    assert!(cell(&xml, &id).contains(r#"vertex="1""#) && cell(&xml, &id).contains("plain"), "{xml}");
    assert!(!style_of(&xml, &id).starts_with("group"), "{xml}");
    let back = reopen(&xml);
    let shapes = &back.first_foreground_page().expect("a page").shapes;
    assert_eq!(shapes.len(), 1);
    let shape = shapes.get(0).expect("the shape");
    assert!(shape.children.is_empty() && shape.text.is_some(), "{xml}");
}

#[test]
fn an_empty_group_that_is_a_line_is_an_edge() {
    let mut s = blank_session();
    let line = draw(&mut s, "line", json!([[1.0, 1.0], [4.0, 3.0]]));
    let xml = assert_saved_as_the_plain_shapes(&mut s, &[line]);
    assert!(cell(&xml, &format!("s{line}")).contains(r#"edge="1""#), "{xml}");
    assert_eq!(reopen(&xml).first_foreground_page().expect("a page").shapes.len(), 1);
}

#[test]
fn an_empty_group_glued_at_both_ends_of_a_connector_keeps_the_glue() {
    let mut s = blank_session();
    let a = draw(&mut s, "rectangle", json!([[1.0, 1.0], [2.0, 2.0]]));
    let b = draw(&mut s, "rectangle", json!([[5.0, 4.0], [6.0, 5.0]]));
    let c = id_of(&run(&mut s, "connector.add", json!({"from": {"id": a}, "to": {"id": b}})));
    let xml = assert_saved_as_the_plain_shapes(&mut s, &[a, b]);
    let edge = cell(&xml, &format!("s{c}"));
    assert!(edge.contains(&format!("source=\"s{a}\"")) && edge.contains(&format!("target=\"s{b}\"")), "{edge}");
    let back = reopen(&xml);
    assert_eq!(back.first_foreground_page().expect("a page").connects.len(), 2, "both ends are glued again: {xml}");
}
