//! The cards of an organization chart under every theme and pair of variants: what tells one level from another stays to be seen.

use diacraft_engine::Session;
use diacraft_engine::formatting::{Rgb, ShapeLook, look_of};
use serde_json::json;

use super::{THEMES, WHITE, doc, of, shape};
use crate::draw::shapes::edit::drop_shape;
use crate::{blank_session, run};

const KINDS: [&str; 7] = ["executive", "manager", "position", "assistant", "consultant", "vacancy", "staff"];
const VACANCY: usize = 5;

/// A page with a card of each kind of the family `family`, each with its first member: the band, the rule or the bar, and on a tall Stack card the white panel. A card takes the family of its page when it
/// is dropped, so the page is given the family.
fn page_of(family: &str) -> (Session, Vec<[u32; 2]>) {
    let mut s = blank_session();
    let cards =
        [1.5, 4.0, 6.5, 9.0, 11.5, 14.0, 16.5].into_iter().zip(KINDS).map(|(x, kind)| drop_shape(&mut s, &format!("orgchart.{kind}"), x, 5.0));
    let cards: Vec<u32> = cards.collect();
    run(&mut s, "orgchart.change_family", json!({"page": 1, "family": family, "layout": false}));
    let pairs = cards.into_iter().map(|card| [card, shape(&s, card).children.get(0).unwrap().id]).collect();
    (s, pairs)
}

/// Puts each theme with each pair of its variants on the page and asks `check` for each.
fn on_every_theme(s: &mut Session, mut check: impl FnMut(&Session, &str)) {
    for theme in THEMES {
        run(s, "theme.apply", json!({"theme": theme}));
        for (colors, styles) in (0..4).flat_map(|colors| (0..4).map(move |styles| (colors, styles))) {
            run(s, "theme.variant", json!({"colors": colors, "styles": styles}));
            check(s, &format!("{theme}, colours {colors}, styles {styles}"));
        }
    }
}

/// The looks of the cards and of their first members, card by card.
fn looks(s: &Session, cards: &[[u32; 2]]) -> Vec<[ShapeLook; 2]> {
    let all = look_of(doc(s), 1, &cards.concat()).unwrap();
    all.chunks(2).map(|pair| [pair[0].clone(), pair[1].clone()]).collect()
}

/// The band of a card is never the colour of the card, on any theme and variant. Catches the levels whose own style is white: their family lost its mark.
#[test]
fn no_band_has_the_colour_of_its_card() {
    let white = Rgb(255, 255, 255);
    for family in ["orgchart-split", "orgchart-tab", "orgchart-stack"] {
        let (mut s, cards) = page_of(family);
        on_every_theme(&mut s, |s, what| {
            for (kind, [card, first]) in KINDS.iter().zip(looks(s, &cards)) {
                // The executive and the manager of Stack are the band themselves, with the white panel over it.
                let tall = family == "orgchart-stack" && ["executive", "manager"].contains(kind);
                let (band, body) = if tall { (card.fill, first.fill) } else { (first.fill, card.fill) };
                assert!(band.is_some_and(|band| band != white) && band != body, "{what}: {family} {kind}: {band:?} on {body:?}");
            }
        });
    }
}

/// A vacancy is told from the levels beside it by its edge and its mark, which are the theme's neutral grey in each of the seven families.
#[test]
fn a_vacancy_is_grey_beside_the_other_levels() {
    let is_grey = |Rgb(r, g, b): Rgb| r.max(g).max(b) - r.min(g).min(b) <= 16;
    for family in ["orgchart", "orgchart-tab", "orgchart-stack", "orgchart-spacious", "orgchart-side-bar", "orgchart-underline", "orgchart-split"] {
        let (mut s, cards) = page_of(family);
        let marks = |[card, first]: &[ShapeLook; 2]| if family == "orgchart-underline" { [first.fill; 2] } else { [card.line, first.fill] };
        on_every_theme(&mut s, |s, what| {
            let shown = looks(s, &cards);
            let vacancy = marks(&shown[VACANCY]);
            assert!(vacancy.iter().all(|mark| mark.is_some_and(is_grey)), "{what}: {family}: {vacancy:?}");
            for (kind, beside) in KINDS.iter().zip(&shown).filter(|(kind, _)| **kind != "vacancy") {
                let others = marks(beside);
                assert!(others[0] != vacancy[0] && others[1] != vacancy[1], "{what}: {family} {kind}: {others:?} beside {vacancy:?}");
            }
        });
    }
}

/// On every theme and pair of variants the title and the name of a tall Stack card read on the band they stand on. Catches a name that goes by the paper, for it draws no ground.
#[test]
fn on_every_theme_and_pair_of_variants_the_name_of_a_card_reads_on_its_band() {
    use crate::theme::colours::theme_text_on_fill::worst_contrast;
    let (mut s, all) = page_of("orgchart-stack");
    let cards = [all[0][0], all[1][0]];
    // The rule over the band, the third member, holds the name.
    let names = cards.map(|card| shape(&s, card).children.get(2).unwrap().children.get(0).unwrap().id);
    on_every_theme(&mut s, |s, what| {
        for (card, name) in look_of(doc(s), 1, &cards).unwrap().into_iter().zip(look_of(doc(s), 1, &names).unwrap()) {
            let ratio = worst_contrast(&card).unwrap();
            assert!(ratio >= 4.5, "{what}, card {}: {ratio}", card.id);
            assert_eq!(name.color, card.color, "{what}: the name of card {}", card.id);
        }
    });
    run(&mut s, "theme.apply", json!({"theme": "none"}));
    for id in [cards, names].concat() {
        assert_eq!(of(&mut s, id, "color"), WHITE, "with no theme");
    }
}
