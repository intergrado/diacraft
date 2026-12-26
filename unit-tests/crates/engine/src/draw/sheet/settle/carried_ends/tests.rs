use diacraft_doc::{Connect, Connects};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};

use super::*;

/// Shape 1 with its pin at (`x`, 5), and connector 2 from (0, 5) whose end is held to that pin by formulas and saved at (4, 5). Each cell of the end has a `Connect` row.
fn beside_its_glue(x: &str) -> Document {
    let shape = ShapeBuilder::new(1).cell("PinX", x).cell("PinY", "5").cell("Width", "1").cell("Height", "1");
    let line = ShapeBuilder::new(2)
        .cell("BeginX", "0")
        .cell("BeginY", "5")
        .formula("EndX", "Sheet.1!PinX", "4")
        .formula("EndY", "Sheet.1!PinY", "5")
        .formula("PinX", "(BeginX+EndX)/2", "2")
        .formula("Width", "EndX-BeginX", "4");
    let mut doc = DocBuilder::new().page(1, PageBuilder::new().shape(shape).shape(line)).build();
    let rows = ["EndX", "EndY"].map(|cell| Connect { from_sheet: 2, from_cell: Some(Arc::from(cell)), to_sheet: 1, ..Connect::default() });
    crate::draw::page_mut(&mut doc, 1).unwrap().connects = Connects::from_vec(rows.to_vec());
    doc
}

/// The pin of shape 1 is worked out again in `doc`, which was `was` before the edit. → `EndX`, `PinX` and `Width` of the connector, and the formulas of its end.
fn settled(mut doc: Document, was: Option<&Document>) -> ([f64; 3], [String; 2]) {
    let at = |doc: &Document, id: u32| SheetRef::Shape(Reader::new(doc).find(1, id).unwrap());
    let changes = Changes { cells: vec![(at(&doc, 1), CellAddr::direct("PinX"))], ..Changes::default() };
    settle_carried(&mut doc, was, 1, &changes).unwrap();
    let line = at(&doc, 2);
    let formula = |name: &str| match &doc.sheet_of(&line).unwrap().cell(name).unwrap().formula {
        FormulaSlot::Local(formula) => formula.source.to_string(),
        other => format!("{other:?}"),
    };
    let reader = Reader::new(&doc);
    (["EndX", "PinX", "Width"].map(|name| reader.number(&line, name)), ["EndX", "EndY"].map(formula))
}

/// The shape stands where it stood, or all the page is a copy: the end keeps its place, what reads the end reads that place, and the end is still glued.
#[test]
fn an_end_beside_glue_that_stays_keeps_its_place_and_its_formula() {
    let doc = beside_its_glue("3");
    let formulas = ["Sheet.1!PinX", "Sheet.1!PinY"].map(str::to_owned);
    for was in [Some(&doc), None] {
        assert_eq!(settled(doc.clone(), was), ([4.0, 2.0, 4.0], formulas.clone()), "with the drawing before the edit: {}", was.is_some());
    }
}

/// The shape stood elsewhere before the edit, or the connector was not there: the end goes to its glue.
#[test]
fn an_end_whose_glue_went_elsewhere_goes_to_it() {
    let formulas = ["Sheet.1!PinX", "Sheet.1!PinY"].map(str::to_owned);
    let without_the_line = DocBuilder::new().page(1, PageBuilder::new().shape(ShapeBuilder::new(1).cell("PinX", "3").cell("PinY", "5"))).build();
    for was in [beside_its_glue("1"), beside_its_glue("3.001"), without_the_line] {
        assert_eq!(settled(beside_its_glue("3"), Some(&was)), ([3.0, 1.5, 3.0], formulas.clone()));
    }
}

/// A group that was fitted to its members: the ends are as above, the steps of all the work come off those that the call has, and a call that has too few is refused.
#[test]
fn an_end_beside_its_glue_stays_when_a_group_is_fitted_within_its_steps() {
    let fitted = |was: &Document, steps: &mut u64| {
        let mut doc = beside_its_glue("3");
        let changes =
            Changes { cells: vec![(SheetRef::Shape(Reader::new(&doc).find(1, 1).unwrap()), CellAddr::direct("PinX"))], ..Changes::default() };
        let done = settle_refitted(&mut doc, was, 1, &changes, steps);
        let line = SheetRef::Shape(Reader::new(&doc).find(1, 2).unwrap());
        done.map(|()| Reader::new(&doc).number(&line, "EndX"))
    };
    let (mut kept, mut followed) = (1_000, 1_000);
    assert_eq!(fitted(&beside_its_glue("3"), &mut kept).unwrap(), 4.0);
    assert_eq!(fitted(&beside_its_glue("1"), &mut followed).unwrap(), 3.0);
    assert!(kept < followed && followed < 1_000, "the pass of an end that stays is made twice: {kept} and {followed} left");
    let mut few = 1_000 - kept - 1;
    assert!(fitted(&beside_its_glue("3"), &mut few).is_err(), "one step too few");
}
