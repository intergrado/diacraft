//! What a save into the file says of a formula that a person set on a glued end: refused in words, which name a connection point that the shape does not have.

use super::*;

/// The other end of a connector whose one end was glued anew keeps the rule: a formula set on it by hand is refused in words, as it is beside no change of glue at all.
#[test]
fn a_formula_on_the_end_whose_glue_is_as_it_was_is_still_refused_beside_a_changed_glue() {
    let mut o = open(&three());
    glue_end(&mut o.doc, C, true, None, point_of(FRAME_A, 1));
    {
        let connector = shape_mut(&mut o.doc, 0, C);
        let sheet = Arc::make_mut(&mut connector.sheet);
        let like = sheet.cells.get("EndX").cloned().unwrap_or_default();
        sheet.cells.insert(CellName::new("EndX"), cell_like(&like, Some("BeginX+1"), cm(12.0)));
    }
    match real(&o.doc, &o.bytes, &o.index) {
        Err(diacraft_odg::WriteError::Unsupported(words)) => {
            assert!(words.contains("a formula or another attribute set on the end of a connector"), "{words}")
        }
        other => panic!("a formula on an end whose glue is as it was was not refused: {:?}", other.map(|w| w.edited)),
    }
}

/// A formula on a glued end that names a connection point its shape does not have says what is wrong and what to do; any other formula on an end keeps the words it had.
#[test]
fn a_formula_on_the_end_that_names_a_missing_connection_point_says_what_to_do() {
    let words_of = |cell: &str, formula: &str| {
        let mut o = open(&three());
        {
            let connector = shape_mut(&mut o.doc, 0, C);
            let sheet = Arc::make_mut(&mut connector.sheet);
            let like = sheet.cells.get(cell).cloned().unwrap_or_default();
            sheet.cells.insert(CellName::new(cell), cell_like(&like, Some(formula), cm(12.0)));
        }
        match real(&o.doc, &o.bytes, &o.index) {
            Err(diacraft_odg::WriteError::Unsupported(words)) => words,
            other => panic!("a formula on an end whose glue is as it was was not refused: {:?}", other.map(|w| w.edited)),
        }
    };
    let missing = format!("PAR(PNT(Sheet.{B}!Connections.X9,Sheet.{B}!Connections.Y9))");
    for cell in ["EndX", "EndY"] {
        assert_eq!(words_of(cell, &missing), "the end of a connector glued to a connection point that its shape does not have", "{cell}");
    }
    assert!(
        words_of("EndX", "BeginX+1").contains("a formula or another attribute set on the end of a connector"),
        "another formula keeps the words it had"
    );
}

/// A drawing whose glued end names a connection point that is not there is still saved as a new `.odg`: the formula is carried with the new connector, and the save adds no refusal.
#[test]
fn a_new_odg_with_an_end_that_names_a_missing_connection_point_is_saved() {
    let mut o = open(&three());
    let formula = format!("PAR(PNT(Sheet.{B}!Connections.X9,Sheet.{B}!Connections.Y9))");
    {
        let connector = shape_mut(&mut o.doc, 0, C);
        let sheet = Arc::make_mut(&mut connector.sheet);
        for cell in ["EndX", "EndY"] {
            let like = sheet.cells.get(cell).cloned().unwrap_or_default();
            sheet.cells.insert(CellName::new(cell), cell_like(&like, Some(&formula), cm(12.0)));
        }
    }
    let saved = diacraft_odg::write_with(&o.doc, None, &diacraft_odg::WriteOptions::default());
    assert!(saved.is_ok(), "the new file is refused: {:?}", saved.err().map(|e| e.for_a_person()));
}
