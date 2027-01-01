//! The content that reads as a string of characters (`odg-text.md` R24), written as new markup.

use crate::read::kept::readback::MOST_SPACES;

/// The content that reads as `chars`, as R24 writes it: `text:s`, `text:tab` and `text:line-break` under the prefix `p`, `declare` on each. A run of
/// counted spaces longer than the reader's bound is written as several elements.
pub(crate) fn encode(chars: &str, p: &str, declare: &str) -> String {
    encode_within(chars, p, declare, usize::MAX)
}

/// [`encode`], which stops once it has written more than `most` bytes: the caller then refuses what was written, of which this is a part.
pub(crate) fn encode_within(chars: &str, p: &str, declare: &str, most: usize) -> String {
    let mut out = String::new();
    let mut plain = String::new();
    let flush = |plain: &mut String, out: &mut String| {
        out.push_str(&diacraft_container::xml::escape::minimal_text(plain));
        plain.clear();
    };
    let total = chars.chars().count();
    let mut it = chars.chars().peekable();
    let mut i = 0usize;
    while let Some(c) = it.next()
        && out.len() <= most
    {
        i += 1;
        match c {
            ' ' => {
                let mut n = 1usize;
                while it.peek() == Some(&' ') {
                    it.next();
                    n += 1;
                }
                let edge = i == 1 || i + n - 1 == total;
                i += n - 1;
                // A first space is written as itself, unless it is at an edge; every further space of the row is counted.
                let (literal, mut counted) = if edge { (0, n) } else { (1, n - 1) };
                if literal == 1 {
                    plain.push(' ');
                }
                if counted > 0 {
                    flush(&mut plain, &mut out);
                }
                while counted > 0 && out.len() <= most {
                    let now = counted.min(usize::try_from(MOST_SPACES).unwrap_or(65_536));
                    counted -= now;
                    if now == 1 {
                        out.push_str(&format!("<{p}:s{declare}/>"));
                    } else {
                        out.push_str(&format!("<{p}:s{declare} {p}:c=\"{now}\"/>"));
                    }
                }
            }
            '\t' => {
                flush(&mut plain, &mut out);
                out.push_str(&format!("<{p}:tab{declare}/>"));
            }
            '\u{2028}' => {
                flush(&mut plain, &mut out);
                out.push_str(&format!("<{p}:line-break{declare}/>"));
            }
            other => plain.push(other),
        }
    }
    flush(&mut plain, &mut out);
    out
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/paragraphs/text/encode/tests.rs"]
mod tests;
