//! How each character of the text of a shape looks, and whether the texts of a drawing read from a VSDX file name their rows as the program that opens such files reads them.

use std::collections::{BTreeMap, BTreeSet};

use diacraft_doc::lang::reading_language;
use diacraft_doc::root_face::DEFAULT_FACE;
use diacraft_doc::whole_row::{Unsaid, is_whole_row, names_no_face, whole_row_cells};
use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Owner, Resolver, RowKey, Section, SectionKey, Shape, ShapeList, ShapeRef, SheetRef, Text, TextPart, Value,
};

/// The kinds of rows that the markers of a text name.
const KINDS: [&str; 3] = ["Character", "Paragraph", "Tabs"];

/// A character of a text and all that the rows in force there say of it.
#[derive(Clone, Debug, PartialEq)]
pub struct LetterLook {
    /// The character, or U+FFFC for a field.
    pub letter: char,
    /// Each cell, by its section and its name: the value, or what a cell that is not there reads as.
    pub says: BTreeMap<String, String>,
}

/// The marker's place in [`KINDS`] and the row it names.
fn marker(part: &TextPart) -> Option<(usize, u32)> {
    match part {
        TextPart::Cp(ix) => Some((0, *ix)),
        TextPart::Pp(ix) => Some((1, *ix)),
        TextPart::Tp(ix) => Some((2, *ix)),
        _ => None,
    }
}

/// Whether the part shows something.
fn shows(part: &TextPart) -> bool {
    match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } => true,
        _ => false,
    }
}

/// What the row `ix` of the section `name` says for the shape at `sheet`.
fn row_says(resolver: &Resolver<'_>, sheet: &SheetRef, name: &str, ix: u32) -> BTreeMap<String, String> {
    let key = SectionKey::new(name, None);
    let language = reading_language(resolver.document());
    let missing: BTreeMap<&str, &str> = whole_row_cells(name, &Unsaid { face: DEFAULT_FACE, language: language.as_str() }).collect();
    let mut names: BTreeSet<String> = missing.keys().map(|cell| (*cell).to_owned()).collect();
    for at in [sheet, &SheetRef::Style(0)] {
        names.extend(resolver.row_cell_names(at, &key, &RowKey::Ix(ix)).unwrap_or_default().iter().map(|cell| cell.as_str().to_owned()));
    }
    let mut says = BTreeMap::new();
    for cell in names {
        let addr = CellAddr::in_row(name, None, RowKey::Ix(ix), &cell);
        let found = resolver.resolve_or_root(sheet, &addr).and_then(|found| found.value.cell).filter(|found| !names_no_face(&cell, found));
        let value = match found {
            Some(found) if found.is_automatic_colour() => Some("automatic".to_owned()),
            Some(found) => found.value.as_ref().map(value_text),
            None => None,
        };
        if let Some(value) = value.or_else(|| missing.get(cell.as_str()).map(|value| value_text(&Value::from_text(value)))) {
            says.insert(format!("{name}.{cell}"), value);
        }
    }
    says
}

fn value_text(value: &Value) -> String {
    value.number().map_or_else(|| value.text().to_owned(), |number| format!("{number:.6}").trim_end_matches('0').trim_end_matches('.').to_owned())
}

/// The text that the shape at `at` shows: its own, or that of its master's shape.
fn shown<'d>(resolver: &Resolver<'d>, at: &ShapeRef) -> Option<&'d Text> {
    let own = resolver.shape(at)?.text.as_deref();
    own.or_else(|| resolver.shape(&resolver.master_step(at).ok()??.shape)?.text.as_deref())
}

/// The look of each character that the shape at `at` shows, in the order of its text.
pub fn letter_looks(doc: &Document, at: &ShapeRef) -> Vec<LetterLook> {
    let resolver = Resolver::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let (mut rows, mut known, mut out) = ([0u32; 3], BTreeMap::new(), Vec::new());
    for part in shown(&resolver, at).into_iter().flat_map(|text| &text.parts) {
        if let Some((kind, ix)) = marker(part) {
            if let Some(row) = rows.get_mut(kind) {
                *row = ix;
            }
            continue;
        }
        let letters: String = match part {
            TextPart::Chars(chars) => chars.to_string(),
            TextPart::Fld { .. } => '\u{fffc}'.to_string(),
            _ => continue,
        };
        let says = known.entry(rows).or_insert_with(|| {
            let of = |(name, ix): (&&str, u32)| row_says(&resolver, &sheet, name, ix);
            KINDS.iter().zip(rows).flat_map(of).collect::<BTreeMap<String, String>>()
        });
        out.extend(letters.chars().map(|letter| LetterLook { letter, says: says.clone() }));
    }
    out
}

/// The shapes of `list` and in them, each with where it is.
fn each_shape<'d>(list: &'d ShapeList, owner: Owner, above: &[u32], visit: &mut dyn FnMut(ShapeRef, &'d Shape)) {
    for (place, shape) in (0u32..).zip(list.iter()) {
        let path: Vec<u32> = above.iter().copied().chain([place]).collect();
        visit(ShapeRef { owner, path: path.clone() }, shape);
        each_shape(&shape.children, owner, &path, visit);
    }
}

/// Every shape of the masters and the pages of `doc`, with where it is.
pub fn every_shape(doc: &Document) -> Vec<(ShapeRef, &Shape)> {
    let mut out = Vec::new();
    for master in doc.masters.iter() {
        each_shape(&master.shapes, Owner::Master(master.id), &[], &mut |at, shape| out.push((at, shape)));
    }
    for page in doc.pages.iter() {
        each_shape(&page.shapes, Owner::Page(page.id), &[], &mut |at, shape| out.push((at, shape)));
    }
    out
}

/// What is wrong with the numbers of the rows that the texts of `doc`, read from a VSDX file, name: **the program that opens such a file gives row 0 to the first run of a text, row 1 to the second,
/// and so on**, and it takes a cell that a row past the first lacks from nowhere. So the markers of each kind are 0, 1, 2 and so on, the first
/// of them stands before the first word, the section holds a row for each where there is more than the mark 0, and every row of letters and paragraphs past the first states every cell itself, also
/// over a row of its master. Empty for a drawing whose texts all are so.
pub fn misnumbered_texts(doc: &Document) -> Vec<String> {
    let (resolver, unsaid) = (Resolver::new(doc), Unsaid::of(doc, ""));
    let mut out = Vec::new();
    for (at, shape) in every_shape(doc) {
        let master = resolver.master_step(&at).ok().flatten().and_then(|step| resolver.shape(&step.shape));
        for kind in 0..KINDS.len() {
            check(shape, master.map(AsRef::as_ref), kind, &unsaid, &mut |fault| out.push(format!("{:?} shape {}: {fault}", at.owner, shape.id)));
        }
    }
    out
}

fn section<'s>(shape: &'s Shape, name: &str) -> Option<&'s Section> {
    shape.sheet.sections.iter().find(|section| section.name.as_str() == name && !section.del).map(AsRef::as_ref)
}

/// The checks of [`misnumbered_texts`] for one shape and the kind of rows at the place `kind` in [`KINDS`].
fn check(shape: &Shape, master: Option<&Shape>, kind: usize, unsaid: &Unsaid<'_>, report: &mut dyn FnMut(String)) {
    let name = KINDS.get(kind).copied().unwrap_or_default();
    let own = section(shape, name);
    let row = |ix: u32| own.and_then(|section| section.row(&RowKey::Ix(ix)));
    let masters_row = |ix: u32| master.and_then(|master| section(master, name)).and_then(|section| section.row(&RowKey::Ix(ix)));
    let marks = |text: &Text| -> Vec<u32> { text.parts.iter().filter_map(marker).filter(|(of, _)| *of == kind).map(|(_, ix)| ix).collect() };
    if let Some(text) = shape.text.as_deref() {
        let named = marks(text);
        if !named.iter().copied().eq((0u32..).take(named.len())) {
            report(format!("the marks of {name} are {named:?}"));
        }
        let first_mark = text.parts.iter().position(|part| marker(part).is_some_and(|(of, _)| of == kind));
        let first_word = text.parts.iter().position(shows);
        let says_something = row(0).is_some_and(|row| !row.del && !row.cells.is_empty());
        match (first_mark, first_word) {
            (Some(mark), Some(word)) if word < mark => report(format!("words stand before the first mark of {name}")),
            (None, Some(_)) if says_something => report(format!("the row 0 of {name} has cells and no mark names it")),
            _ => {}
        }
    }
    let named = shape.text.as_deref().or_else(|| master?.text.as_deref()).map(marks).unwrap_or_default();
    // The only run takes what stands under a first row that is not there.
    let needs_a_row = named != [0] || row(0).is_some();
    for ix in named.into_iter().filter(|_| needs_a_row) {
        // A paragraph with no stops says so with the row of its master marked as deleted.
        if !row(ix).is_some_and(|row| !row.del || name == "Tabs") && masters_row(ix).is_none_or(|row| row.del) {
            report(format!("a mark names row {ix} of {name}, which is not there"));
        }
    }
    for row in own.into_iter().flat_map(|section| section.rows.iter()).filter(|row| !row.del && row.ix.is_some_and(|ix| ix > 0)) {
        // (A drawing opened from a file lacks the default face that the file states in such a row, `root_face::taken_out_of_the_rows`: a sweep of written files looks for it in the file.)
        let mut cells = row.cells.clone();
        if name == "Character" && unsaid.face == DEFAULT_FACE && !cells.contains_key("Font") {
            cells.insert(CellName::new("Font"), Cell::constant(Value::from_text(DEFAULT_FACE)));
        }
        if !is_whole_row(name, unsaid, &cells) {
            let lacking: Vec<&str> = whole_row_cells(name, unsaid).map(|(cell, _)| cell).filter(|cell| !row.cells.contains_key(*cell)).collect();
            report(format!("the row {} of {name} lacks {lacking:?}", row.ix.unwrap_or_default()));
        }
    }
}
