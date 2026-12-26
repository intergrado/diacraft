//! Which rules of AutoCorrect are on.

/// The ten switches, in the order the rules act: five of the AutoCorrect tab, five of AutoFormat As You Type. All are on at first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rules {
    /// Replace text as you type: the rows of the replacement list.
    pub replace_text: bool,
    /// Correct accidental use of the Caps Lock key: `hELLO`.
    pub caps_lock: bool,
    /// Correct two initial capitals: `TWo`.
    pub two_initial_capitals: bool,
    /// Capitalize the names of days.
    pub day_names: bool,
    /// Capitalize the first letter of a sentence.
    pub sentence_capitals: bool,
    /// Curly quotation marks for straight ones, with the rules of feet and inches, contractions, abbreviated years and the thousands separator.
    pub smart_quotes: bool,
    /// One character for `1/4`, `1/2` and `3/4`.
    pub fractions: bool,
    /// Raised letters for the ordinals of English.
    pub ordinals: bool,
    /// An en dash for two hyphens between spaces.
    pub dashes: bool,
    /// Symbols for faces and arrows.
    pub arrows_and_faces: bool,
}

impl Rules {
    /// Every rule on.
    pub const ALL: Rules = Rules {
        replace_text: true,
        caps_lock: true,
        two_initial_capitals: true,
        day_names: true,
        sentence_capitals: true,
        smart_quotes: true,
        fractions: true,
        ordinals: true,
        dashes: true,
        arrows_and_faces: true,
    };

    /// Every rule off.
    pub const NONE: Rules = Rules {
        replace_text: false,
        caps_lock: false,
        two_initial_capitals: false,
        day_names: false,
        sentence_capitals: false,
        smart_quotes: false,
        fractions: false,
        ordinals: false,
        dashes: false,
        arrows_and_faces: false,
    };

    /// Whether any rule is on: with none, no text needs to be read.
    pub fn any(self) -> bool {
        self != Rules::NONE
    }
}

impl Default for Rules {
    fn default() -> Rules {
        Rules::ALL
    }
}
