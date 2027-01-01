//! The catalogs the program looks texts up in, and the language it shows them in.
//!
//! Both are the program's: the window sets the language before it draws a frame (`set_language`), and the macros read it. A program that never says one shows English.

use std::borrow::Cow;
use std::sync::{OnceLock, PoisonError, RwLock};

use craft_i18n::Lang;

use crate::catalogs::Catalogs;
use crate::kept;
use crate::lang::LangInfo;

/// The one rewrite of the program, which the window sets.
static TIDY: OnceLock<Tidy> = OnceLock::new();

/// What the program has chosen; nothing before a choice (the built-in catalogs, English).
static ACTIVE: RwLock<Option<Active>> = RwLock::new(None);

#[derive(Clone, Copy)]
struct Active {
    catalogs: &'static Catalogs,
    language: Lang,
}

/// How a program rewrites a reason before a person reads it.
pub type Tidy = fn(&str) -> Cow<'_, str>;

fn active() -> Active {
    let chosen = *ACTIVE.read().unwrap_or_else(PoisonError::into_inner);
    chosen.unwrap_or_else(|| Active { catalogs: Catalogs::embedded(), language: Lang::EN })
}

/// The catalogs lookups are made in: the built-in ones, unless [`install`] put others in their place.
pub fn catalogs() -> &'static Catalogs {
    active().catalogs
}

/// The language texts are looked up in now: English until [`set_language`] says another.
pub fn current() -> Lang {
    active().language
}

/// Shows texts in `language`, a language of [`catalogs`], from now on.
pub fn set_language(language: Lang) {
    let catalogs = active().catalogs;
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = Some(Active { catalogs, language });
}

/// Looks texts up in `catalogs` from now on, in English until [`set_language`] says another. The catalogs live to the end of the program.
pub fn install(catalogs: Catalogs) -> &'static Catalogs {
    let catalogs: &'static Catalogs = Box::leak(Box::new(catalogs));
    *ACTIVE.write().unwrap_or_else(PoisonError::into_inner) = Some(Active { catalogs, language: Lang::EN });
    catalogs
}

/// The languages offered: English first, then the others by code.
pub fn offered() -> &'static [LangInfo] {
    catalogs().offered()
}

/// `source` in the current language, or `source` itself (`tl!`).
pub fn text(source: &str) -> &str {
    let now = active();
    now.catalogs.t(now.language, source)
}

/// `source` in the current language for a `context` (`tc!`).
pub fn context_text<'a>(context: &str, source: &'a str) -> &'a str {
    let now = active();
    now.catalogs.tc(now.language, context, source)
}

/// The wording of a count in the current language (`tn!`).
pub fn count(n: u64, one: &str, other: &str) -> String {
    let now = active();
    now.catalogs.count(now.language, n, one, other)
}

/// From now on [`reason`] gives what `tidy` makes of each reason, in every language, English too. The first one set stays.
pub fn set_reason_tidy(tidy: Tidy) {
    // A second call gives the same rewrite, the window's; to keep the first is right.
    let _ = TIDY.set(tidy);
}

/// `words` as [`reason`] hands them to a person: as the program's rewrite has them, or as they are where it has none.
pub fn tidied(words: &str) -> Cow<'_, str> {
    TIDY.get().map_or(Cow::Borrowed(words), |tidy| tidy(words))
}

/// A finished English reason (why a command was refused, what is wrong with a file, what a save left out) in the current language, or the text itself: [`Catalogs::reason`].
/// The names and numbers in it stay as they are, but for what the program's rewrite ([`set_reason_tidy`]) takes away. For the place where a person reads it: a program is
/// given the English text.
pub fn reason(english: &str) -> Cow<'_, str> {
    let said = looked_up(english);
    let tidy = tidied(&said);
    let changed = (tidy != said).then(|| tidy.into_owned());
    changed.map_or(said, Cow::Owned)
}

/// The row of `english` in the current language, or the text itself.
fn looked_up(english: &str) -> Cow<'_, str> {
    let now = active();
    if now.language == Lang::EN {
        return Cow::Borrowed(english);
    }
    let answer = kept::answer(now.catalogs, now.language, english);
    if answer == english { Cow::Borrowed(english) } else { Cow::Owned(answer) }
}
