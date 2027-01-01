//! The first word of a statement of a sequence diagram, in any letter case.

const KEYWORDS: [(&str, Keyword); 28] = [
    ("participant", Keyword::Participant),
    ("actor", Keyword::Actor),
    ("create", Keyword::Create),
    ("destroy", Keyword::Destroy),
    ("box", Keyword::Box),
    ("activate", Keyword::Activate),
    ("deactivate", Keyword::Deactivate),
    ("note", Keyword::Note),
    ("loop", Keyword::Loop),
    ("opt", Keyword::Optional),
    ("alt", Keyword::Alternative),
    ("par", Keyword::Parallel),
    ("par_over", Keyword::Parallel),
    ("critical", Keyword::Critical),
    ("break", Keyword::Break),
    ("else", Keyword::Else),
    ("and", Keyword::And),
    ("option", Keyword::Option),
    ("rect", Keyword::Rect),
    ("end", Keyword::End),
    ("autonumber", Keyword::Autonumber),
    ("title", Keyword::Title),
    ("accTitle", Keyword::AccTitle),
    ("accDescr", Keyword::AccDescr),
    ("link", Keyword::Menu),
    ("links", Keyword::Menu),
    ("properties", Keyword::Menu),
    ("details", Keyword::Menu),
];

/// A word that starts a statement other than a message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Keyword {
    Participant,
    Actor,
    Create,
    Destroy,
    Box,
    Activate,
    Deactivate,
    Note,
    Loop,
    Optional,
    Alternative,
    Parallel,
    Critical,
    Break,
    Else,
    And,
    Option,
    Rect,
    End,
    Autonumber,
    Title,
    AccTitle,
    AccDescr,
    /// `link`, `links`, `properties` or `details`: a menu.
    Menu,
}

impl Keyword {
    pub(crate) fn of(word: &str) -> Option<Keyword> {
        KEYWORDS.iter().find(|(known, _)| known.eq_ignore_ascii_case(word)).map(|(_, keyword)| *keyword)
    }

    /// Whether what follows the word is a text, which may start with anything.
    pub(crate) fn takes_text(self) -> bool {
        use Keyword::{Alternative, And, Break, Critical, Else, Loop, Menu, Option, Optional, Parallel, Rect, Title};
        matches!(self, Loop | Optional | Alternative | Parallel | Critical | Break | Else | And | Option | Rect | Title | Menu)
    }

    /// Whether a statement of this word names a participant.
    pub(crate) fn names_participant(self) -> bool {
        matches!(self, Keyword::Participant | Keyword::Actor | Keyword::Create | Keyword::Note | Keyword::Menu)
    }
}
