use super::*;

/// The vector: a 1 by 1 inch shape centred at (4, 4), so with its corner at (3.5, 3.5), and an item of 0.5 by 0.25 inch.
#[test]
fn the_fourteen_places_give_the_centres_of_the_vector() {
    let stack = [Boxed { id: 7, width: 0.5, height: 0.25, offset: 0.0, lift: 0.0 }];
    let at = |h: Horizontal, v: Vertical| {
        let ((_, x), (_, y)) = pins(1, (1.0, 1.0), Position { horizontal: h, vertical: v }, &stack, 0, &Gap::NONE).unwrap();
        (3.5 + x, 3.5 + y)
    };
    let across: Vec<f64> = Horizontal::ALL.iter().map(|h| at(*h, Vertical::Middle).0).collect();
    assert_eq!(across, [3.25, 3.5, 3.75, 4.0, 4.25, 4.5, 4.75]);
    let up: Vec<f64> = Vertical::ALL.iter().map(|v| at(Horizontal::Center, *v).1).collect();
    assert_eq!(up, [3.375, 3.5, 3.625, 4.0, 4.375, 4.5, 4.625]);
}

#[test]
fn a_stack_stands_one_under_the_other_and_takes_the_place_as_one_box() {
    let stack = [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.0, lift: 0.0 }, Boxed { id: 3, width: 1.0, height: 0.25, offset: 0.0, lift: 0.0 }];
    let middle = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
    let y = |n: usize| pins(1, (2.0, 1.0), middle, &stack, n, &Gap::NONE).unwrap().1.1;
    // The stack is 0.75 high about the middle, 0.5: its top is 0.875.
    assert_eq!(y(0), 0.625);
    assert_eq!(y(1), 0.25);
    assert!(pins(1, (2.0, 1.0), middle, &stack, 2, &Gap::NONE).is_none());
    assert!(border(1, (2.0, 1.0), middle, &[], 0.1, &Gap::NONE).is_none());
}

#[test]
fn a_lift_moves_an_item_up_and_its_pin_still_ends_as_ours_do() {
    let stack = [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.0, lift: 0.0 }];
    let middle = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
    let (_, y) = pins(1, (2.0, 1.0), middle, &stack, 0, &Gap::NONE).unwrap();
    assert_eq!(raised(y.clone(), 0.0), y);
    let (formula, value) = raised(y.clone(), 0.25);
    assert!(formula.ends_with("+0.25 in-Height*0.5") && formula.starts_with(&pin_y_head(1, Vertical::Middle)), "{formula}");
    assert_eq!(value, y.1 + 0.25);
    assert!(raised(y.clone(), -0.25).0.ends_with("-0.25 in-Height*0.5"));
    // A formula that does not end so is not one of ours, and stays.
    assert_eq!(raised(("GUARD(1 in)".to_owned(), 1.0), 0.25), ("GUARD(1 in)".to_owned(), 1.0));
}

#[test]
fn an_offset_leaves_the_pin_of_an_item_at_its_place_and_the_border_takes_it_in() {
    let moved =
        [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.25, lift: 0.0 }, Boxed { id: 3, width: 1.0, height: 0.25, offset: 0.0, lift: 0.0 }];
    let right = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
    // The local pin moves the item: the pins of the two are the same.
    let ((formula, x), _) = pins(1, (2.0, 1.0), right, &moved, 0, &Gap::NONE).unwrap();
    assert_eq!((formula, x), pins(1, (2.0, 1.0), right, &moved, 1, &Gap::NONE).unwrap().0);
    assert_eq!(x, 2.5);
    // The items run from 2 to 3.25 across; the border is 0.1 wider on each side.
    let [(_, centre), _, (_, wide), _] = border(1, (2.0, 1.0), right, &moved, 0.1, &Gap::NONE).unwrap();
    assert!((centre - 2.625).abs() < 1e-12 && (wide - 1.45).abs() < 1e-12, "{centre} {wide}");
}

/// The top edge of a stack of members of 0.5 and 0.25 about the middle of a shape 1 high is at 0.875 and its bottom at 0.125.
#[test]
fn a_lift_moves_the_borders_edges_to_the_highest_and_the_lowest_member() {
    let right = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
    let member = |id, height, lift| Boxed { id, width: 1.0, height, offset: 0.0, lift };
    let around = |stack: &[Boxed]| {
        let [_, (_, y), _, (_, high)] = border(1, (2.0, 1.0), right, stack, 0.125, &Gap::NONE).unwrap();
        (y - high * 0.5 + 0.125, y + high * 0.5 - 0.125)
    };
    assert_eq!(around(&[member(2, 0.5, 0.0), member(3, 0.25, 0.0)]), (0.125, 0.875));
    assert_eq!(around(&[member(2, 0.5, 0.25)]), (0.5, 1.0), "alone, lifted up");
    assert_eq!(around(&[member(2, 0.5, -0.25)]), (0.0, 0.5), "alone, lifted down");
    assert_eq!(around(&[member(2, 0.5, 0.25), member(3, 0.25, 0.0)]), (0.125, 1.125), "the upper one up");
    assert_eq!(around(&[member(2, 0.5, -0.25), member(3, 0.25, 0.0)]), (0.125, 0.625), "the upper one down, to where the lower one ends");
    assert_eq!(around(&[member(2, 0.5, 0.0), member(3, 0.25, 0.5)]), (0.375, 0.875), "the lower one up, into the upper one");
    assert_eq!(around(&[member(2, 0.5, 0.0), member(3, 0.25, -0.125)]), (0.0, 0.875), "the lower one down");
}

/// The formulas of a border round members that no offset lifts are those of a border that knows of no lift.
#[test]
fn a_border_with_no_lift_has_the_formulas_of_the_heights_alone() {
    let right = Position { horizontal: Horizontal::FarRight, vertical: Vertical::Middle };
    let still = [Boxed { id: 2, width: 1.0, height: 0.5, offset: 0.0, lift: 0.0 }];
    let [_, (y, _), _, (high, _)] = border(1, (2.0, 1.0), right, &still, 0.125, &Gap::NONE).unwrap();
    assert_eq!(y, "Sheet.1!Height*0.5+(Sheet.2!Height)*0.5-(Sheet.2!Height)*0.5");
    assert_eq!(high, "Sheet.2!Height+0.25 in");
}
