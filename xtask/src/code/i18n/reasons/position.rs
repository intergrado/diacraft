//! Whether what stands at a place of a source is the words of a reason: a refusal, a fault or a warning that a person can meet.

use crate::code::i18n::source::{Frame, Token, is_mark, word};

/// The functions and methods that take the words of a reason, whichever argument they are.
const CALLS: &[&str] = &[
    "bad",
    "failed",
    "past_steps",
    "cannot_open",
    "stencil_unavailable",
    "not_loaded",
    "changed_on_disk",
    "macros_not_allowed",
    "removes_unread",
    "flow_forbidden",
    "too_large",
    "forbidden",
    "Err",
    ".ok_or",
    ".ok_or_else",
    ".map_err",
];

/// The calls a reason passes through on its way to one of [`CALLS`].
const THROUGH: &[&str] = &["Some", ".then", ".then_some", "refused"];

/// The types whose `from` passes the words through.
const MADE_FROM_WORDS: &[&str] = &["String", "Cow"];

/// The types whose fields hold the words of a reason, and those fields.
const ERRORS: &[&str] = &["EngineError", "Problem", "Self"];
const FIELDS: &[&str] = &["msg", "reason", "message", "words"];

/// The variants that hold no reason: a bug's words, which stay English, and the noun of a limit.
const NOT_REASONS: &[&str] = &["Internal", "Limit"];

/// The most tokens looked back over for the head of an `impl` block.
const MOST_OF_A_HEAD: usize = 40;

/// What a bracket says of what stands in it.
enum Says {
    Reason,
    /// Nothing: the bracket around it says.
    Nothing,
    NoReason,
}

/// Whether what stands in the brackets `open` is the words of a reason. In a block that `displays` an error, what is written is one.
pub(super) fn is_reason(tokens: &[Token], open: &[Frame], displays: bool) -> bool {
    for frame in open.iter().rev() {
        match says(tokens, frame, displays) {
            Says::Reason => return true,
            Says::Nothing => {}
            Says::NoReason => return false,
        }
    }
    false
}

/// Whether one of the brackets `open` is the body of an `impl Display`.
pub(super) fn displays(tokens: &[Token], open: &[Frame]) -> bool {
    open.iter().filter(|frame| frame.open == '{').any(|frame| {
        let from = frame.at.saturating_sub(MOST_OF_A_HEAD);
        let head = tokens.get(from..frame.at).unwrap_or_default();
        let ends = |token: &Token| matches!(token, Token::Punct(';' | '{' | '}'));
        let start = head.iter().rposition(ends).map_or(0, |at| at.saturating_add(1));
        let mut names = head.iter().skip(start).filter_map(|token| match token {
            Token::Ident(name) => Some(name.as_str()),
            _ => None,
        });
        names.next() == Some("impl") && names.any(|name| name == "Display")
    })
}

/// Whether the innermost bracket is that of `#[error(…)]`, and not of a function of that name.
pub(super) fn is_error_attribute(tokens: &[Token], open: &[Frame]) -> bool {
    let [.., attribute, call] = open else { return false };
    let marked = attribute.at.checked_sub(1).is_some_and(|before| is_mark(tokens, before, '#'));
    call.callee.as_deref() == Some("error") && attribute.open == '[' && marked && word(tokens, attribute.from) == Some("error")
}

fn says(tokens: &[Token], frame: &Frame, displays: bool) -> Says {
    match frame.open {
        '(' => frame.callee.as_deref().map_or(Says::Nothing, |callee| call_says(frame, callee, displays)),
        '{' if frame.has_fields(tokens) => fields_say(tokens, frame),
        // A value that a `let` names is a part of the words at most, and never what the block gives.
        '{' if frame.binds => Says::NoReason,
        '{' => Says::Nothing,
        _ => Says::NoReason,
    }
}

fn call_says(frame: &Frame, callee: &str, displays: bool) -> Says {
    let passes = match callee {
        "format!" => frame.arg == 0,
        "from" => frame.of.as_deref().is_some_and(|of| MADE_FROM_WORDS.contains(&of)),
        ".write_str" => return if displays { Says::Reason } else { Says::NoReason },
        _ if CALLS.contains(&callee) => return Says::Reason,
        // A variant with words in it: `Refusal::Asked("…")`.
        _ => THROUGH.contains(&callee) || (callee.starts_with(char::is_uppercase) && !NOT_REASONS.contains(&callee)),
    };
    if passes { Says::Nothing } else { Says::NoReason }
}

fn fields_say(tokens: &[Token], frame: &Frame) -> Says {
    let holds_words = frame.field(tokens).is_some_and(|field| FIELDS.contains(&field));
    let named = |name: &Option<String>| name.as_deref().is_some_and(|name| ERRORS.contains(&name));
    if !holds_words || frame.callee.as_deref().is_some_and(|name| NOT_REASONS.contains(&name)) {
        Says::NoReason
    } else if named(&frame.of) || named(&frame.callee) {
        Says::Reason
    } else {
        Says::Nothing
    }
}
