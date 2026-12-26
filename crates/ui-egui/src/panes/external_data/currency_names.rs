//! The names the Currency list of Types and Units shows: one for each code of the table of currencies but `SYS` and `XXX`
//! ([`diacraft_engine::data_units::offered_currency_codes`]), in the window's language, sorted by name.
//!
//! [`NAMES`] is the table, in its order, each name as it spells it, marked as a row of the context `currency`. [`sort_key`] is the
//! order of the list, and [`finds`] what its find box keeps, each in one place.

use diacraft_engine::data_units::offered_currency_codes;
use diacraft_help::fold::{Casing, fold};
use diacraft_i18n::{catalogs, context_text, current, nc_};
use diacraft_sort::SharedSort as _;

/// The codes that a newer code of the same name replaced.
const REPLACED: [&str; 4] = ["PLZ", "RUR", "YUN", "CSD"];

/// The name of each currency, by its code.
#[rustfmt::skip]
const NAMES: [(&str, &str); 190] = [
    ("EUR", nc_!("currency", "Euro")),
    ("USD", nc_!("currency", "U.S. dollar")),
    ("ATS", nc_!("currency", "Austrian Schilling")),
    ("AUD", nc_!("currency", "Australian Dollar")),
    ("BEF", nc_!("currency", "Belgian Franc")),
    ("CAD", nc_!("currency", "Canadian Dollar")),
    ("CHF", nc_!("currency", "Swiss Franc")),
    ("CNY", nc_!("currency", "Chinese Yuan Renminbi")),
    ("DEM", nc_!("currency", "German Mark")),
    ("DKK", nc_!("currency", "Danish Krone")),
    ("ESP", nc_!("currency", "Spanish Peseta")),
    ("FIM", nc_!("currency", "Finnish Markka")),
    ("FRF", nc_!("currency", "French Franc")),
    ("GBP", nc_!("currency", "British Pound Sterling")),
    ("GRD", nc_!("currency", "Greek Drachma")),
    ("HKD", nc_!("currency", "Hong Kong Special Administrative Region (SAR) Dollar")),
    ("HUF", nc_!("currency", "Hungarian Forint")),
    ("IDR", nc_!("currency", "Indonesian Rupiah")),
    ("IEP", nc_!("currency", "Irish Punt")),
    ("ILS", nc_!("currency", "Israeli Shekel")),
    ("ITL", nc_!("currency", "Italian Lira")),
    ("JPY", nc_!("currency", "Japanese Yen")),
    ("KRW", nc_!("currency", "Korean Won")),
    ("LUF", nc_!("currency", "Luxembourgian Franc")),
    ("MXN", nc_!("currency", "Mexican Peso")),
    ("MYR", nc_!("currency", "Malaysian Ringgit")),
    ("NLG", nc_!("currency", "Dutch Guilder")),
    ("NOK", nc_!("currency", "Norwegian Krone")),
    ("NZD", nc_!("currency", "New Zealand Dollar")),
    ("PHP", nc_!("currency", "Philippine Peso")),
    ("PLZ", nc_!("currency", "Polish Zloty")),
    ("PTE", nc_!("currency", "Portuguese Escudo")),
    ("ROL", nc_!("currency", "Romanian Leu")),
    ("RUR", nc_!("currency", "Russian Ruble")),
    ("SEK", nc_!("currency", "Swedish Kroner")),
    ("SGD", nc_!("currency", "Singapore Dollar")),
    ("THB", nc_!("currency", "Thai Baht")),
    ("TWD", nc_!("currency", "New Taiwan Dollar")),
    ("XEU", nc_!("currency", "ECU (pre-1998)")),
    ("YUN", nc_!("currency", "Yugoslavian Dinar")),
    ("ZAR", nc_!("currency", "South African Rand")),
    ("ARS", nc_!("currency", "Argentinean Peso")),
    ("BMD", nc_!("currency", "Bermudian Dollar")),
    ("BOB", nc_!("currency", "Bolivian Boliviano")),
    ("BRR", nc_!("currency", "Brazilian Cruziero Real")),
    ("BSD", nc_!("currency", "Bahamanian Dollar")),
    ("CLP", nc_!("currency", "Chilean Peso")),
    ("COP", nc_!("currency", "Colombian Peso")),
    ("CRC", nc_!("currency", "Costa Rican Colon")),
    ("CZK", nc_!("currency", "Czech Koruna")),
    ("DOP", nc_!("currency", "Dominican Peso")),
    ("ECS", nc_!("currency", "Ecuadorean Sucre")),
    ("EGP", nc_!("currency", "Egyptian Pound")),
    ("HNL", nc_!("currency", "Honduran Lempira")),
    ("INR", nc_!("currency", "Indian Rupee")),
    ("JMD", nc_!("currency", "Jamaican Dollar")),
    ("JOD", nc_!("currency", "Jordanian Dinar")),
    ("KWD", nc_!("currency", "Kuwaiti Dinar")),
    ("MOP", nc_!("currency", "Macanese Pataca")),
    ("NIO", nc_!("currency", "Nicaraguan Cordoba Oro")),
    ("PAB", nc_!("currency", "Panamanian Balboa")),
    ("PEN", nc_!("currency", "Peruvian Nuevo Sol")),
    ("PKR", nc_!("currency", "Pakistani Rupee")),
    ("PYG", nc_!("currency", "Paraguayan Guarani")),
    ("SAR", nc_!("currency", "Saudi Riyal")),
    ("SIT", nc_!("currency", "Slovenian Tolar")),
    ("SKK", nc_!("currency", "Slovakian Koruna")),
    ("SVC", nc_!("currency", "El Salvadoran Colon")),
    ("TRY", nc_!("currency", "New Turkish Lira")),
    ("TTD", nc_!("currency", "Trinidad and Tobago Dollar")),
    ("UYU", nc_!("currency", "Uruguayan Peso Uruguayo")),
    ("VEB", nc_!("currency", "Venezuelan Bolivar")),
    ("VND", nc_!("currency", "Vietnamese Dong")),
    ("BRL", nc_!("currency", "Brazilian Real")),
    ("PLN", nc_!("currency", "Polish Zloty")),
    ("RUB", nc_!("currency", "Russian Ruble")),
    ("YUM", nc_!("currency", "Yugoslavian Dinar")),
    ("BYB", nc_!("currency", "Belarusian Ruble")),
    ("UAH", nc_!("currency", "Ukrainian Hryvnia")),
    ("AFA", nc_!("currency", "Afghani")),
    ("ALL", nc_!("currency", "Lek")),
    ("DZD", nc_!("currency", "Algerian Dinar")),
    ("ADP", nc_!("currency", "Andorran Peseta")),
    ("AOA", nc_!("currency", "Kwanza")),
    ("XCD", nc_!("currency", "East Caribbean Dollar")),
    ("AMD", nc_!("currency", "Armenian Dram")),
    ("AWG", nc_!("currency", "Aruban Guilder")),
    ("AZM", nc_!("currency", "Azerbaijanian Manat")),
    ("BHD", nc_!("currency", "Bahraini Dinar")),
    ("BDT", nc_!("currency", "Taka")),
    ("BBD", nc_!("currency", "Barbados Dollar")),
    ("BYR", nc_!("currency", "Belarussian Ruble")),
    ("BZD", nc_!("currency", "Belize Dollar")),
    ("XOF", nc_!("currency", "CFA Franc BCEAO")),
    ("BTN", nc_!("currency", "Ngultrum")),
    ("BAM", nc_!("currency", "Convertible Marks")),
    ("BWP", nc_!("currency", "Pula")),
    ("BND", nc_!("currency", "Brunei Dollar")),
    ("BGL", nc_!("currency", "Lev")),
    ("BGN", nc_!("currency", "Bulgarian Lev")),
    ("BIF", nc_!("currency", "Burundi Franc")),
    ("KHR", nc_!("currency", "Riel")),
    ("XAF", nc_!("currency", "CFA Franc BEAC")),
    ("CVE", nc_!("currency", "Cape Verde Escudo")),
    ("KYD", nc_!("currency", "Cayman Islands Dollar")),
    ("KMF", nc_!("currency", "Comoro Franc")),
    ("CDF", nc_!("currency", "Franc Congolais")),
    ("HRK", nc_!("currency", "Croatian Kuna")),
    ("CUP", nc_!("currency", "Cuban Peso")),
    ("CYP", nc_!("currency", "Cyprus Pound")),
    ("DJF", nc_!("currency", "Djibouti Franc")),
    ("ERN", nc_!("currency", "Nakfa")),
    ("TPE", nc_!("currency", "Timor Escudo")),
    ("EEK", nc_!("currency", "Kroon")),
    ("ETB", nc_!("currency", "Ethiopian Birr")),
    ("FKP", nc_!("currency", "Falkland Islands Pound")),
    ("FJD", nc_!("currency", "Fijian Dollar")),
    ("XPF", nc_!("currency", "CFP Franc")),
    ("GMD", nc_!("currency", "Dalasi")),
    ("GEL", nc_!("currency", "Lari")),
    ("GHC", nc_!("currency", "Cedi")),
    ("GIP", nc_!("currency", "Gibraltar Pound")),
    ("GTQ", nc_!("currency", "Quetzal")),
    ("GNF", nc_!("currency", "Guinea Franc")),
    ("GWP", nc_!("currency", "Guinea-Bissau Peso")),
    ("GYD", nc_!("currency", "Guyana Dollar")),
    ("HTG", nc_!("currency", "Gourde")),
    ("ISK", nc_!("currency", "Iceland Krona")),
    ("IRR", nc_!("currency", "Iranian Rial")),
    ("IQD", nc_!("currency", "Iraqi Dinar")),
    ("KZT", nc_!("currency", "Tenge")),
    ("KES", nc_!("currency", "Kenyan Shilling")),
    ("KPW", nc_!("currency", "North Korean Won")),
    ("KGS", nc_!("currency", "Som")),
    ("LAK", nc_!("currency", "Kip")),
    ("LVL", nc_!("currency", "Latvian Lats")),
    ("LBP", nc_!("currency", "Lebanese Pound")),
    ("LSL", nc_!("currency", "Loti")),
    ("LRD", nc_!("currency", "Liberian Dollar")),
    ("LYD", nc_!("currency", "Libyan Dinar")),
    ("LTL", nc_!("currency", "Lithuanian Litus")),
    ("MKD", nc_!("currency", "Denar")),
    ("MGF", nc_!("currency", "Madagascar Franc")),
    ("MWK", nc_!("currency", "Malawian Kwacha")),
    ("MVR", nc_!("currency", "Rufiyaa")),
    ("MTL", nc_!("currency", "Maltese Lira")),
    ("MRO", nc_!("currency", "Ouguiya")),
    ("MUR", nc_!("currency", "Mauritius Rupee")),
    ("MDL", nc_!("currency", "Moldovan Leu")),
    ("MNT", nc_!("currency", "Tugrik")),
    ("MAD", nc_!("currency", "Moroccan Dirham")),
    ("MZM", nc_!("currency", "Metical")),
    ("MMK", nc_!("currency", "Kyat")),
    ("NAD", nc_!("currency", "Namibia Dollar")),
    ("NPR", nc_!("currency", "Nepalese Rupee")),
    ("ANG", nc_!("currency", "Netherlands Antillian Guilder")),
    ("NGN", nc_!("currency", "Naira")),
    ("OMR", nc_!("currency", "Rial Omani")),
    ("PGK", nc_!("currency", "Kina")),
    ("QAR", nc_!("currency", "Qatari Rial")),
    ("RWF", nc_!("currency", "Rwanda Franc")),
    ("SHP", nc_!("currency", "Saint Helena Pound")),
    ("WST", nc_!("currency", "Tala")),
    ("STD", nc_!("currency", "Dobra")),
    ("SCR", nc_!("currency", "Seychelles Rupee")),
    ("SLL", nc_!("currency", "Leone")),
    ("SBD", nc_!("currency", "Solomon Islands Dollar")),
    ("SOS", nc_!("currency", "Somali Shilling")),
    ("LKR", nc_!("currency", "Sri Lanka Rupee")),
    ("SDD", nc_!("currency", "Sudanese Dinar")),
    ("SRG", nc_!("currency", "Suriname Guilder")),
    ("SZL", nc_!("currency", "Lilangeni")),
    ("SYP", nc_!("currency", "Syrian Pound")),
    ("TJR", nc_!("currency", "Tajik Ruble")),
    ("TJS", nc_!("currency", "Tajik Somoni")),
    ("TZS", nc_!("currency", "Tanzanian Shilling")),
    ("TOP", nc_!("currency", "Pa'anga")),
    ("TND", nc_!("currency", "Tunisian Dinar")),
    ("TMM", nc_!("currency", "Manat")),
    ("UGX", nc_!("currency", "Uganda Shilling")),
    ("AED", nc_!("currency", "UAE Dirham")),
    ("UZS", nc_!("currency", "Uzbekistan Sum")),
    ("VUV", nc_!("currency", "Vatu")),
    ("YER", nc_!("currency", "Yemeni Rial")),
    ("ZMK", nc_!("currency", "Zambian Kwacha")),
    ("ZWD", nc_!("currency", "Zimbabwe Dollar")),
    ("VEF", nc_!("currency", "Venezuelan Bolivar Fuente")),
    ("MGA", nc_!("currency", "Malagasy Ariary")),
    ("RSD", nc_!("currency", "Serbian Dinar")),
    ("CSD", nc_!("currency", "Serbian Dinar")),
];

/// The English name of `code`: its row of the table, else the code itself.
fn english_name(code: &'static str) -> &'static str {
    NAMES.iter().find(|(c, _)| *c == code).map_or(code, |(_, name)| *name)
}

/// The English name of the currency `code`, or the code where it is none of the list's: what the window state says of the list, in every language.
pub(super) fn state_name(code: &str) -> String {
    NAMES.iter().find(|(c, _)| *c == code).map_or_else(|| code.to_owned(), |(_, name)| (*name).to_owned())
}

/// The name the list gives `code` in the window's language: the row of [`english_name`] in the context `currency`, or the English name with none.
fn name_of(code: &'static str) -> &'static str {
    context_text("currency", english_name(code))
}

/// What the entry `code` of the name `name` is sorted by: its name without regard to letter case, a letter with an accent beside the plain letter, and of two currencies
/// of one name the one in use before the one it replaced.
fn sort_key(code: &str, name: &str) -> (String, bool, String) {
    (fold(name, Casing::Standard), REPLACED.contains(&code), code.to_owned())
}

/// Whether the window's language is one the list cannot order by name, having no order of its characters: Japanese and Simplified Chinese, listed by code.
fn lists_by_code() -> bool {
    matches!(catalogs().info(current()).code, "ja" | "zh-hans")
}

/// The entries of the Currency list, `(code, name)`, in the order of [`sort_key`] in the window's language, by code where [`lists_by_code`].
pub(super) fn currencies() -> Vec<(&'static str, &'static str)> {
    let mut list: Vec<(&'static str, &'static str)> = offered_currency_codes().into_iter().map(|code| (code, name_of(code))).collect();
    if lists_by_code() {
        list.shared_sort_by_key(|(code, _)| *code);
    } else {
        list.shared_sort_by_cached_key(|(code, name)| sort_key(code, name));
    }
    list
}

/// The currency a column gets when its type is first set to Currency: the first of the English list, the same in every language, so that the same steps write the same
/// drawing.
pub(super) fn first_currency() -> &'static str {
    offered_currency_codes().into_iter().min_by_key(|code| sort_key(code, english_name(code))).unwrap_or_default()
}

/// Whether the text typed in the list's find box keeps the entry of `code` whose name is `name`: a part of the name shown or of the English name in any place, or the
/// start of the code. Letter case and accents do not count.
pub(super) fn finds(typed: &str, code: &'static str, name: &str) -> bool {
    let asked = fold(typed, Casing::Standard);
    let holds = |text: &str| fold(text, Casing::Standard).contains(&asked);
    holds(name) || holds(english_name(code)) || fold(code, Casing::Standard).starts_with(&asked)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/panes/external_data/currency_names/tests.rs"]
mod tests;
