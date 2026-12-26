//! The vectors on the paths of connectors and the ends they find by them.

use diacraft_bpmn::Drawing;
use diacraft_bpmn::model::End;
use diacraft_bpmn::notes::{class, xpdl_class};

use super::{Second, along, assert_page, assert_path, assert_placed, at, before_processes};
use crate::support::{ids, link, only, open, place_of};

/// The path of the first flow of the file with a start, a task and an end, as its page has it.
const DIRECT: [(f64, f64); 2] = [(0.875, 1.729_166_7), (1.541_666_7, 1.729_166_7)];

fn first_along(f1: &str) -> Drawing {
    let drawing = open(&Second { f1, ..Second::default() }.file());
    assert_page(&drawing, 4.083_333_3, 2.645_833_3);
    assert_eq!(link(&drawing, "f2").path.len(), 4);
    let first = link(&drawing, "f1");
    assert_eq!((first.from, first.to), (End::Node(0), End::Node(1)));
    drawing
}

#[test]
fn v24_a_path_that_does_not_meet_its_shapes_gives_way_to_a_routed_one() {
    for points in ["136,418 200,118", "150,118", "136,118 260,400", "136,118 150,x 200,118"] {
        let drawing = first_along(points);
        assert!(link(&drawing, "f1").path.is_empty(), "{points}");
        assert_placed(&drawing, &[(xpdl_class::PATH_LEFT_OUT, 1, &["f1"])]);
    }
    let drawing = first_along("");
    assert!(link(&drawing, "f1").path.is_empty());
    assert_placed(&drawing, &[]);
}

#[test]
fn a_path_from_inside_its_shapes_starts_and_ends_at_their_borders() {
    for points in ["118,118 200,118", "105,118 118,118 250,118", "136,118 210,118 220,118 280,118"] {
        let drawing = first_along(points);
        assert_path(&link(&drawing, "f1").path, &DIRECT);
        assert_placed(&drawing, &[]);
    }
}

#[test]
fn a_path_that_stops_a_little_before_its_shape_is_kept() {
    let drawing = first_along("140,118 180,118");
    assert_path(&link(&drawing, "f1").path, &[(0.5 + 40.0 / 96.0, DIRECT[0].1), (0.5 + 80.0 / 96.0, DIRECT[0].1)]);
    assert_placed(&drawing, &[]);
}

/// With a note and these associations, each with its attributes and its path.
fn with_note(artifacts: &str, associations: &[(&str, &str)]) -> Drawing {
    let note = at(r#"<Artifact Id="n" ArtifactType="Annotation" TextAnnotation="Look"/>"#, &["200,250,100,40"]);
    let associations: String = associations.iter().map(|(attributes, points)| along(&format!("<Association {attributes}/>"), points)).collect();
    let parts = format!("<Artifacts>{note}{artifacts}</Artifacts><Associations>{associations}</Associations>");
    open(&before_processes(&Second::default().file(), &parts))
}

#[test]
fn v37_an_end_without_a_name_is_what_the_path_ends_on() {
    let drawing = with_note("", &[(r#"Id="a1""#, "250,250 250,158"), (r#"Id="a2""#, "250,250 500,400"), (r#"Id="a3""#, "600,600 700,700")]);
    let (n, t) = (place_of(&drawing, "n"), place_of(&drawing, "t"));
    let (first, second) = (link(&drawing, "a1"), link(&drawing, "a2"));
    assert_eq!((first.from, first.to), (End::Node(n), End::Node(t)));
    assert_eq!((second.from, second.to), (End::Node(n), End::Free));
    // The page reaches from the first step to the point where the second one ends.
    assert_path(&second.path, &[(0.5 + 150.0 / 96.0, 0.5 + 150.0 / 96.0), (0.5 + 400.0 / 96.0, 0.5)]);
    assert!(only(&drawing).links.iter().all(|link| link.label.id.as_ref() != "a3"));
    assert_placed(&drawing, &[(xpdl_class::END_BY_PATH, 2, &["a1", "a2"]), (class::REFERENCE_UNRESOLVED, 1, &["a3: Source"])]);
}

#[test]
fn an_end_is_found_up_to_five_units_from_a_shape() {
    for (last, is_found) in [("250,163", true), ("250,163.5", false)] {
        let drawing = with_note("", &[(r#"Id="a" Source="n""#, &format!("250,250 {last}"))]);
        let end = if is_found { End::Node(place_of(&drawing, "t")) } else { End::Free };
        assert_eq!(link(&drawing, "a").to, end, "{last}");
        assert_placed(&drawing, &[(xpdl_class::END_BY_PATH, 1, &["a"])]);
    }
}

#[test]
fn of_the_shapes_that_hold_an_end_the_smallest_is_taken() {
    let group = at(r#"<Artifact Id="g" ArtifactType="Group"><Group Id="gg"/></Artifact>"#, &["150,50,300,230"]);
    let drawing = with_note(&group, &[(r#"Id="a""#, "250,270 250,120")]);
    assert_eq!(ids(&drawing)[0], "g");
    let found = link(&drawing, "a");
    assert_eq!((found.from, found.to), (End::Node(place_of(&drawing, "n")), End::Node(place_of(&drawing, "t"))));
    assert_placed(&drawing, &[(xpdl_class::END_BY_PATH, 1, &["a"])]);
}

#[test]
fn an_end_without_a_name_and_without_a_path_is_lost() {
    let drawing = with_note("", &[(r#"Id="a" Source="n""#, ""), (r#"Id="b" Source="n""#, "250,250")]);
    assert_eq!(only(&drawing).links.len(), 2);
    assert_placed(&drawing, &[(class::REFERENCE_UNRESOLVED, 2, &["a: Target", "b: Target"])]);
}
