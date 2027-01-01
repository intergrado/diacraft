//! The words of pasted rich text (ours): the characters of an RTF document and its line and cell breaks, with the face, size, color, bold,
//! italic, lines under and through, letter case, place against the baseline and, for each paragraph, alignment, direction, indents and spacing.
//! The control words read are those that make characters (`\par`, `\line`, `\tab`, `\'hh` in Windows-1252, `\uN` with its `\ucN` fallback, the
//! quotation marks, dashes and bullet) and those that open a destination whose text is not the document's (fonts, colours, styles, information, pictures,
//! objects, headers, footers, notes, field instructions and every `\*` destination), which is left out. One pass over the bytes, at most `MAX_DEPTH`
//! groups deep; broken groups refuse the paste. **A byte above ASCII in another code page or character set** (`\ansicpg`, a font's `\fcharset`) is not
//! guessed at: the rich text then holds nothing to paste, so that the plain text beside it, which every program that copies rich text puts there too, is taken.

mod item;
mod out;
mod own_mark;
mod style;
mod tables;
mod walk;

pub(super) use walk::read;

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/external/rtf/tests.rs"]
mod tests;
