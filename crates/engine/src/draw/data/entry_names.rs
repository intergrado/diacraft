//! A formula is put in the form every program reads when it is entered (`docs/commands/sheet.md`): a page that is named by its tab by its universal name, the own sheet of
//! another page in full, `Pages[Plan]!ThePage!PageWidth`, a page's name without quotes, plain blanks, a shape of the formula's own page as
//! `Sheet.5!Width` and not through `ThePage!`, and a shape's name without the quotes it does not need.
//!
//! A name in single quotes that begins a sheet qualifier (`'X'!`, `'X'.7!`) is written bare only when the parser reads it bare as that one name, it
//! is no reserved word, function or section, it reads the same shape without the quotes on the sheet written, and the whole formula keeps its
//! references. Only an entry is rewritten (`sheet.set_cell`, `sheet.set_cells`: [`crate::draw::sheet::apply_entered`], and what the formula of a custom field names:
//! [`field_formula`]); a formula read from a file or written by a command is kept as it is.
//!
//! A text with no `'` and `!` is not read again, and one locator serves all the writes of a call. The work has a budget of its own, past which the
//! quotes stay: an entry is never refused for them.

use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator, function_names};
use diacraft_doc::{CommonForm, Document, Owner, SECTION_SPELLINGS, ShapeRef, SheetRef};
use diacraft_formula::{
    CellRef, Expr, Formula, MAX_NODES, PathQualifier, Qualifier, QuotedQualifier, RefSpan, Segment, parse, qualifier_chains, quoted_qualifiers,
    reference_spans, sheet_id,
};

use crate::draw::remap::splice;

/// The words a qualifier reads as something other than the name of a shape, in any letter case.
const WORDS: [&str; 8] = ["Sheet", "Pages", "Masters", "Styles", "ThePage", "TheDoc", "TRUE", "FALSE"];

/// A cell every sheet can be asked for: only the sheet a reference finds is looked at.
const ANY_CELL: &str = "Width";

/// The word that names the sheet of the page a formula is on.
const THE_PAGE: &str = "ThePage";

/// The most bytes the formulas of one call grow by when their pages are named by their universal names, which a file may make long. A formula past it keeps the names typed.
const MAX_GROWTH: usize = 4 << 20;

/// The reader of the entries of one call.
pub(in crate::draw) struct Entered<'d, 'c> {
    doc: &'d Document,
    form: CommonForm<'d>,
    locator: Locator<'d, 'c>,
    /// What is left of [`MAX_GROWTH`].
    growth_left: usize,
}

impl<'d, 'c> Entered<'d, 'c> {
    /// A reader of entries into the cells of `doc`, as it is before the call writes.
    pub(in crate::draw) fn new(doc: &'d Document, ctx: &'c mut EvalCtx) -> Entered<'d, 'c> {
        Entered { doc, form: CommonForm::new(doc), locator: Locator::new(doc, ctx), growth_left: MAX_GROWTH }
    }

    /// The formula `typed` into a cell of `sheet` as it is kept: with each page by its universal name ([`FormulaPages::kept`](diacraft_doc::FormulaPages::kept)), with what it
    /// names written as [`Entered::named`] says, and the quotes it does not need dropped.
    /// `nodes_left` is what the call has left of its parts of formulas once `typed` is counted: the text kept may have a part more than the text typed, which stays where the formula then no
    /// longer fits.
    pub(in crate::draw) fn formula(&mut self, sheet: &SheetRef, typed: Arc<Formula>, nodes_left: &mut usize) -> Arc<Formula> {
        let typed = match self.form.pages().kept(&typed.source) {
            Some(formula) => self.within_growth(typed, formula, nodes_left),
            None => typed,
        };
        let typed = self.named(sheet, typed, nodes_left);
        let Some(text) = self.text(sheet, &typed.source) else { return typed };
        if same_references(&typed.source, &text) { kept(typed, parse(&text), nodes_left) } else { typed }
    }

    /// `typed` in the form every program reads ([`CommonForm`]), and with a shape of the page of `sheet` named by its `ID` alone.
    pub(in crate::draw) fn named(&mut self, sheet: &SheetRef, typed: Arc<Formula>, nodes_left: &mut usize) -> Arc<Formula> {
        let typed = match self.form.of(&typed.source) {
            Some(form) => kept(typed, form, nodes_left),
            None => typed,
        };
        match self.by_id(sheet, &typed.source) {
            Some(text) => kept(typed, parse(&text), nodes_left),
            None => typed,
        }
    }

    /// `other`, which names the pages of `typed` by other names, when the call may still grow by what it is longer; else `typed`.
    fn within_growth(&mut self, typed: Arc<Formula>, other: Formula, nodes_left: &mut usize) -> Arc<Formula> {
        let Some(left) = self.growth_left.checked_sub(other.source.len().saturating_sub(typed.source.len())) else { return typed };
        self.growth_left = left;
        kept(typed, other, nodes_left)
    }

    /// The text of `source` with `Sheet.<id>!` for each shape it names through `ThePage!`, by `Sheet.<id>` or by a name; `None` when it names none so. A name that finds no shape stays as it is,
    /// and so does a formula of a master, which is read on the page of each of its instances and names a shape of that page.
    fn by_id(&mut self, sheet: &SheetRef, source: &str) -> Option<String> {
        if !matches!(sheet, SheetRef::Page(_) | SheetRef::Shape(ShapeRef { owner: Owner::Page(_), .. })) || !mentions_the_page(source) {
            return None;
        }
        let mut edits: Vec<(usize, usize, String)> = Vec::new();
        for chain in qualifier_chains(source).ok()? {
            let [Some(page), Some(shape)] = chain.as_slice() else { continue };
            if !is_the_page(&page.path) {
                continue;
            }
            let Some(id) = self.id_on_the_page(sheet, source, page, shape) else { continue };
            let (Some(from), Some(to)) = (page.segments.first(), shape.segments.last()) else { continue };
            edits.push((from.name.start, to.name.end, format!("Sheet.{id}")));
        }
        if edits.is_empty() { None } else { splice(source, edits) }
    }

    /// The `ID` of the shape that `shape` names after `page`, which is `ThePage`, in the formula `source` of a cell of `sheet`: the number of a `Sheet.<id>`, or that of the shape a name
    /// finds. `None` when `Sheet.<ID>` alone reads another sheet than the two do.
    fn id_on_the_page(&mut self, sheet: &SheetRef, source: &str, page: &PathQualifier, shape: &PathQualifier) -> Option<u32> {
        let found = self.sheet_read(sheet, vec![Qualifier::Path(page.path.clone()), Qualifier::Path(shape.path.clone())]);
        let id = match (sheet_id(source, shape), &found) {
            (Some((_, _, id)), _) => id,
            (None, Some(SheetRef::Shape(at))) if shape.path.iter().all(|segment| segment.index.is_none()) => self.doc.shape(at)?.id,
            _ => return None,
        };
        let alone = Qualifier::Path(vec![Segment::new("Sheet"), Segment::new(&id.to_string())]);
        (self.sheet_read(sheet, vec![alone]) == found).then_some(id)
    }

    /// The text of `source` with the quotes it does not need dropped; `None` when it keeps them all.
    fn text(&mut self, sheet: &SheetRef, source: &str) -> Option<String> {
        if !source.contains('\'') || !source.contains('!') {
            return None;
        }
        let mut out = String::new();
        let mut copied = 0_usize;
        for quoted in quoted_qualifiers(source).ok()? {
            let Some(name) = self.needless(sheet, &quoted) else { continue };
            out.push_str(source.get(copied..quoted.name.start)?);
            out.push_str(&name);
            copied = quoted.name.end;
        }
        if copied == 0 {
            return None;
        }
        out.push_str(source.get(copied..)?);
        Some(out)
    }

    /// The name inside the quotes of `quoted`, when it needs none in a cell of `sheet`.
    fn needless(&mut self, sheet: &SheetRef, quoted: &QuotedQualifier) -> Option<Arc<str>> {
        let (last, before) = quoted.chain.split_last()?;
        let Qualifier::Path(part) = last else { return None };
        let (first, after) = part.split_first()?;
        if first.index.is_some() || after.len() > 1 || after.iter().any(|s| s.index.is_some()) {
            return None;
        }
        let mut bare = bare_segments(&first.name)?;
        // A name that is a word, a point and digits is the whole qualifier: with a number after it, it would read as three parts.
        if bare.len() > 1 && !after.is_empty() {
            return None;
        }
        if bare.first().is_none_or(|word| reserved(&word.name)) {
            return None;
        }
        bare.extend_from_slice(after);
        let with_quotes = self.sheet_read(sheet, quoted.chain.clone())?;
        if !matches!(with_quotes, SheetRef::Shape(_)) {
            return None;
        }
        let mut chain = before.to_vec();
        chain.push(Qualifier::Path(bare));
        (self.sheet_read(sheet, chain)? == with_quotes).then(|| Arc::clone(&first.name))
    }

    /// The sheet the qualifiers `chain` name in a formula on `sheet`.
    fn sheet_read(&mut self, sheet: &SheetRef, chain: Vec<Qualifier>) -> Option<SheetRef> {
        let reference = CellRef { qualifiers: chain, path: vec![Segment::new(ANY_CELL)] };
        self.locator.locate(sheet, &reference).map(|(found, _)| found)
    }
}

/// The text the formula `typed` of a field of the shape `at` is kept as: with what it names written as [`Entered::named`] says.
pub(in crate::draw) fn field_formula(doc: &Document, at: &ShapeRef, typed: Formula) -> String {
    let (mut ctx, mut nodes_left) = (context(), MAX_NODES);
    Entered::new(doc, &mut ctx).named(&SheetRef::Shape(at.clone()), Arc::new(typed), &mut nodes_left).source.to_string()
}

/// `other`, which says what `typed` says in other words, when it parsed and fits in what is left of the call's parts; else `typed`.
fn kept(typed: Arc<Formula>, other: Formula, nodes_left: &mut usize) -> Arc<Formula> {
    let left = nodes_left.saturating_add(typed.node_count()).checked_sub(other.node_count());
    let Some(left) = left.filter(|_| other.is_parsed()) else { return typed };
    *nodes_left = left;
    Arc::new(other)
}

/// Whether the qualifier `path` is `ThePage`, the sheet of the page a formula is on or of the page before it.
pub(in crate::draw) fn is_the_page(path: &[Segment]) -> bool {
    matches!(path, [word] if word.index.is_none() && word.name.eq_ignore_ascii_case(THE_PAGE))
}

/// Whether the text can hold a `ThePage!`: a cheap test, so that a formula is read only when it may need the work.
fn mentions_the_page(source: &str) -> bool {
    source.contains('!') && source.as_bytes().windows(THE_PAGE.len()).any(|word| word.eq_ignore_ascii_case(THE_PAGE.as_bytes()))
}

/// The context a call's entries are read in.
pub(in crate::draw) fn context() -> EvalCtx {
    EvalCtx::new(EvalOptions::default(), Budget::default())
}

/// The parts the parser makes of `name` written bare before a `!`, when it reads it as that one name: its parts, joined by points, are `name`, none has an index, and nothing else
/// comes out of it (a space at an end, a word operator, a call, a second qualifier all make another tree).
fn bare_segments(name: &str) -> Option<Vec<Segment>> {
    if name.contains('\'') {
        return None;
    }
    let Ok(Expr::Ref(read)) = parse(&format!("{name}!{ANY_CELL}")).ast else { return None };
    let [Qualifier::Path(segments)] = read.qualifiers.as_slice() else { return None };
    let fits = segments.iter().all(|segment| segment.index.is_none()) && name.split('.').eq(segments.iter().map(|segment| &*segment.name));
    fits.then(|| segments.clone())
}

/// Whether `rewritten` has the references `typed` has: as many, each the same text once the quotes are left out. A reference that was a name in quotes and is now bare is the
/// same reference; one that has taken in the words before it, or been split, is not.
fn same_references(typed: &str, rewritten: &str) -> bool {
    let (Ok(before), Ok(after)) = (reference_spans(typed), reference_spans(rewritten)) else { return false };
    let plain = |text: &str, span: &RefSpan| text.get(span.start..span.end).map(|read| read.replace('\'', ""));
    before.len() == after.len()
        && before.iter().zip(&after).all(|(old, new)| {
            let (old, new) = (plain(typed, old), plain(rewritten, new));
            old.is_some() && old == new
        })
}

/// Whether `word` means something of its own before a `!`, or is the name of a function or of a section: its quotes stay.
fn reserved(word: &str) -> bool {
    static FUNCTIONS: OnceLock<HashSet<String>> = OnceLock::new();
    let functions = FUNCTIONS.get_or_init(|| function_names().into_iter().map(str::to_ascii_uppercase).collect());
    let geometry = word
        .get(.."Geometry".len())
        .is_some_and(|head| head.eq_ignore_ascii_case("Geometry") && word.bytes().skip(head.len()).all(|b| b.is_ascii_digit()));
    geometry
        || WORDS.iter().any(|w| word.eq_ignore_ascii_case(w))
        || SECTION_SPELLINGS.iter().any(|(spelling, element)| word.eq_ignore_ascii_case(spelling) || word.eq_ignore_ascii_case(element))
        || functions.contains(&word.to_ascii_uppercase())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data/entry_names/tests.rs"]
mod tests;
