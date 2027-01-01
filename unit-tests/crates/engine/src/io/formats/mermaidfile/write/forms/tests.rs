//! The table of node forms against the masters the reader draws with, and the names a shape keeps.

use std::collections::HashSet;

use diacraft_mermaid::{Form, Outline};

use super::super::super::figures::{Figure, figure};
use super::{TABLE, of_kept, of_master};
use crate::stencil::find_master;

/// Every outline the reader has.
const OUTLINES: [Outline; 27] = [
    Outline::Process,
    Outline::Rounded,
    Outline::Terminator,
    Outline::Subroutine,
    Outline::Cylinder,
    Outline::LyingCylinder,
    Outline::Circle,
    Outline::Asymmetric,
    Outline::Decision,
    Outline::Hexagon,
    Outline::LeanRight,
    Outline::LeanLeft,
    Outline::Trapezoid,
    Outline::ManualOperation,
    Outline::DoubleCircle,
    Outline::Document,
    Outline::Documents,
    Outline::Delay,
    Outline::Display,
    Outline::InternalStorage,
    Outline::ManualInput,
    Outline::CrossedCircle,
    Outline::Triangle,
    Outline::FlippedTriangle,
    Outline::Text,
    Outline::SmallCircle,
    Outline::FilledCircle,
];

#[test]
fn what_the_reader_makes_a_master_of_is_written_as_the_form_it_came_from() {
    for outline in OUTLINES {
        let Figure::Master(master, _) = figure(outline) else { continue };
        let form = of_master(master);
        // The two small circles are drawn as circles and keep their names on the shape.
        if matches!(outline, Outline::SmallCircle | Outline::FilledCircle) {
            assert_eq!(form, Some(Form::Outline(Outline::Circle)));
        } else {
            assert_eq!(form, Some(Form::Outline(outline)), "{outline:?}");
        }
    }
}

#[test]
fn each_master_of_the_table_is_built_in_and_named_once() {
    let mut seen = HashSet::new();
    for (master, _) in TABLE {
        assert!(find_master(master).is_some_and(|spec| spec.id == *master), "{master}");
        assert!(seen.insert(*master), "{master} stands twice");
    }
}

#[test]
fn a_kept_name_counts_only_while_the_shape_is_as_the_reader_drew_it() {
    assert_eq!(of_kept("bolt", Some("process"), true), Some(Form::Named("bolt")));
    assert_eq!(of_kept("bolt", Some("decision"), true), None);
    assert_eq!(of_kept("text", None, false), Some(Form::Named("text")));
    assert_eq!(of_kept("text", Some("process"), true), None);
    assert_eq!(of_kept("odd", None, false), Some(Form::Outline(Outline::Asymmetric)));
    assert_eq!(of_kept("rect", Some("process"), true), None);
    assert_eq!(of_kept("frob", None, false), None);
}
