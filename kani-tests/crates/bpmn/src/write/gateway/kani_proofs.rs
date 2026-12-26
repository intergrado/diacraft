//! The direction that is written of a gateway is never one that its flows forbid, for every number of them and every word a file may hold.

use super::direction;

/// A harness for each word, because a text that is one of three costs the solver far more than one that is known. Any two counts: the kept word stays as long as the flows allow it, and else the one that
/// they ask for takes its place. There is none only for a gateway that neither joins nor splits, which has no word of its own.
macro_rules! words {
    ($($name:ident: $word:literal;)*) => {$(
        #[kani::proof]
        #[kani::unwind(12)] // The comparison of the longest word, a byte at a time.
        fn $name() {
            let (incoming, outgoing): (usize, usize) = (kani::any(), kani::any());
            let written = direction($word, incoming, outgoing);
            if allows($word, incoming, outgoing) {
                assert!(written == Some($word));
            } else {
                match written {
                    Some(word) => {
                        assert!(allows(word, incoming, outgoing));
                    }
                    None => {
                        assert!(incoming <= 1 && outgoing <= 1);
                    }
                }
            }
            kani::cover!(incoming == usize::MAX, "as many as a count holds");
            kani::cover!((incoming > 1) & (outgoing > 1), "both ways");
            kani::cover!((incoming == 0) & (outgoing == 0), "no flow");
        }
    )*};
}

words! {
    a_kept_converging_follows_the_flows: "Converging";
    a_kept_diverging_follows_the_flows: "Diverging";
    a_kept_mixed_follows_the_flows: "Mixed";
}

/// The law of the schema: whether so many flows may come in and go out of a gateway of the direction `word`.
fn allows(word: &str, incoming: usize, outgoing: usize) -> bool {
    match word.as_bytes()[0] {
        b'C' => outgoing <= 1,
        b'D' => incoming <= 1,
        _ => incoming > 1 && outgoing > 1,
    }
}

/// Any other word gives none. Its length is that of the shortest known word, so that every byte is looked at.
#[kani::proof]
#[kani::unwind(12)]
fn a_word_that_is_no_direction_gives_none() {
    let raw: [u8; 5] = kani::any();
    let Ok(word) = std::str::from_utf8(&raw) else { return };
    let written = direction(word, kani::any(), kani::any());
    let is_known = raw[0] == b'M' && raw[1] == b'i' && raw[2] == b'x' && raw[3] == b'e' && raw[4] == b'd';
    assert!(is_known || written.is_none());
    kani::cover!(written.is_some(), "the one word of five letters");
    kani::cover!((raw[0] == b'm') & (raw[4] == b'd'), "nearly the same word");
}
