//! The British words and what American English writes for them.
//!
//! A word is held here with each of its forms, and a word that only looks like one of them (`otherwise`, `analyses`, `cancellation`) is in no table.

/// The endings of a noun.
const NOUN: &[&str] = &["", "s"];
/// The endings of a word that is a noun and a verb.
const NOUN_AND_VERB: &[&str] = &["", "s", "ed", "ing"];

/// A British stem, the American one, and the endings that make the words of both.
const STEMS: &[(&str, &str, &[&str])] = &[
    ("acknowledgement", "acknowledgment", NOUN),
    ("aeroplane", "airplane", NOUN),
    ("aluminium", "aluminum", NOUN),
    ("analys", "analyz", &["e", "ed", "er", "ers", "ing", "able"]),
    ("armour", "armor", &["", "s", "ed"]),
    ("artefact", "artifact", NOUN),
    ("behaviour", "behavior", &["", "s", "al", "ally"]),
    ("calibre", "caliber", NOUN),
    ("catalys", "catalyz", &["e", "ed", "er", "ing"]),
    ("cheque", "check", NOUN),
    ("colour", "color", &["", "s", "ed", "ing", "ings", "ful", "fully", "less", "ist", "ists", "ant", "ants", "ation", "ations", "way", "ways"]),
    ("defence", "defense", &["", "s", "less"]),
    ("draught", "draft", &["", "s", "y"]),
    ("endeavour", "endeavor", NOUN_AND_VERB),
    ("favour", "favor", &["", "s", "ed", "ing", "able", "ably", "ite", "ites", "itism"]),
    ("fibre", "fiber", &["", "s", "glass", "board"]),
    ("flavour", "flavor", &["", "s", "ed", "ing", "ings"]),
    ("grey", "gray", &["", "s", "ed", "er", "est", "ing", "ish", "ness", "scale"]),
    ("harbour", "harbor", NOUN_AND_VERB),
    ("honour", "honor", &["", "s", "ed", "ing", "able", "ary"]),
    ("humour", "humor", &["", "s", "ed", "less"]),
    ("judgement", "judgment", &["", "s", "al"]),
    ("kerb", "curb", &["", "s", "side", "stone", "stones"]),
    ("labour", "labor", &["", "s", "ed", "ing", "er", "ers"]),
    ("licence", "license", &["", "s", "d"]),
    ("litre", "liter", NOUN),
    ("metre", "meter", NOUN),
    ("mould", "mold", &["", "s", "ed", "ing", "ings", "y"]),
    ("neighbour", "neighbor", &["", "s", "ed", "ing", "ly", "hood", "hoods"]),
    ("odour", "odor", &["", "s", "less"]),
    ("offence", "offense", NOUN),
    ("paralys", "paralyz", &["e", "ed", "ing"]),
    ("plough", "plow", NOUN_AND_VERB),
    ("practis", "practic", &["e", "es", "ed", "ing"]),
    ("pretence", "pretense", NOUN),
    ("rumour", "rumor", &["", "s", "ed"]),
    ("sceptic", "skeptic", &["", "s", "al", "ally", "ism"]),
    ("sulph", "sulf", &["ur", "ate", "ates", "ide", "ides", "uric"]),
    ("theatre", "theater", NOUN),
    ("tyre", "tire", NOUN),
    ("vapour", "vapor", NOUN),
];

/// The verbs whose last `l` British English doubles before an ending, without the ending.
const DOUBLED: &[&str] = &[
    "bevel", "cancel", "channel", "dial", "duel", "enamel", "equal", "fuel", "funnel", "initial", "label", "level", "libel", "marshal", "model",
    "panel", "parcel", "pedal", "pencil", "quarrel", "rival", "shovel", "signal", "spiral", "stencil", "swivel", "total", "travel", "trial",
    "tunnel", "unravel",
];
/// The endings of a verb of [`DOUBLED`].
const DOUBLED_ENDINGS: &[&str] = &["ed", "ing", "ings", "er", "ers"];

/// The verbs in `-ise`, without the ending.
const ISE: &[&str] = &[
    "actual",
    "alphabet",
    "anonym",
    "apolog",
    "author",
    "canonical",
    "capital",
    "categor",
    "central",
    "character",
    "container",
    "crystall",
    "custom",
    "digit",
    "econom",
    "emphas",
    "equal",
    "external",
    "familiar",
    "final",
    "formal",
    "general",
    "global",
    "harmon",
    "ideal",
    "immobil",
    "initial",
    "internal",
    "international",
    "item",
    "legal",
    "linear",
    "local",
    "material",
    "maxim",
    "mechan",
    "memor",
    "minim",
    "modern",
    "modular",
    "monopol",
    "neutral",
    "normal",
    "optim",
    "organ",
    "parallel",
    "parameter",
    "parametr",
    "personal",
    "polar",
    "popular",
    "priorit",
    "random",
    "raster",
    "rational",
    "real",
    "recogn",
    "regular",
    "sanit",
    "scrutin",
    "serial",
    "special",
    "stabil",
    "standard",
    "steril",
    "styl",
    "summar",
    "symbol",
    "synchron",
    "synthes",
    "theor",
    "token",
    "util",
    "vector",
    "virtual",
    "visual",
];
/// What follows the stem of a verb of [`ISE`]: `s` in British spelling where American English has `z`.
const ISE_ENDINGS: &[&str] = &["e", "es", "ed", "ing", "er", "ers", "able", "ation", "ations", "ational"];

/// The words that change otherwise.
const WORDS: &[(&str, &str)] = &[
    ("ageing", "aging"),
    ("amongst", "among"),
    ("analogue", "analog"),
    ("analogues", "analogs"),
    ("catalogue", "catalog"),
    ("catalogued", "cataloged"),
    ("catalogues", "catalogs"),
    ("cataloguing", "cataloging"),
    ("centre", "center"),
    ("centred", "centered"),
    ("centreline", "centerline"),
    ("centrelines", "centerlines"),
    ("centrepiece", "centerpiece"),
    ("centres", "centers"),
    ("centring", "centering"),
    ("cosy", "cozy"),
    ("dialogue", "dialog"),
    ("dialogues", "dialogs"),
    ("enquiries", "inquiries"),
    ("enquiry", "inquiry"),
    ("enrol", "enroll"),
    ("enrolment", "enrollment"),
    ("enrols", "enrolls"),
    ("focussed", "focused"),
    ("focussing", "focusing"),
    ("fulfil", "fulfill"),
    ("fulfilment", "fulfillment"),
    ("fulfils", "fulfills"),
    ("instalment", "installment"),
    ("instalments", "installments"),
    ("jewellery", "jewelry"),
    ("learnt", "learned"),
    ("manoeuvre", "maneuver"),
    ("manoeuvred", "maneuvered"),
    ("manoeuvres", "maneuvers"),
    ("manoeuvring", "maneuvering"),
    ("marvellous", "marvelous"),
    ("maths", "math"),
    ("orientated", "oriented"),
    ("programme", "program"),
    ("programmes", "programs"),
    ("skilful", "skillful"),
    ("skilfully", "skillfully"),
    ("specialities", "specialties"),
    ("speciality", "specialty"),
    ("spelt", "spelled"),
    ("storey", "story"),
    ("storeys", "stories"),
    ("whilst", "while"),
    ("wilful", "willful"),
];

/// What may stand before a word of the tables, itself no word of them (`recolour`, `unlabelled`, `millimetre`).
const PREFIXES: &[&str] = &[
    "", "bi", "centi", "de", "deci", "dis", "epi", "kilo", "micro", "milli", "mis", "multi", "nano", "non", "over", "pre", "re", "un", "under",
    "water",
];

/// What American English writes for `word`, with its capitals; `None` when the word is no British one.
pub(super) fn american(word: &str) -> Option<String> {
    let lower = word.to_lowercase();
    let found = PREFIXES.iter().find_map(|prefix| Some(format!("{prefix}{}", listed(lower.strip_prefix(prefix)?)?)))?;
    Some(with_capitals_of(word, found))
}

/// The word of the tables that `word`, in lower case, is.
fn listed(word: &str) -> Option<String> {
    if let Some((_, write)) = WORDS.iter().find(|(british, _)| *british == word) {
        return Some((*write).to_owned());
    }
    let stem = STEMS.iter().find_map(|(british, write, endings)| {
        let ending = word.strip_prefix(british)?;
        endings.contains(&ending).then(|| format!("{write}{ending}"))
    });
    let doubled = || {
        DOUBLED.iter().find_map(|verb| {
            let ending = word.strip_prefix(verb)?.strip_prefix('l')?;
            DOUBLED_ENDINGS.contains(&ending).then(|| format!("{verb}{ending}"))
        })
    };
    let ise = || {
        ISE.iter().find_map(|verb| {
            let ending = word.strip_prefix(verb)?.strip_prefix("is")?;
            ISE_ENDINGS.contains(&ending).then(|| format!("{verb}iz{ending}"))
        })
    };
    stem.or_else(doubled).or_else(ise)
}

/// `write` with the capitals of `word`: all of them, the first letter alone, or none.
fn with_capitals_of(word: &str, write: String) -> String {
    let mut letters = word.chars();
    if !letters.next().is_some_and(char::is_uppercase) {
        return write;
    }
    if letters.clone().next().is_some() && letters.all(char::is_uppercase) {
        return write.to_uppercase();
    }
    let mut rest = write.chars();
    rest.next().map(|first| first.to_uppercase().chain(rest).collect()).unwrap_or_default()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/xtask/src/pages/docs_check/style/spelling/words/tests.rs"]
mod tests;
