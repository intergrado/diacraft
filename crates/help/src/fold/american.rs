//! The American spelling of a British word that a person types, for Help and the names of the window are written in American spelling.
//!
//! The reading is coarse, as the folding is: a word that no text holds (`exercize`) finds nothing, and the word as it was typed is searched too.

/// What British English writes in a word, and what American English writes there. A text that holds another of the list stands before it.
const PARTS: [(&str, &str); 28] = [
    ("aluminium", "aluminum"),
    ("artefact", "artifact"),
    ("behaviour", "behavior"),
    ("cancell", "cancel"),
    ("catalogued", "cataloged"),
    ("catalogue", "catalog"),
    ("centred", "centered"),
    ("centring", "centering"),
    ("centre", "center"),
    ("channell", "channel"),
    ("colour", "color"),
    ("dialogue", "dialog"),
    ("favour", "favor"),
    ("fibre", "fiber"),
    ("grey", "gray"),
    ("labell", "label"),
    ("levell", "level"),
    ("licence", "license"),
    ("litre", "liter"),
    ("maths", "math"),
    ("metre", "meter"),
    ("modell", "model"),
    ("neighbour", "neighbor"),
    ("panell", "panel"),
    ("programme", "program"),
    ("signall", "signal"),
    ("stencill", "stencil"),
    ("travell", "travel"),
];

/// The endings of the verbs in `-ise`, which are `-ize` in American spelling.
const ISE: [&str; 9] = ["ise", "ises", "ised", "ising", "iser", "isers", "isable", "isation", "isations"];

/// `word`, a folded word of a query, in American spelling; `None` where British English writes it the same way.
pub(super) fn american(word: &str) -> Option<String> {
    if let Some((british, write)) = PARTS.iter().find(|(british, _)| word.contains(british)) {
        return Some(word.replacen(british, write, 1));
    }
    ISE.iter().find_map(|ending| Some(format!("{}iz{}", word.strip_suffix(ending)?, ending.strip_prefix("is")?)))
}
