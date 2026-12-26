//! The marks of a locale: the decimal mark and the grouping mark.

/// A comma, and a point to group the thousands.
const COMMA_POINT: Locale = Locale { decimal: ',', group: '.' };
/// A comma, and a space that does not break a line to group the thousands.
const COMMA_SPACE: Locale = Locale { decimal: ',', group: '\u{a0}' };
/// A point, and a space that does not break a line to group the thousands.
const POINT_SPACE: Locale = Locale { decimal: '.', group: '\u{a0}' };
/// A point, and an apostrophe to group the thousands.
const POINT_APOSTROPHE: Locale = Locale { decimal: '.', group: '\'' };
/// A point, and an Arabic comma to group the thousands.
const POINT_ARABIC_COMMA: Locale = Locale { decimal: '.', group: '\u{60c}' };

/// The languages that do not write en-US's marks: the primary language of the tag, the primary language of the LCID, and the marks. Both readings of a language come
/// from this one table, so `Language` `nn-NO` and LCID 2068 give the same. The languages of the Language dialog are all here when CLDR writes them otherwise, with
/// CLDR's marks in the digits 0 to 9; the narrow space CLDR writes is written as the space that does not break a line.
const LANGUAGES: [(&str, u32, Locale); 73] = [
    ("de", 0x07, COMMA_POINT),
    ("es", 0x0A, COMMA_POINT),
    ("it", 0x10, COMMA_POINT),
    ("nl", 0x13, COMMA_POINT),
    ("pt", 0x16, COMMA_POINT),
    ("da", 0x06, COMMA_POINT),
    ("tr", 0x1F, COMMA_POINT),
    ("id", 0x21, COMMA_POINT),
    ("el", 0x08, COMMA_POINT),
    ("ro", 0x18, COMMA_POINT),
    // Croatian, Serbian and Bosnian share the primary language of their LCIDs.
    ("hr", 0x1A, COMMA_POINT),
    ("sr", 0x1A, COMMA_POINT),
    ("bs", 0x1A, COMMA_POINT),
    ("sl", 0x24, COMMA_POINT),
    ("az", 0x2C, COMMA_POINT),
    ("ca", 0x03, COMMA_POINT),
    ("eu", 0x2D, COMMA_POINT),
    ("fo", 0x38, COMMA_POINT),
    ("fy", 0x62, COMMA_POINT),
    ("gl", 0x56, COMMA_POINT),
    ("is", 0x0F, COMMA_POINT),
    ("kl", 0x6F, COMMA_POINT),
    ("lb", 0x6E, COMMA_POINT),
    ("lo", 0x54, COMMA_POINT),
    ("mk", 0x2F, COMMA_POINT),
    ("ps", 0x63, COMMA_POINT),
    ("rw", 0x87, COMMA_POINT),
    ("vi", 0x2A, COMMA_POINT),
    ("wo", 0x88, COMMA_POINT),
    // Upper and Lower Sorbian share the primary language of their LCIDs.
    ("hsb", 0x2E, COMMA_POINT),
    ("dsb", 0x2E, COMMA_POINT),
    ("fr", 0x0C, COMMA_SPACE),
    ("ru", 0x19, COMMA_SPACE),
    ("pl", 0x15, COMMA_SPACE),
    ("sv", 0x1D, COMMA_SPACE),
    ("fi", 0x0B, COMMA_SPACE),
    // Norwegian: Bokmål and Nynorsk share the primary language of their LCIDs.
    ("nb", 0x14, COMMA_SPACE),
    ("no", 0x14, COMMA_SPACE),
    ("nn", 0x14, COMMA_SPACE),
    ("cs", 0x05, COMMA_SPACE),
    ("hu", 0x0E, COMMA_SPACE),
    ("sk", 0x1B, COMMA_SPACE),
    ("uk", 0x22, COMMA_SPACE),
    ("bg", 0x02, COMMA_SPACE),
    ("lt", 0x27, COMMA_SPACE),
    ("et", 0x25, COMMA_SPACE),
    ("lv", 0x26, COMMA_SPACE),
    ("af", 0x36, COMMA_SPACE),
    ("be", 0x23, COMMA_SPACE),
    ("br", 0x7E, COMMA_SPACE),
    ("ff", 0x67, COMMA_SPACE),
    ("hy", 0x2B, COMMA_SPACE),
    ("ka", 0x37, COMMA_SPACE),
    ("kk", 0x3F, COMMA_SPACE),
    ("ky", 0x40, COMMA_SPACE),
    ("oc", 0x82, COMMA_SPACE),
    ("rm", 0x17, COMMA_SPACE),
    ("sah", 0x85, COMMA_SPACE),
    ("sq", 0x1C, COMMA_SPACE),
    ("tg", 0x28, COMMA_SPACE),
    ("tk", 0x42, COMMA_SPACE),
    ("ts", 0x31, COMMA_SPACE),
    ("tt", 0x44, COMMA_SPACE),
    ("tzm", 0x5F, COMMA_SPACE),
    ("uz", 0x43, COMMA_SPACE),
    ("ve", 0x33, COMMA_SPACE),
    // The Sami languages share the primary language of their LCIDs; only these two have marks of their own.
    ("se", 0x3B, COMMA_SPACE),
    ("smn", 0x3B, COMMA_SPACE),
    ("ba", 0x6D, POINT_SPACE),
    ("xh", 0x34, POINT_SPACE),
    ("gsw", 0x84, POINT_APOSTROPHE),
    ("tn", 0x32, POINT_APOSTROPHE),
    ("ks", 0x60, POINT_ARABIC_COMMA),
];

/// The marks of a locale: the decimal mark and the grouping mark.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Locale {
    pub decimal: char,
    pub group: char,
}

impl Locale {
    pub(crate) const EN_US: Locale = Locale { decimal: '.', group: ',' };

    /// The marks of a language tag such as `de-DE`: those of its primary language. Any tag not listed has en-US's marks.
    pub(crate) fn of_tag(tag: &str) -> Locale {
        let primary = tag.split(['-', '_']).next().unwrap_or("");
        LANGUAGES.iter().find(|(name, ..)| name.eq_ignore_ascii_case(primary)).map_or(Locale::EN_US, |(.., marks)| *marks)
    }

    /// The marks of an LCID. A number the program's table of numbers lists reads as its tag does: languages can share the primary language of their numbers and not their
    /// marks. Any other number reads by its low ten bits, which are the primary language.
    pub(crate) fn of_lcid(lcid: u32) -> Locale {
        if let Some(tag) = diacraft_doc::lang::from_lcid(lcid) {
            return Locale::of_tag(tag.as_str());
        }
        LANGUAGES.iter().find(|(_, id, _)| *id == lcid & 0x3FF).map_or(Locale::EN_US, |(.., marks)| *marks)
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/functions/picture/locale/tests.rs"]
mod tests;
