//! The tags of a run: a `span` with inline styles, and inside it a second one where the line under and the line through differ, and `sup` or `sub`.

use super::{CharLook, face_style};
use crate::formatting::settings::Position;

/// The declaration of the lines `words` (`underline`, `line-through`), double where `double`. A double line through is told to a word processor by a
/// declaration of its own too.
fn decoration(words: &str, double: bool, through: bool) -> String {
    let doubled = if double { " double" } else { "" };
    let word_processor = if double && through { ";text-line-through:double" } else { "" };
    format!("text-decoration:{words}{doubled}{word_processor}")
}

/// The declarations of the lines of `look` on its `span`, and those of a `span` inside it where the line under and the line through differ: CSS gives one style
/// to all the lines of an element.
fn lines(look: &CharLook) -> (Option<String>, Option<String>) {
    let under = look.underline || look.double_underline;
    let through = look.strike || look.double_strike;
    if under && through && look.double_underline != look.double_strike {
        return (Some(decoration("underline", look.double_underline, false)), Some(decoration("line-through", look.double_strike, true)));
    }
    let words = match (under, through) {
        (true, true) => "underline line-through",
        (true, false) => "underline",
        (false, true) => "line-through",
        (false, false) => return (None, None),
    };
    (Some(decoration(words, look.double_underline || look.double_strike, through)), None)
}

/// The opening and the closing tags of a run.
pub(super) fn tags(look: &CharLook) -> (String, String) {
    let mut opening = format!("<span style=\"{}", face_style(&look.font, look.size, look.color));
    for (on, style) in [(look.bold, ";font-weight:bold"), (look.italic, ";font-style:italic")] {
        if on {
            opening.push_str(style);
        }
    }
    let (outer, inner) = lines(look);
    if let Some(outer) = outer {
        opening.push(';');
        opening.push_str(&outer);
    }
    if look.caps {
        opening.push_str(";text-transform:uppercase");
    }
    if look.initial_caps {
        opening.push_str(";text-transform:capitalize");
    }
    if look.small_caps {
        opening.push_str(";font-variant:small-caps");
    }
    opening.push_str("\">");
    let mut closing = "</span>".to_owned();
    if let Some(inner) = inner {
        opening.push_str(&format!("<span style=\"{inner}\">"));
        closing.insert_str(0, "</span>");
    }
    let place = match look.position {
        Position::Normal => None,
        Position::Superscript => Some("sup"),
        Position::Subscript => Some("sub"),
    };
    if let Some(place) = place {
        opening.push_str(&format!("<{place}>"));
        closing.insert_str(0, &format!("</{place}>"));
    }
    (opening, closing)
}
