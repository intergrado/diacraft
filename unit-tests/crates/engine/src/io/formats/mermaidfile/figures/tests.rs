use diacraft_mermaid::Outline;

use super::{Base, Figure, figure};
use crate::stencil::find_master;

const ALL: [Outline; 27] = [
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

/// The masters are in the set that every build holds, so no open waits for a stencil.
#[test]
fn every_master_is_one_of_the_basic_set() {
    for outline in ALL {
        if let Figure::Master(id, _) = figure(outline) {
            let master = find_master(id).unwrap_or_else(|| panic!("{outline:?}: no master {id}"));
            let holds =
                |stencil: &str| crate::stencil::builtin_stencil(stencil).is_some_and(|stencil| crate::stencil::find_master_in(stencil, id).is_some());
            assert!(crate::stencil::store::BASIC_SET.into_iter().any(holds), "{outline:?}: {}", master.name);
        }
    }
}

#[test]
fn a_shape_with_no_label_has_the_size_it_starts_at() {
    for outline in ALL {
        assert_eq!(Base::OWN.round(outline, (0.0, 0.0)), Base::OWN.size, "{outline:?}");
    }
}

/// The label's corners, as shares of the box from its middle, are inside the line of the outlines that narrow it.
#[test]
fn a_label_stays_inside_the_line() {
    for label in [(0.4, 0.1), (3.0, 0.17), (1.0, 1.0), (0.2, 4.0), (6.0, 2.0)] {
        for outline in ALL {
            let (width, height) = Base::OWN.round(outline, label);
            assert!(width >= label.0 + 0.2 - 1e-9 && height >= label.1 + 0.2 - 1e-9, "{outline:?} {label:?}: {width} by {height}");
            let (x, y) = (label.0 / width, label.1 / height);
            let slant = 0.25 * height / width;
            let is_inside = match outline {
                Outline::Decision => x + y <= 1.0 + 1e-9,
                Outline::Triangle | Outline::FlippedTriangle => 2.0 * x + y <= 1.0 + 1e-9,
                Outline::Circle | Outline::DoubleCircle | Outline::SmallCircle | Outline::CrossedCircle => x.hypot(y) <= 1.0 + 1e-9,
                // Half of the label, up or down, meets the side where it has come in by that share of the slant.
                Outline::LeanLeft | Outline::Trapezoid => x / 2.0 + slant * (0.5 + y / 2.0) <= 0.5 + 1e-9,
                Outline::Asymmetric => x / 2.0 + slant <= 0.5 + 1e-9,
                // The face on top covers the upper fifth, and a label stands in the middle.
                Outline::Cylinder => y <= 0.6 + 1e-9,
                _ => true,
            };
            assert!(is_inside, "{outline:?} {label:?}: {width} by {height}");
        }
    }
}

#[test]
fn a_round_outline_is_as_wide_as_it_is_high() {
    for outline in [Outline::Circle, Outline::SmallCircle, Outline::FilledCircle, Outline::DoubleCircle, Outline::CrossedCircle] {
        let (width, height) = Base::OWN.round(outline, (2.0, 0.2));
        assert_eq!(width, height, "{outline:?}");
    }
}
