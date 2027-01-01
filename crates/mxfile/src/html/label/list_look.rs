//! The list that an open `ul` or `ol` of a pasted document is: its sign, and DiaCraft's own mark.

use diacraft_container::text::turns_text_round;

use crate::html::lexer::Tag;
use crate::read::decode::keep_char;

/// The most characters of a list's sign.
const MAX_SIGN_CHARS: usize = 32;

/// The sign of a `ul` that says none.
const BULLET: &str = "\u{2022}";

/// The list an open `ul` or `ol` is.
#[derive(Debug, Clone, Default)]
pub(super) struct ListLook {
    /// The sign before each item of a `ul`, none for `list-style-type: none`.
    pub(super) sign: String,
    /// DiaCraft's own mark, where the list carries one.
    pub(super) own: Option<OwnMark>,
}

/// DiaCraft's own mark of a list: the bullet's number, the sign, and the size where one is set, with whether it is relative.
pub(super) type OwnMark = (u8, String, Option<(f64, bool)>);

impl ListLook {
    /// The list of the `ul` or `ol` that `tag` opens, by its `type`, its `style` and DiaCraft's own attributes.
    pub(super) fn of(tag: &Tag<'_>, style: Option<&str>) -> ListLook {
        let mut look = ListLook { sign: BULLET.to_owned(), own: None };
        if let Some(sign) = tag.attr("type").and_then(sign_of) {
            look.sign = sign;
        }
        look.take_style(style);
        if let Some(number) = tag.attr("data-diacraft-list").and_then(|n| n.trim().parse::<u8>().ok()) {
            let size = tag.attr("data-diacraft-size").and_then(|size| {
                let (kind, amount) = size.split_once(':')?;
                let amount = amount.trim().parse::<f64>().ok().filter(|a| a.is_finite() && *a > 0.0)?;
                Some((amount, kind.trim() == "points"))
            });
            let sign = tag.attr("data-diacraft-sign").map(|sign| kept_sign(&diacraft_container::entity::unescape_html(sign)));
            look.own = Some((number.min(7), sign.unwrap_or_default(), size));
        }
        look
    }

    /// The `list-style-type` of a `style`, the list's or an item's.
    pub(super) fn take_style(&mut self, style: Option<&str>) {
        for (name, value) in style.into_iter().flat_map(declarations) {
            if name == "list-style-type"
                && let Some(sign) = sign_of(value)
            {
                self.sign = sign;
            }
        }
    }
}

/// The declarations of a `style`, each `(name, value)` with the name in lower case.
pub(super) fn declarations(style: &str) -> impl Iterator<Item = (String, &str)> {
    style.split(';').filter_map(|part| {
        let (name, value) = part.split_once(':')?;
        Some((name.trim().to_ascii_lowercase(), value.trim()))
    })
}

/// A CSS string or name of a `list-style-type`, with its `\XXXX` escapes taken for their characters.
fn unescaped(value: &str) -> String {
    let mut out = String::new();
    let mut chars = value.chars().peekable();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        let mut code = 0_u32;
        let mut digits = 0;
        while digits < 6
            && let Some(digit) = chars.peek().and_then(|c| c.to_digit(16))
        {
            code = code.saturating_mul(16).saturating_add(digit);
            digits += 1;
            chars.next();
        }
        if digits == 0 {
            out.extend(chars.next());
        } else {
            // One space after the digits ends the escape.
            if chars.peek() == Some(&' ') {
                chars.next();
            }
            out.extend(char::from_u32(code));
        }
    }
    out
}

/// The first [`MAX_SIGN_CHARS`] characters of `sign` that a label holds: none that cannot be, none that turns text round, no control character.
fn kept_sign(sign: &str) -> String {
    sign.chars().filter(|c| keep_char(*c) && !turns_text_round(*c) && !c.is_control()).take(MAX_SIGN_CHARS).collect()
}

/// The sign that `list-style-type` `value` draws, `None` for a value that names none.
fn sign_of(value: &str) -> Option<String> {
    let value = value.trim();
    match value.to_ascii_lowercase().as_str() {
        "disc" => Some(BULLET.to_owned()),
        "circle" => Some("o".to_owned()),
        "square" => Some("\u{25AA}".to_owned()),
        "none" => Some(String::new()),
        _ => {
            let quoted = value.strip_prefix(['\'', '"'])?;
            let inside = quoted.strip_suffix(['\'', '"']).unwrap_or(quoted);
            Some(kept_sign(unescaped(inside).trim_matches([' ', '\u{A0}'])))
        }
    }
}

/// The DiaCraft indent of a first line that an item of its own list carries, in px.
pub(super) fn first_indent(tag: &Tag<'_>) -> f64 {
    let points = tag.attr("data-diacraft-first").and_then(|value| value.trim().parse::<f64>().ok()).filter(|v| v.is_finite()).unwrap_or(0.0);
    points.clamp(-7_200.0, 7_200.0) * 4.0 / 3.0
}
