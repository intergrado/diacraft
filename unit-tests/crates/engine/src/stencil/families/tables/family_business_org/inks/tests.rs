//! Which cells of a card are calls of the theme, look by look and kind by kind.

use diacraft_doc::Lookup;

use super::*;
use crate::stencil::{Units, build_master_in, hooks, theme_call};

/// The calls of the shapes of the card of `kind` in `look`: the place of each shape and its cells that ask the theme, but for the face of its words.
fn calls(look: Look, kind: Kind) -> Vec<(Vec<usize>, &'static str, Rgb)> {
    let spec = hooks::master_of(look, kind).unwrap_or_else(|| panic!("no {kind:?} of {look:?}"));
    let master = build_master_in(spec, 1, Units::Metric);
    let mut found = Vec::new();
    let mut work = vec![(Vec::new(), &**master.shapes.get(0).unwrap())];
    while let Some((at, shape)) = work.pop() {
        for name in ["LineColor", "FillForegnd"] {
            if let Some(own) = shape.sheet.cell(name).and_then(theme_call::own_colour) {
                found.push((at.clone(), name, own));
            }
        }
        if let Lookup::Found(cell) = shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color"))
            && let Some(own) = theme_call::own_colour(cell)
        {
            found.push((at.clone(), "Color", own));
        }
        work.extend(shape.children.iter().enumerate().map(|(n, child)| ([at.clone(), vec![n]].concat(), &**child)));
    }
    found.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    found
}

fn names(look: Look, kind: Kind) -> Vec<(Vec<usize>, &'static str)> {
    calls(look, kind).into_iter().map(|(at, name, _)| (at, name)).collect()
}

#[test]
fn the_edge_and_the_band_of_a_card_with_an_open_body_ask_the_theme() {
    let edge_and = |parts: &[usize]| {
        let mut all = vec![(Vec::new(), "LineColor")];
        all.extend(parts.iter().map(|part| (vec![*part], "FillForegnd")));
        all
    };
    for kind in Kind::POSITIONS {
        for look in [Look::Outline, Look::Spacious, Look::SideBar, Look::Split] {
            assert_eq!(names(look, kind), edge_and(&[0]), "{look:?} {kind:?}");
        }
        assert_eq!(names(Look::Tab, kind), edge_and(&[0, 2]), "Tab {kind:?}");
        assert_eq!(names(Look::Underline, kind), [(vec![0], "FillForegnd")], "Underline {kind:?}, which has no edge");
    }
}

/// A band asks for the fill and a rule for the line colour, and a vacancy for grey in both. A band whose own style is white in some variant of a theme has one that is white in none.
#[test]
fn a_band_asks_for_the_fill_a_rule_for_the_line_and_a_vacancy_for_grey() {
    for (look, band) in
        [(Look::Outline, false), (Look::Spacious, false), (Look::SideBar, false), (Look::Split, true), (Look::Tab, true), (Look::Underline, false)]
    {
        for kind in Kind::POSITIONS {
            let master = build_master_in(hooks::master_of(look, kind).unwrap(), 1, Units::Metric);
            let first = &master.shapes.get(0).unwrap().children.get(0).unwrap().sheet;
            let asks = match (kind, band) {
                (Kind::Vacancy, false) => Asks::Grey,
                (Kind::Vacancy, true) => Asks::PaleGrey,
                (_, false) => Asks::Line,
                (_, true) => Asks::Fill,
            };
            let own = theme_call::own_colour(first.cell("FillForegnd").unwrap()).unwrap();
            assert_eq!(first.cell("FillForegnd"), Some(&call(asks, own)), "{look:?} {kind:?}");
            let style = first.cell("QuickStyleFillMatrix").unwrap().value.as_ref().unwrap().text().to_owned();
            let want = match kind {
                Kind::Executive | Kind::Staff => "101",
                Kind::Manager if band => "1",
                _ if band => "2",
                Kind::Manager => "102",
                Kind::Position => "100",
                _ => "103",
            };
            assert_eq!(style, want, "{look:?} {kind:?}");
        }
    }
}

/// A tall Stack card is the band's colour, with a white panel over it: the panel is its body, and the title and the name stand on the band. The name draws no ground, so it takes the title's colour.
#[test]
fn on_a_tall_stack_card_the_card_is_the_band_and_its_words_ask_the_theme_too() {
    let tall = names(Look::Stack, Kind::Manager);
    assert_eq!(tall, [(vec![], "Color"), (vec![], "FillForegnd"), (vec![], "LineColor"), (vec![2], "FillForegnd")]);
    let master = build_master_in(hooks::master_of(Look::Stack, Kind::Manager).unwrap(), 1, Units::Metric);
    let card = master.shapes.get(0).unwrap();
    let words = |shape: &Shape| match shape.sheet.lookup(&CellAddr::in_row("Character", None, RowKey::Ix(0), "Color")) {
        Lookup::Found(cell) => cell.clone(),
        _ => panic!("no colour of the words"),
    };
    let name = words(card.children.get(2).unwrap().children.get(0).unwrap());
    assert_eq!((name.formula.text(), &name.value), (Some("Sheet.5!Char.Color"), &words(card).value));
    assert_eq!(names(Look::Stack, Kind::Staff), [(vec![], "LineColor"), (vec![0], "FillForegnd"), (vec![2], "FillForegnd")], "a slim one");
}

#[test]
fn a_look_whose_whole_card_is_coloured_is_left_as_it_is_drawn() {
    for look in [Look::Shaded, Look::Round, Look::Raised] {
        assert_eq!(names(look, Kind::Manager), [], "{look:?}");
    }
    assert_eq!(names(Look::Compact, Kind::Manager), []);
}

/// With no theme each part has the ink that the look gives its rank.
#[test]
fn the_default_of_each_call_is_the_ink_of_the_rank() {
    let inks = |kind| calls(Look::Outline, kind).into_iter().map(|(_, _, own)| own).collect::<Vec<_>>();
    for kind in Kind::POSITIONS {
        let ink = super::super::look::rank_ink(Look::Outline, kind);
        assert_eq!(inks(kind), [ink, ink], "{kind:?}");
    }
}

#[test]
fn two_ranks_have_other_numbers() {
    let of = |kind| quick(kind).colour;
    let all = Kind::POSITIONS.map(of);
    assert_eq!(all, [101, 102, 100, 103, 103, 103, 101]);
}
