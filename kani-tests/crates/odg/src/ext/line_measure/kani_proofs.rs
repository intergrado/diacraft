//! Kani proofs of the measure that a package says ([`of`]): the table at the head of the module, row by row.

use std::mem::ManuallyDrop;

use super::*;

/// The attribute's name with its last letter drawn: the name itself for a `t`, and one as long as it for any other.
fn any_name(last: u8) -> String {
    let mut name = *b"line-height";
    name[10] = last;
    String::from_utf8(name.to_vec()).unwrap_or_default()
}

/// A root with two attributes of such names, each with a value of four letters. It is never dropped: the drop of an element calls itself.
fn root(names: [u8; 2], values: [[u8; 4]; 2]) -> ManuallyDrop<El> {
    let value = |bytes: [u8; 4]| String::from_utf8(bytes.to_vec()).unwrap_or_default();
    let attrs = vec![(any_name(names[0]), value(values[0])), (any_name(names[1]), value(values[1]))];
    ManuallyDrop::new(El { name: String::new(), attrs, children: Vec::new() })
}

fn any_letters() -> [u8; 4] {
    let letters: [u8; 4] = kani::any();
    kani::assume(letters[0].is_ascii() & letters[1].is_ascii() & letters[2].is_ascii() & letters[3].is_ascii());
    letters
}

/// A package with no document file is measured by the font, and one with a document file that cannot be read by the size.
#[kani::proof]
#[kani::unwind(13)]
fn a_package_with_no_document_file_is_measured_by_the_font() {
    assert!(LineMeasure::ATTRIBUTE.len() == 11);
    assert!(of(false, None).is_font());
    assert!(!of(true, None).is_font());
}

/// A document file says the font exactly when the first attribute of the name has the word for it. A root beside no document file is not asked.
#[kani::proof]
#[kani::unwind(13)]
fn a_document_file_says_the_font_by_its_attribute_alone() {
    let (names, values): ([u8; 2], [[u8; 4]; 2]) = ([kani::any(), kani::any()], [any_letters(), any_letters()]);
    kani::assume(names[0].is_ascii() & names[1].is_ascii());
    let root = root(names, values);
    let there: bool = kani::any();
    let is_font = of(there, Some(&*root)).is_font();
    let says = |at: usize| (values[at][0] == b'f') & (values[at][1] == b'o') & (values[at][2] == b'n') & (values[at][3] == b't');
    let named = [names[0] == b't', names[1] == b't'];
    let said = (named[0] & says(0)) | (!named[0] & named[1] & says(1));
    assert!(is_font == (!there | said));
    kani::cover!(there & is_font & named[0], "the first attribute says it");
    kani::cover!(there & is_font & !named[0], "the second attribute says it");
    kani::cover!(there & named[0] & !is_font, "a word that is not known");
    kani::cover!(there & !named[0] & !named[1], "no attribute of the name");
    kani::cover!(!there & named[0] & !says(0), "no document file, whatever the root says");
}
