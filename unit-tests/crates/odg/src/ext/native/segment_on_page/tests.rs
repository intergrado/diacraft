use super::*;

fn cells(of: &[(&str, &str)]) -> Cells {
    of.iter().map(|(name, value)| (CellName::new(name), Cell::read(None, Some(value), None, None, &mut 1_000))).collect()
}

fn number(cells: &Cells, name: &str) -> Option<f64> {
    cells.get(name)?.value.as_ref()?.number()
}

/// A line from (1, 1) to (3, 1) whose pin is the middle of it.
fn line(more: &[(&str, &str)]) -> Cells {
    let of = [("PinX", "2"), ("PinY", "1"), ("BeginX", "1"), ("BeginY", "1"), ("EndX", "3"), ("EndY", "1"), ("Angle", "0")];
    cells(&[&of, more].concat())
}

/// The places go through the map of the groups, and the turn and the flips through the turn of it: a flip taken past the line's turn turns it the other way.
#[test]
fn a_line_of_a_turned_and_flipped_group_is_carried_as_the_page_shows_it() {
    let turn = PageTurn { angle: std::f64::consts::FRAC_PI_2, flips: (-1.0, 1.0) };
    // The flip across and then the quarter turn: (x, y) goes to (-y, -x), and the group's corner to (10, 20).
    let outer = Affine { a: 0.0, b: -1.0, c: -1.0, d: 0.0, e: 10.0, f: 20.0 };
    let mut shown = line(&[("FlipY", "1")]);
    shown.insert(CellName::new("Angle"), Cell::constant(Value::from_text("0.5")));
    segment_on_page(&mut shown, (&outer, turn));
    for (name, want) in [("PinX", 9.0), ("PinY", 18.0), ("BeginX", 9.0), ("BeginY", 19.0), ("EndX", 9.0), ("EndY", 17.0)] {
        assert!((number(&shown, name).unwrap() - want).abs() < 1e-12, "{name}: {:?} for {want}", number(&shown, name));
    }
    assert!((number(&shown, "Angle").unwrap() - (turn.angle - 0.5)).abs() < 1e-12);
    assert_eq!(
        (number(&shown, "FlipX"), number(&shown, "FlipY")),
        (Some(1.0), Some(1.0)),
        "the flip of the group in a cell the line has not, and its own"
    );
}

/// A group that is only moved gives the line no cell it has not, and one whose cell holds no number leaves it.
#[test]
fn a_line_of_an_upright_group_is_carried_at_its_place() {
    let mut shown = line(&[]);
    shown.insert(CellName::new("EndY"), Cell::new());
    segment_on_page(&mut shown, (&Affine { e: 0.5, f: -1.0, ..Affine::IDENTITY }, PageTurn::NONE));
    assert_eq!((number(&shown, "PinX"), number(&shown, "PinY")), (Some(2.5), Some(0.0)));
    assert_eq!(
        (number(&shown, "BeginX"), number(&shown, "EndX"), number(&shown, "EndY")),
        (Some(1.5), Some(3.0), None),
        "an end of no number is left whole"
    );
    assert!(!shown.contains_key("FlipX") && !shown.contains_key("FlipY"));
}
