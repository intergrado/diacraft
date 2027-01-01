//! What another program's rounding does to a member: every small move and size on a grid around the precision that a frame is judged with.

use super::two_members::{TwoMembers, member};
use super::{FRAME, Slot, frame, read_in_both};

/// The step of the grid, centimetres: half of the hundredth of a millimetre that LibreOffice writes a length on.
const STEP: f64 = 0.0005;

/// The steps to each side. The last is 0.0118 in, past every precision a frame is judged with.
const STEPS: i32 = 60;

/// The cell of a frame that the edge or the side at each place of `Member::at` says, and how far the markup may be from the item's number, inches: a place and a size by what two roundings of LibreOffice
/// add up to: the precision of a side is 0.0008 as it is for a place.
const SAID: [(&str, f64); 4] = [("PinX", 0.0008), ("PinY", 0.0008), ("Width", 0.0008), ("Height", 0.0008)];

/// **The shape shows what the markup says at each step, and it has the master's formula just as long as that is the item's number within the precision of the cell.** The item reads as the long form does
/// at each step ([`read_in_both`]).
#[test]
fn a_formula_of_the_master_goes_where_the_markup_leaves_its_number_and_not_before() {
    // Shape 11 is inside the box of 10, which is the group's: no step moves the group.
    let at = 1;
    for (side, (name, precision)) in SAID.into_iter().enumerate() {
        let of = |step: i32| {
            let (doc, _) = read_in_both(&TwoMembers::new().with(at, |m| m.at[side] += f64::from(step) * STEP));
            let place = FRAME.iter().position(|cell| *cell == name).unwrap();
            frame(member(&doc, at)).into_iter().nth(place).unwrap()
        };
        let (_, slot, value) = of(0);
        assert_eq!(slot, Slot::Inherited, "{name}");
        for step in (-STEPS..=STEPS).filter(|step| *step != 0) {
            let (_, slot, now) = of(step);
            let moved = f64::from(step.abs()) * STEP / 2.54;
            assert!(((now - value).abs() - moved).abs() < 2e-5, "{name}, {step} steps: {now} is not the markup's");
            assert_eq!(slot, if moved <= precision { Slot::Inherited } else { Slot::Number }, "{name}, {step} steps");
        }
    }
}
