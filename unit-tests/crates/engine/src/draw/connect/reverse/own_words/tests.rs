use super::*;

#[test]
fn a_pin_told_from_the_other_edge_twice_is_told_as_it_was() {
    for (source, told) in [
        ("0 in", "TxtWidth-(0 in)"),
        ("TxtWidth*0.25", "TxtWidth-(TxtWidth*0.25)"),
        ("IF(User.Side>0,0 in,TxtWidth)", "TxtWidth-(IF(User.Side>0,0 in,TxtWidth))"),
        // Two groups in brackets are not one group: the first and the last bracket do not belong together.
        ("TxtWidth-(1 in)*(2)", "TxtWidth-(TxtWidth-(1 in)*(2))"),
    ] {
        assert_eq!(from_other_edge(source, "TxtWidth"), told);
        assert_eq!(from_other_edge(told, "TxtWidth"), source);
    }
}

#[test]
fn a_number_is_not_worked_out_and_any_other_formula_is() {
    for source in ["0", "-90 deg", "180 deg", "50%"] {
        assert!(!works_out(&Cell::with_formula(source, None)), "{source}");
    }
    for source in ["GUARD(0 deg)", "IF(FlipX,Angle,-Angle)", "-Angle", "0 deg-Angle"] {
        assert!(works_out(&Cell::with_formula(source, None)), "{source}");
    }
    assert!(!works_out(&Cell::constant(Value::from_text("0"))));
}
