//! Ungroup of a group with words of its own and a data graphic: its members and the graphic's group stand on the page where they did, and the group's own words stay as a plain shape in front of them.

use diacraft_doc::{Document, Owner, Shape, ShapeType};
use diacraft_engine::draw::shape_corners;
use serde_json::json;

use crate::draw::shapes::edit::{doc, drop_shape, id_of};
use crate::{blank_session, check_session, run};

fn top(d: &Document) -> Vec<u32> {
    d.page(1).unwrap().shapes.iter().map(|shape| shape.id).collect()
}

fn shape_of(d: &Document, id: u32) -> &Shape {
    let at = d.find_shape(Owner::Page(1), id).unwrap_or_else(|| panic!("no shape {id} on page 1"));
    d.shape(&at).unwrap()
}

fn corners(d: &Document, id: u32) -> [(f64, f64); 4] {
    shape_corners(d, 1, id).unwrap_or_else(|| panic!("no shape {id}"))
}

#[test]
fn ungrouping_a_group_with_words_and_a_data_graphic_keeps_the_words_as_a_shape_in_front() {
    let mut s = blank_session();
    let a = drop_shape(&mut s, "rectangle", 2.0, 4.0);
    let b = drop_shape(&mut s, "rectangle", 6.0, 4.0);
    let g = id_of(&run(&mut s, "shape.group", json!({"ids": [a, b]})));
    run(&mut s, "shape.set_text", json!({"id": g, "text": "Group words"}));
    run(&mut s, "shape.rename", json!({"id": g, "name": "Harbour group"}));
    run(&mut s, "shapedata.define", json!({"id": g, "fields": [{"label": "Progress", "name": "Progress", "type": "number", "value": "50"}]}));
    run(
        &mut s,
        "data_graphic.define",
        json!({"name": "Progress callout", "items": [{"type": "text", "style": "Text callout", "field": "{Progress}"}]}),
    );
    run(&mut s, "data_graphic.apply", json!({"graphic": "Progress callout", "ids": [g]}));
    let graphic = shape_of(doc(&s), g).children.iter().find(|shape| shape.id != a && shape.id != b).expect("a member of the data graphic").id;
    let before = doc(&s).clone();
    let was = shape_of(&before, g).clone();
    let places: Vec<(u32, [(f64, f64); 4])> = [a, b, graphic].iter().map(|id| (*id, corners(&before, *id))).collect();
    let frame = corners(&before, g);

    let answer = run(&mut s, "shape.ungroup", json!({"ids": [g]}));
    let d = doc(&s);
    assert_eq!(answer, json!({"page": 1, "ungrouped": 1, "ids": [a, b, graphic, g]}), "the members, the graphic's group and the group's shape");
    assert_eq!(top(d), [a, b, graphic, g], "the group's shape stands in front of the members");
    let kept = shape_of(d, g);
    assert_eq!(kept.kind, ShapeType::Shape, "the group's own words stay as a plain shape");
    assert!(kept.children.is_empty(), "it has no members");
    assert_eq!(kept.text, was.text, "its words are unchanged");
    assert_eq!((&kept.name, &kept.name_u), (&was.name, &was.name_u), "its name is unchanged");
    assert_eq!(kept.id, g, "its number is unchanged");
    let mut names = kept.sheet.sections.iter().flat_map(|section| section.rows.iter()).filter_map(|row| row.name.as_deref());
    assert!(!names.any(|name| name.starts_with("visDG")), "it has no data graphic");
    assert!(!kept.sheet.sections.iter().any(|section| section.name.as_str() == "Geometry"), "it has no outline");
    let kept_frame = corners(d, g);
    assert!(
        kept_frame.iter().zip(&frame).all(|(got, want)| (got.0 - want.0).abs() < 1.0e-8 && (got.1 - want.1).abs() < 1.0e-8),
        "its place and size are unchanged: {kept_frame:?} is not {frame:?}"
    );
    for (id, want) in places {
        let got = corners(d, id);
        assert!(
            got.iter().zip(&want).all(|(g, w)| (g.0 - w.0).abs() < 1.0e-8 && (g.1 - w.1).abs() < 1.0e-8),
            "shape {id} stands where it did: {got:?} is not {want:?}"
        );
    }
    assert_eq!(check_session(&s), Ok(()));
}
