use std::sync::Arc;

use super::super::block::{Block, Wider};
use super::*;

/// Widths a label's own block may have.
const OWN: [&str; 13] = [
    "Width*1",
    "Height",
    "0.75 in",
    "Width-0.25 in",
    "MAX(Width,2 in)",
    "GUARD(Width*0.5)",
    // Letter for letter: blanks, brackets that change nothing, and the name alone, which stands for no cell where it is bare.
    "Width * 0.5+1 in",
    " Width  *2 ",
    "(Width*2)",
    "Width",
    "( Width )",
    "((Width))",
    // Commas and brackets in a text and in a call.
    "IF(User.A=\"a, (b\",Width,MAX( Height, 2 in ))",
];

fn owns() -> Vec<Own> {
    std::iter::once(Own::Shape).chain(OWN.into_iter().map(Own::said)).collect()
}

#[test]
fn the_formulas_of_a_wider_block_say_the_labels_own() {
    for own in owns() {
        for text in [own.or_the_text(), own.or_inches(0.9), own.or_inches(0.0)] {
            assert_eq!(own_width(&parse(&text)), Some(own.clone()), "{text}");
        }
    }
    assert_eq!(Own::Shape.or_the_text(), "IF(ISERR(FIND(\" \",SHAPETEXT(TheText))),MAX(Width,TEXTWIDTH(TheText)),Width*1)");
    assert_eq!(Own::Shape.or_inches(0.7712), "MAX(Width,0.7712 in)");
    // A cell that says `Width` is told from no cell by the brackets in the `MAX`, and nothing else has them.
    let said = Own::said("Width");
    assert_eq!(said.or_the_text(), "IF(ISERR(FIND(\" \",SHAPETEXT(TheText))),MAX((Width),TEXTWIDTH(TheText)),Width)");
    assert_eq!(said.or_inches(0.7712), "MAX((Width),0.7712 in)");
    assert_eq!((said.pin(Side::Left), said.pin(Side::Right)), ("(Width)*0.5".to_owned(), "TxtWidth-(Width)*0.5".to_owned()));
    // Spaces and the case of a function's name are another program's to choose only where the tree is the same.
    assert_eq!(own_width(&parse("MAX( Width , 0.9 in )")), Some(Own::Shape));
    assert_eq!(own_width(&parse("Max(Width*0.5,0.9 in)")), Some(Own::said("Width*0.5")));
}

/// Where the text of the argument is not found, as with the name of the measure in a text before it, the argument is still the same formula.
#[test]
fn an_argument_whose_text_is_not_found_is_the_formula_it_was() {
    let own = "IF(User.A=\"TEXTWIDTH(\",Width,2 in)";
    let Some(Own::Said(text)) = own_width(&parse(&Own::said(own).or_the_text())) else { panic!("not read as one of ours") };
    assert_eq!(parse(&text).ast, parse(own).ast);
}

/// A pin in the middle of the block says the same of a wider one, so its formula stays as it is written. Any other is a person's and stays too.
#[test]
fn a_pin_keeps_its_own_text() {
    for (pin, value) in [("TxtWidth * 0.5", 0.3), ("TxtWidth*0.5", 0.3), ("TxtWidth*0.25", 0.15), ("0.1 in", 0.1)] {
        let shape = shape_with(&[("TxtLocPinX", length_of(pin, value))]);
        let own = Own::Shape;
        let wider = Wider { own: &own, formula: own.or_inches(0.9), width: 0.9, was: 0.6, side: Side::Middle, is_the_box: false, shape_width: 0.6 };
        let with = Block::of(&shape, &wider).put_on(&shape).unwrap();
        assert_eq!(with.sheet.cell("TxtLocPinX").unwrap().formula.text(), Some(pin));
        assert_eq!(taken_off(&with, &mut |_| Some(0.6)).unwrap().sheet, shape.sheet, "{pin}");
    }
    assert!(is_in_the_middle("TxtWidth * 0.5") && !is_written_again("TxtWidth * 0.5"));
    assert!(is_in_the_middle(MIDDLE) && is_written_again(MIDDLE));
    assert!(!is_in_the_middle("TxtWidth*0.25"));
}

#[test]
fn a_persons_formula_is_not_taken_for_one() {
    for text in [
        "Width*1",
        "MAX(Width,TEXTWIDTH(TheText))",
        "MAX(Width,Height)",
        "MAX(Width,1 in,2 in)",
        "MIN(Width,2 in)",
        "TEXTWIDTH(TheText)",
        "IF(ISERR(FIND(\"-\",SHAPETEXT(TheText))),MAX(Width,TEXTWIDTH(TheText)),Width*1)",
        "IF(ISERR(FIND(\" \",SHAPETEXT(TheText))),MAX(Width,TEXTWIDTH(TheText)),Height)",
        "MAX(Width,",
        "",
    ] {
        assert_eq!(own_width(&parse(text)), None, "{text}");
    }
}

/// A shape 0.6 in wide and 0.4 in high, with `cells` beside its size.
fn shape_with(cells: &[(&str, Cell)]) -> Shape {
    let mut shape = Shape::new(1);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, cell) in [("Width", Cell::inches(0.6)), ("Height", Cell::inches(0.4))].iter().chain(cells) {
        sheet.set_cell(&CellAddr::direct(name), cell.clone()).unwrap();
    }
    shape
}

fn length_of(text: &str, value: f64) -> Cell {
    Cell::with_formula(text, Some(Value::number9(value))).with_unit("IN")
}

/// What a block is put on, it is taken off from: every cell is as it was, at each side, for the shape's own box and for a block with cells of its own.
#[test]
fn a_block_that_is_taken_off_leaves_the_shape_as_it_was() {
    let own_cells =
        [("TxtPinX", length_of("Width*0.5", 0.3)), ("TxtLocPinX", length_of("TxtWidth*0.5", 0.2)), ("TxtWidth", length_of("Height", 0.4))];
    for (cells, own, was, is_the_box) in [
        (&[][..], Own::Shape, 0.6, true),
        (&[][..], Own::Shape, 0.6, false),
        (&own_cells[..], Own::said("Height"), 0.4, false),
        (&own_cells[..1], Own::Shape, 0.6, false),
    ] {
        for side in [Side::Left, Side::Middle, Side::Right] {
            for formula in [own.or_the_text(), own.or_inches(0.9)] {
                let shape = shape_with(cells);
                let wider = Wider { own: &own, formula, width: 0.9, was, side, is_the_box, shape_width: 0.6 };
                let with = Block::of(&shape, &wider).put_on(&shape).unwrap();
                assert_eq!(Block::held_by(&with).put_on(&shape).unwrap(), with, "the cells of a file put on again");
                let back = taken_off(&with, &mut |text| match text {
                    "Width" => Some(0.6),
                    "Height" => Some(0.4),
                    _ => None,
                });
                let back = back.unwrap_or_else(|| panic!("{side:?} of {own:?}: the block was not taken off"));
                let pins = |shape: &Shape| {
                    let place = |name: &str, absent: f64| shape.sheet.cell(name).and_then(|cell| cell.value.as_ref()?.number()).unwrap_or(absent);
                    let width = place("TxtWidth", 0.6);
                    (width, place("TxtPinX", 0.3), place("TxtLocPinX", width * 0.5))
                };
                assert_eq!(pins(&back), pins(&shape), "{side:?} of {own:?}");
                // Where no pin was said, one may be: the middle of the block, which no cell says too.
                if is_the_box || cells.len() == 3 {
                    assert_eq!(back.sheet, shape.sheet, "{side:?} of {own:?}");
                }
                // The words stand where they stood: the side of the block that they are at has not moved.
                let ((w0, p0, l0), (w1, p1, l1)) = (pins(&shape), pins(&with));
                let share = match side {
                    Side::Left => 0.0,
                    Side::Middle => 0.5,
                    Side::Right => 1.0,
                };
                assert!(((p0 - l0 + share * w0) - (p1 - l1 + share * w1)).abs() < 1e-9, "{side:?} of {own:?}");
            }
        }
    }
}

#[test]
fn a_shape_with_no_wider_block_is_left() {
    for cells in [&[][..], &[("TxtWidth", length_of("Width*1", 0.6))][..], &[("TxtWidth", Cell::inches(0.9))][..]] {
        assert!(taken_off(&shape_with(cells), &mut |_| Some(0.6)).is_none());
    }
    // One whose own width cannot be worked out keeps the block it has.
    let shape = shape_with(&[("TxtWidth", length_of("MAX(Sheet.9!Width,0.9 in)", 0.9))]);
    assert!(taken_off(&shape, &mut |_| None).is_none());
}
