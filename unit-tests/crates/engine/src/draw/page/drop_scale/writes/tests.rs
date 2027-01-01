use super::*;
use crate::draw::drop_scale::SheetScale;

/// The factor and a length are written with all their digits, the factor as a plain value with no unit and no formula.
#[test]
fn the_factor_is_a_plain_value_with_all_its_digits_and_a_length_has_the_unit() {
    let r = 1.0 / 96.0;
    let cell = factor_cell(r);
    assert!(cell.unit.is_none() && matches!(cell.formula, FormulaSlot::Absent));
    assert_eq!(cell.value.as_ref().and_then(Value::number), Some(r));
    let width = exact_length(r * 3.0);
    assert_eq!(width.unit.as_deref(), Some("IN"));
    assert_eq!(width.value.as_ref().and_then(Value::number), Some(r * 3.0));
}

/// The factor goes on saying how many times the size of its master a shape is: there and back is 1 to the last digit.
#[test]
fn the_factor_of_a_pasted_shape_is_the_one_it_had_times_the_ratio() {
    assert_eq!(factor_after(1.0, 48.0), 48.0);
    assert_eq!(factor_after(48.0, 1.0 / 48.0), 1.0);
    assert_eq!(factor_after(100.0, 0.01), 1.0);
    assert_eq!(factor_after(0.393_701, 1.0 / 0.393_701 * (1.0 + 1.0e-12)), 1.0, "a hair from 1 is 1");
    assert_eq!(factor_after(2.0, 10.0), 20.0);
}

#[test]
fn a_factor_that_would_be_no_usable_number_is_the_ratio_alone() {
    assert_eq!(factor_after(1.0e300, 1.0e300), 1.0e300, "an overflow");
    assert_eq!(factor_after(1.0e-300, 1.0e-300), 1.0e-300, "an underflow");
    assert_eq!(factor_after(1.0e6, 48.0), 48.0, "past the cap for a length");
}

/// A `BOUND` stays, its written lengths taken times *r*. One that reads `DropOnPageScale` keeps its limits.
#[test]
fn a_bound_keeps_its_formula_and_its_written_lengths_go_by_the_ratio() {
    let scaled = |text: &str| {
        let formula = diacraft_formula::parse(text);
        let Ok(Expr::Call(call)) = &formula.ast else { panic!("{text}") };
        let cell = scaled_bound(&formula, call, &Scaling::of(SheetScale::factor(100.0), SheetScale::NONE)).unwrap();
        cell.map(|cell| diacraft_formula::parse(cell.formula.text().unwrap()).ast)
    };
    let is = |text: &str| Some(diacraft_formula::parse(text).ast);
    let factored = "0.3125*IF(DropOnPageScale>0,DropOnPageScale,1)";
    assert_eq!(scaled("BOUND(1 in,0,FALSE,0.5 in,3 in)"), is("BOUND(100 in,0,FALSE,50 in,300 in)"));
    assert_eq!(scaled("BOUND(2,1,TRUE,1,3)"), is("BOUND(200,1,TRUE,100,300)"));
    assert_eq!(scaled("BOUND(Width*0.5,0,FALSE,1 in,2 in)"), is("BOUND(Width*0.5,0,FALSE,100 in,200 in)"));
    assert_eq!(scaled(&format!("BOUND({factored},0,FALSE,MAX({factored},0),1000000 in)")), None, "it follows by itself");
    let held = format!("BOUND(2 in,0,FALSE,MAX({factored},0),1000000 in)");
    assert_eq!(scaled(&held), is(&format!("BOUND(200 in,0,FALSE,MAX({factored},0),1000000 in)")), "a height a person gave");
}
