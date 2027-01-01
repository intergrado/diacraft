//! What an attribute of a repeat or a span of a table counts. There is one rule for the read, the save and the check after it, so that all three find a cell at the same place.

use diacraft_doc::RawElement;

/// What a `table:number-…-repeated` or `-spanned` attribute counts: a whole number of 1 or more, white space around it left out, else 1; one too long to hold counts as the largest.
pub fn count_of(text: Option<&str>) -> u64 {
    let Some(text) = text.map(str::trim).filter(|t| !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit())) else { return 1 };
    text.parse::<u64>().unwrap_or(u64::MAX).max(1)
}

/// [`count_of`] in 32 bits, one too large for them counting as the largest: no table has as many places.
pub fn stated(text: Option<&str>) -> u32 {
    u32::try_from(count_of(text)).unwrap_or(u32::MAX)
}

/// What the attribute `local` of a kept element counts, under any prefix but the declarations of namespaces.
pub fn stated_in(element: &RawElement, local: &str) -> u32 {
    let is_it = |name: &str| name.split_once(':').is_some_and(|(prefix, name)| prefix != "xmlns" && name == local);
    stated(element.attrs.iter().find(|(name, _)| is_it(name)).map(|(_, value)| value))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/table/counts/tests.rs"]
mod tests;
