//! The catalogs of the languages built in (or read from a folder) and the lookups in them.

mod composed;
mod messages;

use std::cell::Cell;
use std::collections::HashSet;
use std::fmt::Write as _;
use std::sync::OnceLock;

use craft_i18n::catalog::{escape, parse};
use craft_i18n::{I18n, Lang};

use crate::caps::cap_catalog;
use crate::lang::{ENGLISH, LangInfo};
use crate::limits::MAX_LOCALES;
use crate::negotiate::best_match;
use crate::places;
use composed::{Budget, MOST_DEPTH, Parts};
use messages::Messages;

// `OFFERED` (the languages, by code), `EMBEDDED` (their catalogs) and `SCRIPTS` (every listed language's scripts), written by `build.rs` from
// `i18n/languages.toml`.
include!(concat!(env!("OUT_DIR"), "/languages.rs"));

/// The catalogs of the languages the program is offered in, English first, ready for lookups.
///
/// A lookup that finds no row gives the English text back: nothing here fails. A [`Lang`] is the language of one `Catalogs` and means nothing in another.
pub struct Catalogs {
    i18n: I18n,
    /// English first, then the offered languages by code.
    infos: Vec<LangInfo>,
    /// The language of each of `infos`.
    langs: Vec<Lang>,
    /// The codes whose catalog holds rows: English has none to need.
    rowed: Vec<String>,
    /// The reasons of each language but English.
    messages: Vec<Messages>,
}

impl Catalogs {
    /// The catalogs built into the program: the languages of `i18n/languages.toml` with `app = "offered"`.
    pub fn embedded() -> &'static Catalogs {
        static EMBEDDED_CATALOGS: OnceLock<Catalogs> = OnceLock::new();
        EMBEDDED_CATALOGS.get_or_init(|| {
            let codes: Vec<&str> = OFFERED.iter().map(|info| info.code).collect();
            let (i18n, problems) = I18n::new(EMBEDDED, &codes);
            log_problems("built-in", &problems);
            let rowed = EMBEDDED.iter().filter(|(_, _, own)| holds_rows(own)).map(|(code, _, _)| (*code).to_owned()).collect();
            let messages = EMBEDDED.iter().map(|&(code, _, own)| Messages::built_in(code, own)).collect();
            Catalogs::assemble(i18n, OFFERED.to_vec(), rowed, messages)
        })
    }

    /// Catalogs of English and one locale whose catalog is `text`, held to the numbers of [`crate::limits`]. For a test, which gives it to [`crate::install`], and for a
    /// preview. The locale's code is its name in the list, its scripts are those `i18n/languages.toml` gives it (else Latin), and its text and the
    /// code live to the end of the program.
    pub fn from_owned(locale: &str, text: &str) -> Catalogs {
        let code = locale.to_ascii_lowercase();
        let (text, problems) = cap_catalog(text);
        log_problems(&code, &problems);
        let rowed = if holds_rows(&text) { vec![code.clone()] } else { Vec::new() };
        let messages = vec![Messages::read(&code, &text)];
        let (i18n, problems) = I18n::from_owned([(code.clone(), String::new(), text)], &[code.as_str()]);
        log_problems(&code, &problems);
        let code: &'static str = Box::leak(code.into_boxed_str());
        let scripts = SCRIPTS.iter().find(|(listed, _)| *listed == code).map_or(ENGLISH.scripts, |&(_, scripts)| scripts);
        Catalogs::assemble(i18n, vec![LangInfo { code, name: code, rtl: false, scripts, ai: false, help: false }], rowed, messages)
    }

    /// The built-in catalogs with the rows of `folders` over them: for each (code, text) of a built-in language, the text's rows win over the built-in ones and the rows it
    /// lacks stay. A code that is no built-in language is left out, named in the problems.
    pub(crate) fn overlaid(folders: &[(String, String)]) -> (Catalogs, Vec<String>) {
        let mut problems = Vec::new();
        let mut owned = Vec::new();
        for &(code, shared, own) in EMBEDDED {
            let text = match folders.iter().find(|(c, _)| c.as_str() == code) {
                Some((_, over)) => {
                    let (text, found) = merged(code, over, own);
                    problems.extend(found.into_iter().map(|p| format!("{code}: {p}")));
                    text
                }
                None => own.to_owned(),
            };
            owned.push((code.to_owned(), shared.to_owned(), text));
        }
        let rowed = owned.iter().filter(|(_, _, own)| holds_rows(own)).map(|(code, _, _)| code.clone()).collect();
        let messages = owned.iter().map(|(code, _, own)| Messages::read(code, own)).collect();
        for (code, _) in folders {
            if !OFFERED.iter().any(|info| info.code == code.as_str()) {
                problems.push(format!("{code}: not a language of this program; left out"));
            }
        }
        let codes: Vec<&str> = OFFERED.iter().map(|info| info.code).collect();
        let (i18n, found) = I18n::from_owned(owned, &codes);
        problems.extend(found);
        (Catalogs::assemble(i18n, OFFERED.to_vec(), rowed, messages), problems)
    }

    fn assemble(i18n: I18n, extra: Vec<LangInfo>, rowed: Vec<String>, messages: Vec<Messages>) -> Catalogs {
        let mut infos = vec![ENGLISH];
        infos.extend(extra.into_iter().take(MAX_LOCALES));
        let langs = infos.iter().map(|info| i18n.from_code(info.code).unwrap_or(Lang::EN)).collect();
        Catalogs { i18n, infos, langs, rowed, messages }
    }

    /// Whether the texts of `code` can be looked up: English always, and a language whose catalog has a row here.
    pub fn has_rows(&self, code: &str) -> bool {
        code == ENGLISH.code || self.rowed.iter().any(|held| held == code)
    }

    /// The languages offered: English first, then the others by code.
    pub fn offered(&self) -> &[LangInfo] {
        &self.infos
    }

    /// The language with this code (any case), when it is offered. In a debug build `pseudo` is one too: the language that marks every text it looks up, for a person
    /// to see what is not translated. It is not in [`Catalogs::offered`].
    pub fn lang(&self, code: &str) -> Option<Lang> {
        self.i18n.from_code(code.trim())
    }

    /// What is known of `lang`: English for a language that is not offered.
    pub fn info(&self, lang: Lang) -> &LangInfo {
        self.langs.iter().position(|l| *l == lang).and_then(|at| self.infos.get(at)).unwrap_or(&ENGLISH)
    }

    /// The language that fits the system's `preferred` languages, most wanted first ([`best_match`]); English when none does.
    pub fn negotiate(&self, preferred: &[&str]) -> Lang {
        let codes: Vec<&str> = self.infos.iter().map(|info| info.code).collect();
        best_match(preferred, &codes).and_then(|at| self.langs.get(at)).copied().unwrap_or(Lang::EN)
    }

    /// `source` in `lang`, or `source` itself.
    pub fn t<'a>(&'a self, lang: Lang, source: &'a str) -> &'a str {
        self.i18n.t(lang, source)
    }

    /// `source` in `lang` for a `context` (`ribbon`): the context's row, then the plain row, then `source`.
    pub fn tc<'a>(&'a self, lang: Lang, context: &str, source: &'a str) -> &'a str {
        self.i18n.tc(lang, context, source)
    }

    /// The translation of (`context`, `source`) and nothing else: `None` when `lang` has no row for it.
    pub fn get<'a>(&'a self, lang: Lang, context: &str, source: &'a str) -> Option<&'a str> {
        self.i18n.get(lang, context, source)
    }

    /// The wording of a count: `one` for 1 and `other` for the rest in English, the forms of `lang`'s rows otherwise, with `{n}` filled in.
    pub fn count(&self, lang: Lang, n: u64, one: &str, other: &str) -> String {
        self.i18n.trn(lang, n, one, other)
    }

    /// A finished English reason in `lang`: the row whose text with places fits it, with the values as they are. The value of a place that holds a reason itself (`{why}`) is
    /// looked up in turn. A text that no row fits whole is taken apart into the sentences, the names after a sentence and the other parts that do (`composed`). `english` itself
    /// when nothing fits, or when it repeats a row's words so often that the ways to match them are past [`MAX_REASON_STEPS`](crate::limits::MAX_REASON_STEPS).
    pub fn reason(&self, lang: Lang, english: &str) -> String {
        let budget = Budget::new();
        self.apart(lang, english, MOST_DEPTH, &budget).unwrap_or_else(|| english.to_owned())
    }

    /// `english` by the rows, taken apart to at most `depth` levels within `budget`; `None` when a part of it has no row.
    fn apart(&self, lang: Lang, english: &str, depth: usize, budget: &Budget) -> Option<String> {
        let whole = |text: &str| self.row_of(lang, text, depth, budget);
        Parts { whole: &whole, budget }.say(english, depth)
    }

    /// The one row that fits `english` with its values, or `None`. A value of a place that holds a reason is taken apart in turn while `depth` and `budget` last. A row whose value
    /// would hold the end of one note and the beginning of the next does not fit: `shape {id} went away` is no row of `shape 4 went away; shape 5 went away`. Neither does a row
    /// whose value is not of the kind its place takes (`places`), and a row of few letters fits only with a reason that has a row, a number or a cell in each such place.
    fn row_of(&self, lang: Lang, english: &str, depth: usize, budget: &Budget) -> Option<String> {
        let code = self.info(lang).code;
        let messages = self.messages.iter().find(|messages| messages.code == code);
        if !budget.take_steps(messages.map_or(0, |messages| messages.steps(english))) {
            return None;
        }
        let does_not_fit = Cell::new(false);
        let said = self.i18n.message_with(lang, english, &|found, place, value| {
            // A value is given back whatever the answer is, so that the catalog does not look it up again beside the budget.
            let is_short = places::is_short(found.english);
            let (taken, wrong) = if places::holds_a_reason(place) {
                // Sentences that end with the row's own full stop, and that no one row holds, are said one by one instead: the row then does not fit.
                let is_run =
                    value.contains(". ") && composed::holds_two_notes(value) && english.strip_suffix('.').is_some_and(|text| text.ends_with(value));
                let taken = depth.checked_sub(1).and_then(|depth| {
                    // Such a value is looked up whole alone, so that the budget lasts for its sentences.
                    if is_run { self.row_of(lang, value, depth, budget) } else { self.apart(lang, value, depth, budget) }
                });
                let wrong = taken.is_none() && (is_short || is_run);
                (taken, wrong)
            } else {
                let is_checked = places::is_strict(place) || is_short && places::is_checked_place(place);
                (None, composed::holds_two_notes(value) || is_checked && !places::takes(place, value))
            };
            does_not_fit.set(does_not_fit.get() || wrong);
            Some(taken.unwrap_or_else(|| value.to_owned()))
        });
        (said != english && !does_not_fit.get()).then_some(said)
    }

    /// What is wrong with the catalogs, one line for each row left out: `<locale>/<common|app>: line N: …`.
    pub fn problems(&self) -> Vec<String> {
        self.i18n.check_all()
    }
}

/// Whether catalog text holds a row: a line that is not blank and not a comment.
fn holds_rows(text: &str) -> bool {
    text.lines().any(|line| !line.trim().is_empty() && !line.starts_with('#'))
}

/// The rows of `over` over those of `base` for the locale `code`, as catalog text: a row of `over` wins, and a row of `base` that `over` has no row for stays. The problems are
/// the rows of `over` that were left out.
fn merged(code: &str, over: &str, base: &str) -> (String, Vec<String>) {
    let forms = craft_i18n::plural_forms(code);
    let (mine, problems) = parse(over, forms);
    let (theirs, _) = parse(base, forms);
    let held: HashSet<(&str, &str)> = mine.iter().map(|row| (row.context.as_str(), row.source.as_str())).collect();
    let mut out = String::new();
    for row in mine.iter().chain(theirs.iter().filter(|row| !held.contains(&(row.context.as_str(), row.source.as_str())))) {
        let _ = writeln!(out, "{}\t{}\t{}", escape(&row.context), escape(&row.source), escape(&row.translation));
    }
    (out, problems)
}

fn log_problems(what: &str, problems: &[String]) {
    for problem in problems {
        log::warn!("interface translation ({what}): {problem}");
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/i18n/src/catalogs/seams.rs"]
mod seams;
