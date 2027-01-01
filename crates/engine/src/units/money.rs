//! The currency of an amount of money typed without one: its sign says it, else the field holds it already, else the region of the
//! system says it, else the language of the drawing. Where none does, the amount has no code.

use std::sync::{PoisonError, RwLock};

use diacraft_doc::Document;
use diacraft_formula::{Currency, currency_by_code};

/// The variables that name the locale of money on Linux and the other Unix systems, in the order they are read.
const MONEY_VARIABLES: [&str; 3] = ["LC_ALL", "LC_MONETARY", "LANG"];

/// The regions whose currency the list of `CY` holds (ISO 3166, then ISO 4217).
const REGIONS: &str = "AD:EUR AE:AED AL:ALL AM:AMD AR:ARS AT:EUR AU:AUD BA:BAM BD:BDT BE:EUR BG:EUR BH:BHD BM:BMD BN:BND BO:BOB BR:BRL BS:BSD BW:BWP \
    BZ:BZD CA:CAD CH:CHF CL:CLP CN:CNY CO:COP CR:CRC CY:EUR CZ:CZK DE:EUR DK:DKK DO:DOP DZ:DZD EC:USD EE:EUR EG:EGP ES:EUR ET:ETB FI:EUR FJ:FJD FR:EUR \
    GB:GBP GE:GEL GG:GBP GR:EUR GT:GTQ HK:HKD HN:HNL HR:EUR HU:HUF ID:IDR IE:EUR IL:ILS IM:GBP IN:INR IQ:IQD IS:ISK IT:EUR JE:GBP JM:JMD JO:JOD JP:JPY \
    KE:KES KH:KHR KR:KRW KW:KWD KZ:KZT LA:LAK LB:LBP LI:CHF LK:LKR LT:EUR LU:EUR LV:EUR LY:LYD MA:MAD MC:EUR MD:MDL ME:EUR MK:MKD MM:MMK MN:MNT MO:MOP \
    MT:EUR MU:MUR MV:MVR MX:MXN MY:MYR NA:NAD NG:NGN NI:NIO NL:EUR NO:NOK NP:NPR NZ:NZD OM:OMR PA:PAB PE:PEN PH:PHP PK:PKR PL:PLN PR:USD PT:EUR PY:PYG \
    QA:QAR RS:RSD RU:RUB SA:SAR SE:SEK SG:SGD SI:EUR SK:EUR SM:EUR SV:USD SY:SYP TH:THB TN:TND TR:TRY TT:TTD TW:TWD TZ:TZS UA:UAH UG:UGX US:USD UY:UYU \
    UZ:UZS VA:EUR VN:VND XK:EUR YE:YER ZA:ZAR";

/// The signs that one currency alone uses.
const OWN_SIGNS: [(&str, &str); 12] = [
    ("\u{20ac}", "EUR"),
    ("\u{a3}", "GBP"),
    ("\u{20a9}", "KRW"),
    ("\u{20b9}", "INR"),
    ("\u{20bd}", "RUB"),
    ("\u{20ba}", "TRY"),
    ("\u{20ab}", "VND"),
    ("\u{20aa}", "ILS"),
    ("\u{20b1}", "PHP"),
    ("\u{20b4}", "UAH"),
    ("\u{e3f}", "THB"),
    ("z\u{142}", "PLN"),
];

/// The signs that several currencies share: the sign, the currencies that use it, and the one it stands for where the system's own is none of them.
const SHARED_SIGNS: [(&str, &str, Option<&str>); 3] = [
    ("$", "USD CAD AUD NZD HKD SGD TWD MXN ARS CLP COP UYU DOP BMD BSD BBD BZD BND FJD GYD JMD KYD LRD NAD SBD TTD XCD", Some("USD")),
    ("\u{a5}", "JPY CNY", Some("JPY")),
    ("kr", "SEK NOK DKK ISK", None),
];

/// The currency of the system's region, as the program that runs says it.
static SYSTEM: RwLock<Option<&'static Currency>> = RwLock::new(None);

thread_local! {
    /// The currency of the language of the drawing that the command in hand works on.
    static DRAWING: std::cell::Cell<Option<&'static Currency>> = const { std::cell::Cell::new(None) };
}

/// The language of a drawing in force until this is dropped, which puts back the one before it.
pub(crate) struct Drawing(Option<&'static Currency>);

impl Drawing {
    pub(crate) fn enter(doc: Option<&Document>) -> Drawing {
        let currency = doc.and_then(diacraft_doc::lang::stated_language).and_then(|tag| of_locale(tag.as_str()));
        Drawing(DRAWING.replace(currency))
    }
}

impl Drop for Drawing {
    fn drop(&mut self) {
        DRAWING.set(self.0);
    }
}

/// Gives the region of the system as a locale or a language tag (`de_DE.UTF-8`, `en-US`); `None`, and a text that names no region, leave it unknown. A program
/// that runs for a person calls it once as it starts; until then the region is unknown, as it is in a test that gives none.
pub fn set_system_region(locale: Option<&str>) {
    *SYSTEM.write().unwrap_or_else(PoisonError::into_inner) = locale.and_then(of_locale);
}

/// [`set_system_region`] with the region this system says.
pub fn read_system_region() {
    let set = MONEY_VARIABLES.into_iter().find_map(|name| std::env::var(name).ok().filter(|value| !value.is_empty()));
    let unix = cfg!(all(unix, not(any(target_vendor = "apple", target_os = "android"))));
    let locale = if unix { set } else { Some(diacraft_i18n::Region::system().numbers) };
    set_system_region(locale.as_deref());
}

/// The currency of the region that a locale or a language tag names; `None` for one that names no region, and for a region the list lacks.
pub(crate) fn of_locale(locale: &str) -> Option<&'static Currency> {
    let tag = diacraft_prefs::tag_of_locale(locale)?;
    let region = tag.split('-').skip(1).take_while(|part| part.len() > 1).find(|part| part.len() == 2)?;
    let code = REGIONS.split_whitespace().find_map(|pair| pair.strip_prefix(region)?.strip_prefix(':'))?;
    currency_by_code(code)
}

/// The system's own currency: of its region, else of the drawing's language.
pub(crate) fn own() -> Option<&'static Currency> {
    SYSTEM.read().unwrap_or_else(PoisonError::into_inner).or_else(|| DRAWING.get())
}

/// `text` without the sign that stands before or behind its amount, and that sign.
pub(crate) fn signed(text: &str) -> (&str, Option<&'static str>) {
    let signs = OWN_SIGNS.iter().map(|(sign, _)| *sign).chain(SHARED_SIGNS.iter().map(|(sign, _, _)| *sign));
    for sign in signs {
        if text.starts_with(sign) || text.ends_with(sign) {
            return (text.trim_start_matches(sign).trim_end_matches(sign).trim(), Some(sign));
        }
    }
    (text, None)
}

/// The currency `sign` stands for: its own where one currency alone uses it; else the first of `asked` that uses it, else the usual one. `None` where that
/// cannot be told.
pub(crate) fn of_sign(sign: &str, asked: &[Option<&'static Currency>]) -> Option<&'static Currency> {
    if let Some((_, code)) = OWN_SIGNS.iter().find(|(known, _)| *known == sign) {
        return currency_by_code(code);
    }
    let (_, users, other) = SHARED_SIGNS.iter().find(|(known, _, _)| *known == sign)?;
    asked.iter().flatten().copied().find(|currency| uses(users, currency.code)).or_else(|| currency_by_code((*other)?))
}

/// Whether the code is one of `users`, a list of codes apart at blanks.
fn uses(users: &str, code: &str) -> bool {
    users.split(' ').any(|user| user == code)
}

/// Whether a column of data in the currency `code` gives that code to the amount `text`: to one that says no currency, by a code or by a sign, and to one whose sign several
/// currencies share where this one is among them (`7 kr` in a column in SEK). An amount that says another one, `7 €` in a column in USD, stays in that one.
pub(crate) fn column_gives(text: &str, code: &str) -> bool {
    let says_a_code = text.chars().rev().take(3).filter(char::is_ascii_alphabetic).count() == 3;
    match signed(text).1 {
        _ if says_a_code => false,
        Some(sign) => SHARED_SIGNS.iter().any(|(known, users, _)| *known == sign && uses(users, code)),
        None => !text.ends_with(|c: char| c.is_ascii_alphabetic()),
    }
}

/// The value `typed` of an amount just entered, with the code of [`own`] currency, where it has no code of its own and is a new amount: a row that holds the same
/// amount with no code (`held`, with its unit) keeps it as it is.
pub(crate) fn coded(typed: &str, unit_now: Option<&str>, held: &str) -> Option<String> {
    let amount = diacraft_calc::parse_decimal(typed)?;
    if unit_now.is_some_and(|unit| unit.eq_ignore_ascii_case("CY")) && diacraft_calc::parse_decimal(held) == Some(amount) {
        return None;
    }
    Some(format!("{typed}{}", own()?.code))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/units/money/tests.rs"]
mod tests;
