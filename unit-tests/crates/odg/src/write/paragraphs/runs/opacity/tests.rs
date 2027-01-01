use diacraft_doc::{Cell, CellName, Row, Value};

use super::*;
use crate::read::values::names::Ns;
use crate::write::paragraphs::runs::{changes, row_props};
use crate::write::styling::stylemap::{Op, Val};

/// What a run's row of the cells `cells` comes to.
fn row(cells: &[(&str, Cell)]) -> Arc<Props> {
    let mut row = Row::default();
    for (name, cell) in cells {
        row.cells.insert(CellName::new(name), cell.clone());
    }
    row_props(&row, false, &|_| None).unwrap().unwrap()
}

fn number(value: f64) -> Cell {
    Cell::constant(Value::from_number(value).unwrap())
}

/// The attributes `ops` write, `None` for one they take out.
fn attributes(ops: &[Op]) -> Vec<(&'static str, Option<String>)> {
    let said = |op: &Op| match &op.val {
        Val::Text(text) => Some(text.clone()),
        Val::Length(inches) => Some(inches.to_string()),
        Val::Remove => None,
    };
    let mut all: Vec<_> = ops.iter().map(|op| (op.local, said(op))).collect();
    all.sort_unstable();
    all
}

fn is(text: &str) -> Option<String> {
    Some(text.to_owned())
}

#[test]
fn an_automatic_run_says_nothing_of_itself() {
    let props = row(&[("Color", Cell::automatic_colour()), ("ColorTrans", number(0.0))]);
    assert!(props.ops.is_empty(), "{:?}", props.ops);
    assert_ne!(props.key, row(&[("Color", Cell::text_constant("#000000")), ("ColorTrans", number(0.0))]).key);
}

#[test]
fn an_automatic_run_says_so_where_a_colour_stands_above_it() {
    let props = row(&[("Color", Cell::automatic_colour())]);
    let said = Above { coloured: true, ..Above::default() }.say(&props);
    assert_eq!(attributes(&said.ops), [("use-window-font-color", is("true"))]);
    assert!(said.ops.iter().all(|op| op.ns == Ns::Style));
    assert!(is_same(&Above { full: true, ..Above::default() }.say(&props), &props), "nothing of it is see-through");
}

#[test]
fn an_opaque_run_says_a_full_share_and_an_automatic_one_none() {
    let (red, automatic) = (Cell::text_constant("#ff0000"), Cell::automatic_colour());
    let share = |colour: &Cell| {
        let said = Above { full: true, ..Above::default() }.say(&row(&[("Color", colour.clone()), ("ColorTrans", number(0.0))]));
        said.ops.iter().find(|op| op.local == "opacity").map(|op| op.val.clone())
    };
    assert_eq!(share(&red), Some(Val::Text("100%".to_owned())));
    assert_eq!(share(&automatic), Some(Val::Text("0%".to_owned())));
}

#[test]
fn a_run_that_names_no_colour_and_no_share_is_given_as_it_is() {
    let props = row(&[("Style", number(1.0))]);
    assert!(is_same(&said_in_full(&props), &props));
    let share = row(&[("ColorTrans", number(0.5))]);
    assert!(is_same(&said_in_full(&share), &share), "nobody asked what colour the words have");
}

#[test]
fn a_share_is_written_with_the_colour_that_the_words_have() {
    let of = |shown: Shown, cells: &[(&str, Cell)]| attributes(&Above { shown, ..Above::default() }.say(&row(cells)).ops);
    let (half, red) = (("ColorTrans", number(0.5)), Shown::OfTheRoot("#ff0000".to_owned()));
    let with = |colour: &str| [("color", is(colour)), ("opacity", is("50%")), ("use-window-font-color", None)];
    assert_eq!(of(red.clone(), std::slice::from_ref(&half)), with("#ff0000"));
    assert_eq!(of(Shown::Automatic, std::slice::from_ref(&half)), with("#000000"));
    assert_eq!(of(Shown::Given, std::slice::from_ref(&half)), [("opacity", is("50%"))], "the colour stands above the run");
    let marked = [("Color", Cell::automatic_colour()), half];
    for shown in [red, Shown::Automatic, Shown::Given] {
        assert_eq!(of(shown, &marked), with("#000000"));
    }
}

#[test]
fn an_opaque_run_of_no_colour_under_see_through_letters_says_none_where_its_letters_are_automatic() {
    let share = |shown: Shown| attributes(&Above { full: true, shown, ..Above::default() }.say(&row(&[("ColorTrans", number(0.0))])).ops);
    assert_eq!(share(Shown::Automatic), [("opacity", is("0%"))]);
    assert_eq!(share(Shown::OfTheRoot("#000000".to_owned())), [("opacity", is("100%"))]);
    let under_a_colour = Above { full: true, shown: Shown::Automatic, coloured: true, ..Above::default() }.say(&row(&[("ColorTrans", number(0.0))]));
    assert_eq!(attributes(&under_a_colour.ops), [("opacity", is("100%"))], "it is written with the colour it shows");
}

#[test]
fn a_row_has_another_key_under_a_style_that_makes_it_say_more() {
    let red = row(&[("Color", Cell::text_constant("#ff0000"))]);
    let marked = row(&[("Color", Cell::automatic_colour()), ("Size", number(0.25))]);
    let half = Above { share: Some("50%".to_owned()), ..Above::default() };
    assert_ne!(half.say(&red).key, Above::default().say(&red).key);
    assert_ne!(said_in_full(&marked).key, marked.key);
    // The run of a share that is given a colour is the run read back with that colour.
    let see_through = row(&[("Color", Cell::automatic_colour()), ("ColorTrans", number(0.5)), ("Size", number(0.25))]);
    let black = row(&[("Color", Cell::text_constant("#000000")), ("ColorTrans", number(0.5)), ("Size", number(0.25))]);
    assert_eq!(Above { shown: Shown::Automatic, ..Above::default() }.say(&see_through).key, black.key);
}

#[test]
fn a_colour_given_to_an_automatic_run_takes_the_mark_and_its_share_away() {
    let (size, opaque) = (number(0.25), number(0.0));
    let was = row(&[("Color", Cell::automatic_colour()), ("ColorTrans", opaque.clone()), ("Size", size.clone())]);
    let now = row(&[("Color", Cell::text_constant("#008000")), ("ColorTrans", opaque), ("Size", size)]);
    let (was, now) = (Above::default().say(&was), Above::default().say(&now));
    let (ops, _) = changes(&was, &now);
    assert_eq!(attributes(&ops), [("color", is("#008000")), ("opacity", None), ("use-window-font-color", None)]);
    let (back, _) = changes(&now, &was);
    assert_eq!(attributes(&back), [("color", None), ("opacity", None), ("use-window-font-color", None)]);
}

#[test]
fn a_change_of_another_group_leaves_the_mark_alone() {
    let was = row(&[("Color", Cell::automatic_colour()), ("Style", number(0.0))]);
    let now = row(&[("Color", Cell::automatic_colour()), ("Style", number(1.0))]);
    let (ops, _) = changes(&was, &now);
    assert!(ops.iter().all(|op| !matches!(op.local, "color" | "use-window-font-color" | "opacity")), "{ops:?}");
}

fn is_same(a: &Arc<Props>, b: &Arc<Props>) -> bool {
    Arc::ptr_eq(a, b)
}
