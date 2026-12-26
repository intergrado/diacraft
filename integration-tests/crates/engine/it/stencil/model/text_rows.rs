//! A built-in master holds the rows of letters, of paragraphs and of tabs that its words use, and no others: the reference shows words in the last such row, whether they name it or not. Where the
//! words use more than one, they begin with the mark of the row they begin in, as every text of the reference does.

use std::collections::BTreeSet;

use diacraft_doc::{Document, Owner, Resolver, Shape, ShapeList, ShapeRef, Text, TextPart};
use diacraft_engine::stencil::{all_masters, ensure_master};

macro_rules! parts {
    ($($name:ident: $part:expr,)*) => {
        $(
            #[test]
            fn $name() {
                sweep($part);
            }
        )*
    };
}

/// The number of parts the sweep over the catalogue is split in, so that each test is short.
const PARTS: usize = 8;

/// The sections whose rows a mark names.
const SECTIONS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// The row that `part` names, if it is a mark of `section`.
fn row_named(part: &TextPart, section: &str) -> Option<u32> {
    match (part, section) {
        (TextPart::Cp(ix), "Character") | (TextPart::Pp(ix), "Paragraph") | (TextPart::Tp(ix), "Tabs") => Some(*ix),
        _ => None,
    }
}

/// The rows of `section` that `shape` has: the ones of its master's shape and its own, without the ones it deletes.
fn rows(shape: &Shape, master: Option<&Shape>, section: &str) -> BTreeSet<u32> {
    let mut held = BTreeSet::new();
    for sheet in master.into_iter().chain([shape]) {
        for row in sheet.sheet.sections.iter().filter(|held| held.name.as_str() == section).flat_map(|held| held.rows.iter()) {
            let ix = row.ix.unwrap_or(0);
            if row.del {
                held.remove(&ix);
            } else {
                held.insert(ix);
            }
        }
    }
    held
}

/// What is wrong with the rows of `section` that a shape has, `held`, beside its words.
fn fault(held: &BTreeSet<u32>, words: Option<&Text>, section: &str) -> Option<String> {
    let parts = words.map_or(&[][..], |words| &words.parts);
    let named: BTreeSet<u32> = parts.iter().filter_map(|part| row_named(part, section)).collect();
    let unused: Vec<&u32> = held.iter().filter(|ix| **ix > 0 && !named.contains(ix)).collect();
    if !unused.is_empty() {
        return Some(format!("no word uses {section} {unused:?}"));
    }
    let shows = |part: &TextPart| matches!(part, TextPart::Fld { .. }) || matches!(part, TextPart::Chars(words) if !words.is_empty());
    let first = parts.iter().position(shows)?;
    let marked = parts.iter().take(first).any(|part| row_named(part, section).is_some());
    (held.len() > 1 && !marked).then(|| format!("no mark in front for {} {section} rows", held.len()))
}

/// What is wrong with the rows of text of every shape of `d`, in its masters and on its pages.
pub(crate) fn faults(d: &Document) -> Vec<String> {
    fn look(resolver: &Resolver<'_>, shapes: &ShapeList, owner: Owner, above: &[u32], out: &mut Vec<String>) {
        for (place, shape) in shapes.iter().enumerate() {
            let mut path = above.to_vec();
            path.push(u32::try_from(place).unwrap());
            let at = ShapeRef { owner, path };
            let master = resolver.master_step(&at).ok().flatten().and_then(|step| resolver.shape(&step.shape));
            // A shape with no text of its own shows its master's.
            let words = shape.text.as_deref().or_else(|| master.and_then(|master| master.text.as_deref()));
            let found = SECTIONS.iter().filter_map(|section| fault(&rows(shape, master.map(|master| &**master), section), words, section));
            out.extend(found.map(|said| format!("{owner:?} shape {}: {said}", shape.id)));
            look(resolver, &shape.children, owner, &at.path, out);
        }
    }
    let resolver = Resolver::new(d);
    let mut out = Vec::new();
    let masters = d.masters.iter().map(|master| (Owner::Master(master.id), &master.shapes));
    for (owner, shapes) in masters.chain(d.pages.iter().map(|page| (Owner::Page(page.id), &page.shapes))) {
        look(&resolver, shapes, owner, &[], &mut out);
    }
    out
}

fn sweep(part: usize) {
    let mut wrong = Vec::new();
    let mut checked = 0_usize;
    for spec in all_masters().skip(part).step_by(PARTS) {
        let mut d = Document::empty();
        ensure_master(&mut d, spec).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
        wrong.extend(faults(&d).into_iter().map(|said| format!("{}: {said}", spec.id)));
        checked += 1;
    }
    assert!(checked > 200, "the sweep looked at the masters: {checked}");
    assert!(wrong.is_empty(), "{} texts:\n{}", wrong.len(), wrong.join("\n"));
}

parts! {
    every_master_holds_the_rows_that_its_words_use_part_1: 0,
    every_master_holds_the_rows_that_its_words_use_part_2: 1,
    every_master_holds_the_rows_that_its_words_use_part_3: 2,
    every_master_holds_the_rows_that_its_words_use_part_4: 3,
    every_master_holds_the_rows_that_its_words_use_part_5: 4,
    every_master_holds_the_rows_that_its_words_use_part_6: 5,
    every_master_holds_the_rows_that_its_words_use_part_7: 6,
    every_master_holds_the_rows_that_its_words_use_part_8: 7,
}
