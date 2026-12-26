use super::*;

/// The namespace of a program that this test made up.
const ACME: &str = "urn:example:acme";

fn attribute<'h>(on: Colored, name: &'h str, value: &'h str) -> Holder<'h> {
    Holder::Attribute { on, name, value }
}

#[test]
fn a_color_is_a_hash_and_six_hexadecimal_digits_in_any_case() {
    for (written, rgb) in [("#ffcc00", [255, 204, 0]), ("#FFCC00", [255, 204, 0]), ("  #003366 ", [0, 51, 102])] {
        assert_eq!(color(written), Some(rgb), "{written:?}");
    }
    for written in ["", "#", "#FFF", "red", "#12345g", "ffcc00", "#ffcc001", "#ffcc0", "#é1234", "#+12345"] {
        assert_eq!(color(written), None, "{written:?}");
    }
}

#[test]
fn the_namespace_says_whose_a_name_is() {
    for uri in [MODEL, DIAGRAM, BOUNDS, POINTS, INSTANCE, OWN] {
        for holder in [Holder::Element, attribute(Colored::Nothing, "x", "1"), attribute(Colored::Shape, FILL, "#ffcc00")] {
            assert!(!is_foreign(uri, holder), "{uri} {holder:?}");
        }
    }
    // One letter more is another namespace, and so is none.
    for uri in [ACME, "", &format!("{MODEL}/"), &MODEL.to_lowercase(), "http://www.omg.org/spec/BPMN/20100524/model"] {
        for holder in [Holder::Element, attribute(Colored::Shape, FILL, "#ffcc00")] {
            assert!(is_foreign(uri, holder), "{uri} {holder:?}");
        }
    }
}

#[test]
fn a_color_is_foreign_when_its_element_has_not_that_one_or_nobody_can_read_it() {
    let has = [(Colored::Shape, FILL), (Colored::Shape, LINE), (Colored::Edge, LINE), (Colored::Label, TEXT)];
    for on in [Colored::Shape, Colored::Edge, Colored::Label, Colored::Nothing] {
        for name in [FILL, LINE, TEXT, "x"] {
            assert_eq!(is_foreign(COLOR, attribute(on, name, "#ffcc00")), !has.contains(&(on, name)), "{on:?} {name}");
            assert!(is_foreign(COLOR, attribute(on, name, "red")), "{on:?} {name}");
        }
    }
    assert!(is_foreign(COLOR, Holder::Element), "BPMN in Color has no elements");
}

#[test]
fn a_shape_an_edge_and_a_label_of_a_diagram_have_colors() {
    let found = ["BPMNShape", "BPMNEdge", "BPMNLabel", "BPMNPlane"].map(|local| Colored::of(Space::Diagram, local));
    assert_eq!(found, [Colored::Shape, Colored::Edge, Colored::Label, Colored::Nothing]);
    assert_eq!(Colored::of(Space::Foreign, "BPMNShape"), Colored::Nothing);
}

/// The settings of an element stand in the extension element of its own schema. The root and a diagram have none that are kept.
#[test]
fn an_extension_element_holds_settings_of_an_element_of_its_own_schema() {
    let (model, diagram) = ((Space::Model, "extensionElements"), (Space::Points, "extension"));
    for (space, local) in [model, diagram] {
        assert!(is_extension(space, local), "{local}");
        assert!(!is_extension(Space::Foreign, local) && !is_extension(Space::Diagram, local), "{local}");
    }
    assert!(!is_extension(Space::Model, "extension") && !is_extension(Space::Points, "extensionElements"));
    let holds = |el: (Space, &str)| [model, diagram].map(|child| holds_settings(el, child));
    for local in ["task", "process", "lane", "sequenceFlow", "messageEventDefinition"] {
        assert_eq!(holds((Space::Model, local)), [true, false], "{local}");
    }
    for local in ["BPMNPlane", "BPMNShape", "BPMNEdge", "BPMNLabel"] {
        assert_eq!(holds((Space::Diagram, local)), [false, true], "{local}");
    }
    for el in [(Space::Model, "definitions"), (Space::Diagram, "BPMNDiagram"), (Space::Foreign, "task"), (Space::Points, "waypoint")] {
        assert_eq!(holds(el), [false, false], "{el:?}");
    }
    assert!(!holds_settings((Space::Model, "task"), (Space::Model, "documentation")));
}
