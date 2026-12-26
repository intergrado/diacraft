//! A finished English reason in the language shown: the row that fits it, the values that stay as they are, and that every row of the list is found again by its own text.
//!
//! A test installs catalogs for the whole process (nextest runs each test in its own).

use std::borrow::Cow;
use std::collections::BTreeMap;

use craft_i18n::catalog::unescape;
use diacraft_i18n::limits::MAX_REASON_BYTES;
use diacraft_i18n::{Catalogs, Lang, install, provide, reason, set_language};

const GERMAN: &str = "@msg\tthe page has no shapes\tdie Seite hat keine Shapes\n\
    @msg\tno page is called {name}\tkeine Seite heißt {name}\n\
    @msg\tthe picture {name} was not read: {why}\tdas Bild {name} wurde nicht gelesen: {why}\n\
    @msg\tnothing was saved: {error2}\tnichts wurde gespeichert: {error2}\n\
    @msg\tnot moved: {first}, {second}\tnicht bewegt: {first}, {second}\n\
    @msg\tthese are not in the drawing: {a}, {b}, {c}, {d}, {f}\tnicht in der Zeichnung: {a}, {b}, {c}, {d}, {f}\n\
    \tPlan\tEntwurf\n";

const RUSSIAN: &str = "@msgplural\t{n} shape was left out|{n} shapes were left out\t{n} фигура пропущена|{n} фигуры пропущены|{n} фигур пропущено\n";

/// The list of the words to translate, as `cargo xtask i18n extract` writes it.
const LIST: &str = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../i18n/app/source.tsv"));

/// The fewest reasons the list holds: fewer means that it was written without them.
const FEWEST_REASONS: usize = 1_000;

/// A reason of the list: its context, and its text or the two forms of its count.
struct Listed {
    context: String,
    english: String,
}

/// Shows the texts of `catalog` in the language `code` from now on.
fn show(code: &str, catalog: &str) {
    let catalogs = install(Catalogs::from_owned(code, catalog));
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    set_language(catalogs.lang(code).expect("the language of the catalog"));
}

/// Whether `reason` gives the English text back as it is.
fn stays(english: &str) -> bool {
    matches!(reason(english), Cow::Borrowed(same) if same == english)
}

#[test]
fn a_reason_with_no_value_is_its_row() {
    show("de", GERMAN);
    assert_eq!(reason("the page has no shapes"), "die Seite hat keine Shapes");
}

#[test]
fn a_value_stays_as_it_is_in_its_place() {
    show("de", GERMAN);
    assert_eq!(reason("no page is called Ground floor"), "keine Seite heißt Ground floor");
}

/// The words of a row fit round two notes or more, with the end of one and the beginning of the next as its value: such a text is said note by note, or not at all.
#[test]
fn the_value_of_a_row_never_holds_the_joint_of_two_notes() {
    show("de", "@msg\tshape {id} went away\tShape {id} ist weg\n");
    assert_eq!(reason("shape 4 went away; shape 5 went away"), "Shape 4 ist weg; Shape 5 ist weg");
    let many = vec!["shape 4 went away"; 17].join("; ");
    assert!(stays(&many), "{}", reason(&many));
    assert!(stays("shape 4 went away; no row of this; shape 5 went away"));
    assert!(stays("shape 4 went away. no row of this. shape 5 went away"));
    // A name in quotation marks may hold anything, and one word before a full stop ends no sentence.
    assert_eq!(reason("shape \"Pump; north. Old\" went away"), "Shape \"Pump; north. Old\" ist weg");
    assert_eq!(reason("shape St. Louis went away"), "Shape St. Louis ist weg");
}

#[test]
fn a_name_that_is_itself_the_text_of_a_row_stays() {
    show("de", GERMAN);
    assert_eq!(reason("no page is called the page has no shapes"), "keine Seite heißt the page has no shapes");
    assert_eq!(reason("no page is called Plan"), "keine Seite heißt Plan");
}

#[test]
fn a_count_takes_the_form_of_its_number_in_a_language_with_three() {
    show("ru", RUSSIAN);
    assert_eq!(reason("1 shape was left out"), "1 фигура пропущена");
    assert_eq!(reason("2 shapes were left out"), "2 фигуры пропущены");
    assert_eq!(reason("5 shapes were left out"), "5 фигур пропущено");
    assert_eq!(reason("21 shapes were left out"), "21 фигура пропущена");
    assert!(stays("some shapes were left out"), "only a number is a count");
}

#[test]
fn a_reason_in_a_reason_is_looked_up_and_the_names_in_both_stay() {
    show("de", GERMAN);
    assert_eq!(reason("the picture Plan was not read: the page has no shapes"), "das Bild Plan wurde nicht gelesen: die Seite hat keine Shapes");
    assert_eq!(
        reason("nothing was saved: the picture Plan was not read: no page is called the page has no shapes"),
        "nichts wurde gespeichert: das Bild Plan wurde nicht gelesen: keine Seite heißt the page has no shapes"
    );
    assert_eq!(reason("the picture Plan was not read: the disk is full"), "das Bild Plan wurde nicht gelesen: the disk is full");
}

#[test]
fn a_reason_with_no_row_is_the_english_text() {
    show("de", GERMAN);
    assert!(stays("the disk is full"));
    assert!(stays("Plan"), "a word of the window is no reason");
    assert!(stays(""));
}

#[test]
fn english_gives_the_text_back() {
    assert!(stays("the page has no shapes"));
    show("de", GERMAN);
    set_language(Lang::EN);
    assert!(stays("the page has no shapes"));
}

#[test]
fn another_language_and_other_catalogs_give_their_own_answers_at_once() {
    show("de", GERMAN);
    assert_eq!(reason("the page has no shapes"), "die Seite hat keine Shapes");
    show("fr", "@msg\tthe page has no shapes\tla page n’a aucune forme\n");
    assert_eq!(reason("the page has no shapes"), "la page n’a aucune forme");
    show("de", "@msg\tthe page has no shapes\tauf der Seite ist nichts\n");
    assert_eq!(reason("the page has no shapes"), "auf der Seite ist nichts");
}

#[test]
fn a_catalog_given_later_answers_at_once() {
    let catalogs = install(Catalogs::from_owned("de", ""));
    set_language(catalogs.lang("de").expect("German is listed"));
    assert!(stays("the page has no shapes"));
    provide("de", GERMAN).expect("German is offered");
    assert_eq!(reason("the page has no shapes"), "die Seite hat keine Shapes");
}

#[test]
fn a_text_that_repeats_the_words_of_a_row_ends_and_stays_english() {
    show("de", GERMAN);
    let repeated = |lead: &str, times: usize| format!("{lead}x{}", ", x".repeat(times));
    // The five places of this row part the text in about 200 × 200 × 200 × 200 / 24 ways.
    let hostile = repeated("these are not in the drawing: ", 200);
    assert!(stays(&hostile));
    // As the value of a place that is looked up, it stays and the words around it do not.
    assert_eq!(reason(&format!("the picture Plan was not read: {hostile}")), format!("das Bild Plan wurde nicht gelesen: {hostile}"));
    // With two places there are 200 ways, which is few.
    assert_eq!(reason(&repeated("not moved: ", 200)), repeated("nicht bewegt: ", 200));
    assert_eq!(reason(&repeated("these are not in the drawing: ", 4)), repeated("nicht in der Zeichnung: ", 4));
}

#[test]
fn a_text_past_the_bytes_of_a_reason_is_looked_up_whole_or_not_at_all() {
    let long = "x ".repeat(MAX_REASON_BYTES);
    show("de", &format!("@msg\t{}\tsehr lang\n@msg\tno page is called {{name}}\tkeine Seite heißt {{name}}\n", long.trim_end()));
    assert_eq!(reason(long.trim_end()), "sehr lang");
    assert!(stays(&format!("no page is called {long}")));
}

/// The reasons of the list, in its order.
fn listed_reasons() -> Vec<Listed> {
    let rows = LIST.lines().filter(|line| line.starts_with("@msg"));
    rows.filter_map(|line| {
        let mut columns = line.split('\t');
        let context = columns.next()?.to_owned();
        let english = unescape(columns.next()?).expect("an English text the list wrote");
        Some(Listed { context, english })
    })
    .collect()
}

/// `template` with a value for each place: `value` of the number of the place's name in the text. `{{` and `}}` are braces.
fn filled(template: &str, value: impl Fn(&str, usize) -> String) -> String {
    let mut out = String::new();
    let mut numbers: BTreeMap<&str, usize> = BTreeMap::new();
    let mut rest = template;
    while let Some((before, on)) = rest.find(['{', '}']).map(|at| rest.split_at(at)) {
        out.push_str(before);
        let place = (!on.starts_with("{{")).then(|| on.strip_prefix('{')?.split_once('}')).flatten();
        rest = if let Some((name, after)) = place {
            let next = numbers.len();
            out.push_str(&value(name, *numbers.entry(name).or_insert(next)));
            after
        } else {
            out.push_str(&on[..1]);
            &on[2..]
        };
    }
    out.push_str(rest);
    out
}

/// Every row of a reason, filled with values, is found again by itself and by no other row: two rows that fit each other's text would show a person the wrong sentence.
/// The translation of each row here is its number and its English text.
#[test]
fn every_reason_of_the_list_is_found_again_by_its_own_text() {
    let listed = listed_reasons();
    assert!(listed.len() >= FEWEST_REASONS, "the list holds {} reasons: run `cargo xtask i18n extract`", listed.len());
    let marked = |at: usize, english: &str| english.split('|').map(|form| format!("[{at}] {form}")).collect::<Vec<_>>().join("|");
    let row = |(at, row): (usize, &Listed)| {
        let translation = if row.context == "@msgplural" { marked(at, &row.english) } else { format!("[{at}] {}", row.english) };
        format!("{}\t{}\t{}\n", row.context, craft_i18n::catalog::escape(&row.english), craft_i18n::catalog::escape(&translation))
    };
    let catalogs = Catalogs::from_owned("de", &listed.iter().enumerate().map(row).collect::<String>());
    assert!(catalogs.problems().is_empty(), "{:?}", catalogs.problems());
    let german = catalogs.lang("de").expect("the language of the catalog");

    // A name, a name of several words and a number, another one in each place.
    let values: [fn(usize) -> String; 3] = [|at| format!("Zq{at}"), |at| format!("Zq {at} of Zv, Zw"), |at| format!("{}", 70 + at)];
    let mut wrong = Vec::new();
    for (at, row) in listed.iter().enumerate() {
        let is_count = row.context == "@msgplural";
        let forms: Vec<&str> = if is_count { row.english.split('|').collect() } else { vec![&row.english] };
        for (form, english) in forms.into_iter().enumerate() {
            let count = if form == 0 { "1" } else { "7" };
            for value in values {
                let text = filled(english, |name, place| if is_count && name == "n" { count.to_owned() } else { value(place) });
                let found = catalogs.reason(german, &text);
                if found != format!("[{at}] {text}") {
                    wrong.push(format!("`{text}` of the row `{}` is found as `{found}`", row.english));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} texts are found by another row:\n{}", wrong.len(), wrong.join("\n"));
}
