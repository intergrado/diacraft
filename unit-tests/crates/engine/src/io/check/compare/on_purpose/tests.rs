//! What the check leaves out as done on purpose is no wider than the rule that makes it.

use std::sync::Arc;

use diacraft_doc::{Document, KeptStyle, RawAttrs, RawElement, RawNode};

use crate::io::check::{Class, Rewritten, Said};

/// A drawing that holds one style of the family `family` beside it.
fn holding(family: &str) -> Document {
    let element = RawElement { name: Arc::from("style:style"), attrs: RawAttrs::new(), children: Vec::new() };
    let mut doc = Document::new_blank();
    doc.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from(family), name: Arc::from("Held"), element: Arc::new(element) });
    doc
}

#[test]
fn of_the_styles_a_file_lacks_after_a_splice_only_an_unnamed_paragraph_or_text_style_is_no_difference() {
    let after = Document::new_blank();
    let families = [
        ("unused:paragraph", 0),
        ("unused:text", 0),
        ("unused-styles:paragraph", 0),
        ("unused-styles:text", 0),
        ("unused:graphic", 1),
        ("common:paragraph", 1),
        ("repeat:paragraph", 1),
    ];
    for (family, told) in families {
        let before = holding(family);
        let budget = super::super::budget(&before, &after);
        let mut walk = super::super::Compare::new(&before, &after, false, budget).for_splice(Some(&after), &Rewritten::default(), &Said::default());
        assert_eq!(walk.run(), Ok(()), "{family}");
        assert_eq!(walk.tally.count(Class::StyleContent), told, "{family}");
    }
}

/// A drawing that holds a default graphic style as one of `family`, its letters with these attributes.
fn with_default_style(family: &str, letters: &[(&str, &str)]) -> Document {
    let letters = RawElement { name: Arc::from("style:text-properties"), attrs: RawAttrs::from_pairs(letters.iter().copied()), children: Vec::new() };
    let attrs = RawAttrs::from_pairs([("style:family", "graphic")]);
    let element = RawElement { name: Arc::from("style:default-style"), attrs, children: vec![RawNode::Element(letters)] };
    let mut doc = Document::new_blank();
    doc.ext.make_mut().odf.styles.push(KeptStyle { family: Arc::from(family), name: Arc::from(""), element: Arc::new(element) });
    doc
}

#[test]
fn black_letters_stated_in_the_default_graphic_style_of_an_odg_alone_are_no_difference() {
    const BLACK: (&str, &str) = ("fo:color", "#000000");
    const RED: (&str, &str) = ("fo:color", "#FF0000");
    let told = |family: &str, (was, is): (&[_], &[_]), odg: bool| {
        let (before, after) = (with_default_style(family, was), with_default_style(family, is));
        let budget = super::super::budget(&before, &after);
        let walk = super::super::Compare::new(&before, &after, false, budget);
        let mut walk = if odg { walk.for_splice(Some(&after), &Rewritten::default(), &Said::default()) } else { walk };
        assert_eq!(walk.run(), Ok(()), "{family}");
        walk.tally.count(Class::StyleContent)
    };
    assert_eq!(told("common:graphic", (&[], &[BLACK]), true), 0);
    assert_eq!(told("common:graphic", (&[], &[BLACK]), false), 1, "a file of another kind");
    assert_eq!(told("common:table", (&[], &[BLACK]), true), 1, "a style of another family");
    assert_eq!(told("common:graphic", (&[], &[RED]), true), 1, "another colour");
    assert_eq!(told("common:graphic", (&[RED], &[BLACK]), true), 1, "a colour that was said");
    assert_eq!(told("common:graphic", (&[BLACK], &[]), true), 1, "a colour that is gone");
}
