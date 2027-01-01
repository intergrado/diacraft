//! The table of the forms held against the reader's: each form that is written is read as the same outline.

use crate::{Dress, Form, Item, Outline, Page, read, write};

#[test]
fn every_outline_is_written_in_its_form_and_read_back_as_itself() {
    for (outline, written) in [
        (Outline::Process, "A[\"x\"]"),
        (Outline::Rounded, "A(\"x\")"),
        (Outline::Terminator, "A([\"x\"])"),
        (Outline::Subroutine, "A[[\"x\"]]"),
        (Outline::Cylinder, "A[(\"x\")]"),
        (Outline::LyingCylinder, "A@{ shape: h-cyl, label: \"x\" }"),
        (Outline::Circle, "A((\"x\"))"),
        (Outline::Asymmetric, "A>\"x\"]"),
        (Outline::Decision, "A{\"x\"}"),
        (Outline::Hexagon, "A{{\"x\"}}"),
        (Outline::LeanRight, "A[/\"x\"/]"),
        (Outline::LeanLeft, "A[\\\"x\"\\]"),
        (Outline::Trapezoid, "A[/\"x\"\\]"),
        (Outline::ManualOperation, "A[\\\"x\"/]"),
        (Outline::DoubleCircle, "A(((\"x\")))"),
        (Outline::Document, "A@{ shape: doc, label: \"x\" }"),
        (Outline::Documents, "A@{ shape: docs, label: \"x\" }"),
        (Outline::Delay, "A@{ shape: delay, label: \"x\" }"),
        (Outline::Display, "A@{ shape: curv-trap, label: \"x\" }"),
        (Outline::InternalStorage, "A@{ shape: win-pane, label: \"x\" }"),
        (Outline::ManualInput, "A@{ shape: sl-rect, label: \"x\" }"),
        (Outline::CrossedCircle, "A@{ shape: cross-circ, label: \"x\" }"),
        (Outline::Triangle, "A@{ shape: tri, label: \"x\" }"),
        (Outline::FlippedTriangle, "A@{ shape: flip-tri, label: \"x\" }"),
        (Outline::Text, "A@{ shape: text, label: \"x\" }"),
        (Outline::SmallCircle, "A@{ shape: sm-circ, label: \"x\" }"),
        (Outline::FilledCircle, "A@{ shape: f-circ, label: \"x\" }"),
    ] {
        let item = Item { id: "A".to_owned(), label: "x".to_owned(), parent: None, form: Form::Outline(outline), style: Dress::default() };
        let text = write(&Page { items: vec![item], ..Page::default() }).unwrap();
        assert_eq!(text, format!("flowchart TB\n    {written}\n"), "{outline:?}");
        let chart = read(text.as_bytes()).unwrap();
        assert_eq!((chart.nodes[0].outline, chart.nodes[0].label.as_str()), (outline, "x"), "{written}");
    }
}
