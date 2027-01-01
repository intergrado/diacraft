//! The white space of a formula as every program reads it (`docs/commands/sheet.md`, "Blanks between the parts of a formula").
//!
//! The parser passes over white space of any script between the parts of a formula, and the program that opens a VSDX file refuses a formula with a blank outside
//! ASCII there: a no-break space, an em space, an ideographic space. So whatever DiaCraft writes has plain blanks, which [`plain_blanks`] makes of a formula's text.

use crate::{Formula, parse};

/// `source` with a plain blank for each blank outside ASCII between its parts. Every other byte is kept: what stands in a string, in a name and in the name of a page is its text.
///
/// `None` when it holds none (the common case, which reads no formula of ASCII alone), and for a text that does not parse. Where a plain blank would join a name with spaces to the word before
/// it (`Width GT`, a no-break space and `Big disc!Width`), the formula is written anew from its tree, with the name in quotes.
pub fn plain_blanks(source: &str) -> Option<Formula> {
    if source.is_ascii() {
        return None;
    }
    let (expr, blanks) = crate::parser::parse_blanks(source).ok()?;
    if blanks.is_empty() {
        return None;
    }
    let mut plain = String::with_capacity(source.len());
    let mut copied = 0_usize;
    for at in blanks {
        plain.push_str(source.get(copied..at)?);
        plain.push(' ');
        copied = at.saturating_add(source.get(at..)?.chars().next()?.len_utf8());
    }
    plain.push_str(source.get(copied..)?);
    let reads_the_same = |formula: &Formula| formula.ast.as_ref() == Ok(&expr);
    Some(parse(&plain)).filter(reads_the_same).or_else(|| Some(parse(&crate::print(&expr))).filter(reads_the_same))
}
