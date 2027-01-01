//! The encoding that an XML declaration names, told from the first bytes of a document alone.

/// The word of an XML declaration that names the encoding.
const WORD: &[u8] = b"encoding";

/// The encoding that the XML declaration at the start of `bytes` names. Bytes with a byte order mark, and bytes of UTF-16, begin with no such declaration.
pub(super) fn label(bytes: &[u8]) -> Option<&str> {
    let rest = bytes.strip_prefix(b"<?xml").filter(|rest| rest.first().is_some_and(u8::is_ascii_whitespace))?;
    let end = rest.windows(2).position(|pair| pair == b"?>")?;
    let declaration = rest.get(..end)?;
    let at = declaration.windows(WORD.len()).position(|word| word == WORD)?;
    let after = declaration.get(at.saturating_add(WORD.len())..)?.trim_ascii_start();
    let (quote, value) = after.strip_prefix(b"=")?.trim_ascii_start().split_first().filter(|(quote, _)| matches!(quote, b'"' | b'\''))?;
    std::str::from_utf8(value.get(..value.iter().position(|byte| byte == quote)?)?).ok()
}
