use std::sync::Arc;

use super::*;

const POINT: &str = "LOCTOPAR(PNT(Sheet.5!Connections.X11,Sheet.5!Connections.Y11),Sheet.5!EventXFMod,EventXFMod)";

/// A shape whose pin holds these formulas.
fn pinned(x: &str, y: &str) -> Shape {
    let mut shape = Shape::new(9);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, formula) in [("PinX", x), ("PinY", y)] {
        sheet.set_cell(&diacraft_doc::CellAddr::direct(name), Cell::with_formula(formula, None)).unwrap();
    }
    shape
}

fn texts(cells: &[(&'static str, Cell); 2]) -> [String; 2] {
    [0, 1].map(|at| cells[at].1.formula.text().unwrap().to_owned())
}

#[test]
fn a_distance_ends_the_formula_with_a_plus_and_the_number_with_its_own_sign() {
    for (off, end) in [(0.0, "+0DL"), (-0.0, "+0DL"), (1.0e-12, "+0DL"), (0.2, "+0.2DL"), (0.3 - 0.25, "+0.05DL"), (-0.3, "+-0.3DL")] {
        assert_eq!(distance(off), end);
    }
}

#[test]
fn the_glue_of_a_pin_is_read_as_it_is_written() {
    for off in [(0.0, 0.0), (0.2, 0.0), (0.125, 0.0625), (-0.3, 0.0), (0.1, -0.25)] {
        let glue = PinGlue { target: 5, index: 10, off };
        let cells = glue.cells((3.0, 4.0));
        let [x, y] = texts(&cells);
        assert!(x.starts_with(&format!("PNTX({POINT})")) && y.starts_with(&format!("PNTY({POINT})")), "{x} and {y}");
        assert_eq!(cells.each_ref().map(|(_, cell)| cell.unit.as_deref()), [Some("IN"); 2]);
        assert_eq!(PinGlue::of(&pinned(&x, &y)), Some(glue));
    }
}

#[test]
fn a_pin_with_no_distance_is_at_its_point_and_one_with_more_than_a_number_has_none() {
    let (x, y) = (format!("PNTX({POINT})"), format!("PNTY({POINT})"));
    assert_eq!(PinGlue::of(&pinned(&x, &y)), Some(PinGlue { target: 5, index: 10, off: (0.0, 0.0) }));
    for (end, off) in [("+1 in", 1.0), ("-1 in", -1.0), ("+-1 in", -1.0)] {
        assert_eq!(PinGlue::of(&pinned(&format!("{x}{end}"), &y)).map(|glue| glue.off), Some((off, 0.0)), "{end}");
    }
    for more in ["+Width*0.5", "+1 in+2 mm"] {
        assert_eq!(PinGlue::of(&pinned(&format!("{x}{more}"), &y)), None, "{more}");
    }
    assert_eq!(PinGlue::of(&pinned("3", "4")), None, "plain numbers");
}
