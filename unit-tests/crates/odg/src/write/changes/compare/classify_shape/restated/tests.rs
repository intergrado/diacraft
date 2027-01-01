use diacraft_doc::{Cell, CellName, Sheet, Value};

use super::{Said, cells, color_over_a_hatch, writes_a_plain_fill};
use crate::write::styling::fx::{Fill, GradientKey};
use crate::write::styling::stylemap::{CellVal, StyleEdit};

/// The name of a linear gradient of DiaCraft's own.
const NAME: &str = "DiaCraft_20_gradient_20_0_20_0_20_a4aab4p0_20_6f7c90p1000";

fn number(value: f64) -> Option<CellVal> {
    Some(CellVal { text: value.to_string(), number: Some(value), unit: None, automatic: false })
}

/// What the markup says after `edit` of the cells of a shape whose fill, gradient switch, sizes of the line ends and two margins hold formulas.
fn said(edit: &StyleEdit) -> Vec<(&'static str, Said)> {
    let mut sheet = Sheet::default();
    for name in ["FillPattern", "FillGradientEnabled", "BeginArrowSize", "EndArrowSize", "LeftMargin", "TopMargin"] {
        sheet.cells.insert(CellName::new(name), Cell::with_formula("1+1", Some(Value::from_text("2"))));
    }
    let mut delta = None;
    cells(edit, &sheet, false, &mut delta);
    delta.map(|delta| delta.restated).unwrap_or_default()
}

/// An end drawn anew says the size it is drawn in, one that is taken away says none, and an edit of neither says nothing.
#[test]
fn an_end_says_the_size_it_is_drawn_in() {
    let edit = |changes, line| StyleEdit { changes, line, ..StyleEdit::default() };
    let of = |size: f64| Said::Number(size);
    assert_eq!(said(&edit(vec![("EndArrow", number(4.0))], vec![("EndArrow", 4.0), ("EndArrowSize", 3.0)])), [("EndArrowSize", of(3.0))]);
    assert_eq!(said(&edit(vec![("EndArrow", number(4.0))], vec![("EndArrow", 4.0)])), [("EndArrowSize", of(2.0))], "medium where nothing says");
    assert_eq!(said(&edit(vec![("EndArrow", number(0.0))], vec![("EndArrow", 0.0), ("EndArrowSize", 3.0)])), [("EndArrowSize", Said::Nothing)]);
    assert_eq!(
        said(&edit(vec![("EndArrow", None)], vec![("EndArrowSize", 3.0)])),
        [("EndArrowSize", Said::Nothing)],
        "an end the shape holds no more"
    );
    assert_eq!(said(&edit(vec![("BeginArrowSize", number(1.0))], vec![("BeginArrow", 4.0)])), [("BeginArrowSize", of(1.0))]);
    assert_eq!(said(&edit(vec![("BeginArrowSize", number(1.0))], vec![])), [("BeginArrowSize", Said::Nothing)], "a size beside no end");
    assert!(said(&edit(vec![("LineWeight", number(0.1))], vec![("EndArrow", 4.0), ("EndArrowSize", 3.0)])).is_empty());
}

/// Over a hatch from above, a fill that is written anew keeps no fingerprint of its color, and an edit that writes no fill notes nothing.
#[test]
fn a_fill_written_over_a_hatch_keeps_no_fingerprint_of_its_color() {
    let mut delta = None;
    color_over_a_hatch(&StyleEdit { changes: vec![("LineWeight", number(0.1))], ..StyleEdit::default() }, &mut delta);
    assert!(delta.is_none());
    color_over_a_hatch(&StyleEdit { fx_off: Some("solid"), ..StyleEdit::default() }, &mut delta);
    assert_eq!(delta.map(|delta| delta.restated), Some(vec![("FillForegnd", Said::Unjudged)]));
}

/// The kind of the fill that an edit writes says the pattern and the switch of the gradient.
#[test]
fn the_kind_of_a_fill_says_the_pattern_and_the_switch() {
    let both = |pattern, switch| vec![("FillPattern", pattern), ("FillGradientEnabled", switch)];
    let (zero, one) = (Said::Number(0.0), Said::Number(1.0));
    assert_eq!(said(&StyleEdit { fill_kind: Some("solid"), ..StyleEdit::default() }), both(one, zero));
    assert_eq!(said(&StyleEdit { fx_off: Some("none"), ..StyleEdit::default() }), both(zero, zero));
    assert_eq!(said(&StyleEdit { changes: vec![("FillPattern", None)], ..StyleEdit::default() }), both(Said::Unjudged, Said::Unjudged));
    assert_eq!(said(&StyleEdit { changes: vec![("FillPattern", number(0.0))], ..StyleEdit::default() }), [("FillGradientEnabled", zero)]);
    assert!(said(&StyleEdit { changes: vec![("FillForegnd", number(2.0))], ..StyleEdit::default() }).is_empty());
}

/// A cell that is a plain value is in no data, and an edit of a shape of a plain file gives it none.
#[test]
fn a_plain_cell_is_not_noted() {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("EndArrowSize"), Cell::constant(Value::from_text("2")));
    let mut delta = None;
    cells(&StyleEdit { changes: vec![("EndArrow", number(4.0))], fill_kind: Some("solid"), ..StyleEdit::default() }, &sheet, false, &mut delta);
    assert!(delta.is_none());
}

/// **The pattern and the switch of a shape with data are noted as plain values and where the shape holds none**, for the data may carry the one and say that the other is gone: a kind of fill that is written says
/// both, and a style that says none any more says nothing of either.
#[test]
fn the_cells_of_a_fill_are_noted_for_a_shape_with_data() {
    let gradient = StyleEdit { fx: Some(Fill::Gradient(GradientKey::of_name(NAME).unwrap())), ..StyleEdit::default() };
    let solid = StyleEdit { fx_off: Some("solid"), ..StyleEdit::default() };
    let unsaid = StyleEdit { changes: vec![("FillPattern", None)], ..StyleEdit::default() };
    let noted = |edit: &StyleEdit, held: &[(&str, &str)]| {
        let mut sheet = Sheet::default();
        for (name, value) in held {
            sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_text(value)));
        }
        let mut delta = None;
        cells(edit, &sheet, true, &mut delta);
        delta.map(|delta| delta.restated).unwrap_or_default()
    };
    let both = |pattern, switch| vec![("FillPattern", pattern), ("FillGradientEnabled", switch)];
    let (zero, one) = (Said::Number(0.0), Said::Number(1.0));
    assert_eq!(noted(&gradient, &[("FillPattern", "10")]), both(Said::Unjudged, Said::Unjudged), "a switch that is gone");
    assert_eq!(
        noted(&gradient, &[("FillPattern", "33"), ("FillGradientEnabled", "0")]),
        both(Said::Unjudged, one),
        "a switch that is off beside a pattern that is a gradient"
    );
    let turned_off = StyleEdit { fill_kind: Some("solid"), ..gradient.clone() };
    assert_eq!(
        noted(&turned_off, &[("FillPattern", "33"), ("FillGradientEnabled", "0")]),
        both(Said::Unjudged, one),
        "a gradient beside another kind"
    );
    assert_eq!(noted(&solid, &[("FillPattern", "10")]), both(Said::Unjudged, zero), "a pattern that the data carries");
    assert_eq!(noted(&solid, &[]), both(one, zero), "a shape that holds neither");
    assert!(noted(&unsaid, &[]).is_empty(), "a style with no fill of its own");
    let none = StyleEdit { changes: vec![("FillPattern", number(0.0))], ..StyleEdit::default() };
    assert_eq!(noted(&none, &[("FillPattern", "0"), ("FillGradientEnabled", "1")]), [("FillGradientEnabled", zero)]);
}

/// **The size of a line end is noted for a shape with data as a plain value too**, which the data holds beside another program's marker and a new weight, and so is a margin.
#[test]
fn the_sizes_and_the_margins_are_noted_for_a_shape_with_data() {
    let mut sheet = Sheet::default();
    sheet.cells.insert(CellName::new("EndArrowSize"), Cell::constant(Value::from_text("4")));
    let noted = |edit: &StyleEdit| {
        let mut delta = None;
        cells(edit, &sheet, true, &mut delta);
        delta.map(|delta| delta.restated).unwrap_or_default()
    };
    let end = |arrow: f64| StyleEdit {
        changes: vec![("EndArrow", number(arrow))],
        line: vec![("EndArrow", arrow), ("EndArrowSize", 4.0)],
        ..StyleEdit::default()
    };
    assert_eq!(noted(&end(13.0)), [("EndArrowSize", Said::Number(4.0))]);
    assert_eq!(noted(&end(0.0)), [("EndArrowSize", Said::Nothing)], "an end that is taken away");
    let margins = StyleEdit { changes: vec![("TopMargin", number(0.3))], margins: vec![("TopMargin", number(0.3))], ..StyleEdit::default() };
    let nothing = ["BottomMargin", "LeftMargin", "RightMargin"].map(|name| (name, Said::Nothing));
    let mut got = noted(&margins);
    got.sort_by_key(|(name, _)| *name);
    assert_eq!(got, [&nothing[..], &[("TopMargin", Said::Number(0.3))]].concat());
}

/// The four margins are written together, so an edit of one says what the others are written as.
#[test]
fn a_margin_says_the_others() {
    let edit = StyleEdit {
        changes: vec![("RightMargin", number(0.3))],
        margins: vec![("LeftMargin", number(0.2)), ("RightMargin", number(0.3))],
        ..StyleEdit::default()
    };
    assert_eq!(said(&edit), [("TopMargin", Said::Nothing), ("LeftMargin", Said::Number(0.2))]);
}

/// **Each cell whose markup an edit writes has one note and no other cell has any**, for every edit of two cells beside every kind of a fill, of a shape that holds formulas, plain values or nothing of them.
#[test]
fn an_edit_of_any_two_cells_notes_each_cell_that_it_writes_once() {
    const CELLS: [&str; 9] =
        ["BeginArrow", "BeginArrowSize", "EndArrow", "EndArrowSize", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin", "FillPattern"];
    let gradient = StyleEdit { fx: Some(Fill::Gradient(GradientKey::of_name(NAME).unwrap())), ..StyleEdit::default() };
    let kinds = [
        StyleEdit::default(),
        gradient,
        StyleEdit { fx_off: Some("none"), ..StyleEdit::default() },
        StyleEdit { fx_off: Some("solid"), ..StyleEdit::default() },
        StyleEdit { fill_kind: Some("solid"), ..StyleEdit::default() },
    ];
    let numbers = [None, number(0.0), number(1.0), number(10.0)];
    let held = [None, Some(Cell::constant(Value::from_text("1"))), Some(Cell::with_formula("1+1", Some(Value::from_text("2"))))];
    let pairs = || (0..CELLS.len() * numbers.len()).map(|at| (CELLS[at / numbers.len()], numbers[at % numbers.len()].clone()));
    let mut noted = 0;
    for (kind, held, in_data) in kinds.iter().flat_map(|kind| held.iter().flat_map(move |held| [false, true].map(|data| (kind, held, data)))) {
        let mut sheet = Sheet::default();
        for name in CELLS.into_iter().chain(["FillGradientEnabled"]) {
            sheet.cells.extend(held.clone().map(|cell| (CellName::new(name), cell)));
        }
        for (first, second) in pairs().flat_map(|first| pairs().map(move |second| (first.clone(), second))) {
            // An edit names a cell once: a pair of one and the same is the edit of that cell alone.
            let changes = match first.0 == second.0 {
                true if first != second => continue,
                true => vec![first],
                false => vec![first, second],
            };
            let edit = StyleEdit { changes, ..kind.clone() };
            let mut delta = None;
            cells(&edit, &sheet, in_data, &mut delta);
            let mut got: Vec<&str> = delta.map(|delta| delta.restated).unwrap_or_default().into_iter().map(|(cell, _)| cell).collect();
            got.sort_unstable();
            let mut want = written_by(&edit);
            let is_formula = held.as_ref().is_some_and(|cell| cell.formula != diacraft_doc::FormulaSlot::Absent);
            let has_a_fill = kind != &StyleEdit::default() || !edit.changes.iter().any(|(cell, value)| *cell == "FillPattern" && value.is_none());
            want.retain(|cell| is_formula || (in_data && (has_a_fill || !cell.starts_with("Fill"))));
            assert_eq!(got, want, "{edit:?}, {held:?}, {in_data}");
            noted += got.len();
        }
    }
    assert!(noted > 50_000, "{noted} notes");
}

/// The cells whose markup `edit` writes beside the cells it changes, in the order of their names.
fn written_by(edit: &StyleEdit) -> Vec<&'static str> {
    let is_changed = |names: &[&str]| edit.changes.iter().any(|(cell, _)| names.contains(cell));
    let mut written = Vec::new();
    for (arrow, size) in [("BeginArrow", "BeginArrowSize"), ("EndArrow", "EndArrowSize")] {
        written.extend(is_changed(&[arrow, size]).then_some(size));
    }
    let margins = ["BottomMargin", "LeftMargin", "RightMargin", "TopMargin"];
    if is_changed(&margins) {
        written.extend(margins);
    }
    let pattern = edit.changes.iter().find(|(cell, _)| *cell == "FillPattern").map(|(_, value)| value.as_ref().and_then(|value| value.number));
    let has_a_kind = edit.fx.is_some() || edit.fx_off.is_some() || edit.fill_kind.is_some();
    written.extend((has_a_kind || pattern == Some(None)).then_some("FillPattern"));
    written.extend((has_a_kind || pattern.is_some_and(|number| number.is_none_or(|number| number <= 1.0))).then_some("FillGradientEnabled"));
    written.sort_unstable();
    written
}

/// A plain fill is one by its kind, or by a pattern of 1 that stands alone. A pattern beside a gradient says nothing.
#[test]
fn a_plain_fill_is_told_by_its_kind_or_by_the_number_of_its_pattern() {
    let pattern = |number| vec![("FillPattern", number)];
    assert!(writes_a_plain_fill(&StyleEdit { fill_kind: Some("solid"), ..StyleEdit::default() }));
    assert!(writes_a_plain_fill(&StyleEdit { fx_off: Some("solid"), ..StyleEdit::default() }));
    assert!(writes_a_plain_fill(&StyleEdit { changes: pattern(number(1.0)), ..StyleEdit::default() }));
    let gradient = GradientKey::of_name(NAME).map(Fill::Gradient);
    assert!(gradient.is_some());
    for edit in [
        StyleEdit { fx_off: Some("none"), ..StyleEdit::default() },
        StyleEdit { changes: pattern(number(0.0)), ..StyleEdit::default() },
        StyleEdit { changes: pattern(None), ..StyleEdit::default() },
        StyleEdit { changes: pattern(number(1.0)), fx: gradient, ..StyleEdit::default() },
        StyleEdit { changes: vec![("FillForegnd", number(1.0))], ..StyleEdit::default() },
    ] {
        assert!(!writes_a_plain_fill(&edit), "{edit:?}");
    }
}
