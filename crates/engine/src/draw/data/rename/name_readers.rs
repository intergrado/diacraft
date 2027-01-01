//! For each name a formula reads a shape by, the sheets whose formulas use it, found in one walk of the drawing.
//!
//! A rename writes `Sheet.<ID>` over a name and never adds a name, so what is listed at the first plan stays right: a sheet that no longer uses a name is read again and left as it is.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use diacraft_doc::{Document, FormulaSlot, Sheet};
use diacraft_formula::PathQualifier;

use crate::draw::Problem;
use crate::draw::change_ids::{self, Reader};
use crate::draw::remap::cells;

/// Where a formula looks for the shape a name names: among the peers of its own shape, or on the top level of a page it names by `Pages[..]`.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Among {
    /// The level of a shape's peers: its page and the path of its parent.
    Level(u32, Vec<u32>),
    Pages,
}

/// A name a formula reads a shape by: the whole of it, or the name and the `ID` it splits into.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(super) enum Name {
    Whole(Arc<str>),
    Numbered(Arc<str>, u32),
}

/// The sheets of the drawing by the names their formulas read shapes by.
#[derive(Default)]
pub(super) struct NameReaders {
    /// The sheets with such a formula, in the order of the walk.
    sheets: Vec<Reader>,
    /// The places in `sheets` of those that use each name.
    by_name: BTreeMap<(Among, Name), Vec<usize>>,
}

impl NameReaders {
    /// Looks at every sheet of `doc` that a rename follows: the pages and their shapes, the document's sheet and the styles.
    pub(super) fn of(doc: &Document) -> Result<NameReaders, Problem> {
        let mut found = NameReaders::default();
        let owners: Vec<u32> = doc.pages.iter().map(|p| p.id).collect();
        for on in owners {
            change_ids::walk(doc, on, |path, sheet| {
                let reader = path.map_or(Reader::Page(on), |path| Reader::Shape(on, path.to_vec()));
                found.note(reader, sheet);
                None
            })?;
        }
        found.note(Reader::Document, &doc.sheet);
        for (at, style) in doc.styles.iter().enumerate() {
            found.note(Reader::Style(at), &style.sheet);
        }
        Ok(found)
    }

    /// The sheets that may name by one of `names` a shape of the level of page `page` whose parent is at `parent`, in the order of the walk, each once.
    pub(super) fn of_names(&self, page: u32, parent: &[u32], names: &[Name]) -> Vec<&Reader> {
        let mut found: BTreeSet<usize> = BTreeSet::new();
        for name in names {
            let mut wheres = vec![Among::Level(page, parent.to_vec())];
            // Only a shape of the top level is named through its page.
            if parent.is_empty() {
                wheres.push(Among::Pages);
            }
            for among in wheres {
                found.extend(self.by_name.get(&(among, name.clone())).into_iter().flatten().copied());
            }
        }
        found.into_iter().filter_map(|at| self.sheets.get(at)).collect()
    }

    /// Lists `sheet`, at `reader`, under each name its formulas read a shape by.
    fn note(&mut self, reader: Reader, sheet: &Arc<Sheet>) {
        let level = match &reader {
            Reader::Shape(on, path) => path.split_last().map(|(_, parent)| Among::Level(*on, parent.to_vec())),
            _ => None,
        };
        let at = self.sheets.len();
        let mut listed = false;
        for (_, cell) in cells(sheet) {
            let FormulaSlot::Local(formula) = &cell.formula else { continue };
            if !formula.source.contains('!') {
                continue;
            }
            // A call names a shape as a reference to a cell does, so the chains before both are read.
            let Ok(chains) = diacraft_formula::qualifier_chains(&formula.source) else { continue };
            for chain in &chains {
                for (among, name) in names_read(chain, level.as_ref()) {
                    let sheets = self.by_name.entry((among, name)).or_default();
                    if sheets.last() != Some(&at) {
                        sheets.push(at);
                    }
                    listed = true;
                }
            }
        }
        if listed {
            self.sheets.push(reader);
        }
    }
}

/// The names the qualifiers of `chain` read a shape by, each with where it looks: `level` is that of the peers of the shape that holds the formula, if a shape holds it.
fn names_read(chain: &[Option<PathQualifier>], level: Option<&Among>) -> Vec<(Among, Name)> {
    let (among, segments) = match chain {
        [Some(shape)] => match level {
            Some(level) => (level.clone(), &shape.path),
            None => return Vec::new(),
        },
        [Some(pages), Some(shape)] if pages.path.first().is_some_and(|p| p.name.eq_ignore_ascii_case("Pages")) => (Among::Pages, &shape.path),
        _ => return Vec::new(),
    };
    let Some(whole) = diacraft_calc::shape_name_of(segments) else { return Vec::new() };
    let mut names = vec![(among.clone(), Name::Whole(Arc::from(whole.as_str())))];
    if let Some((name, id)) = diacraft_calc::name_and_id(&whole) {
        names.push((among, Name::Numbered(Arc::from(name), id)));
    }
    names
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/rename/name_readers/tests.rs"]
mod tests;
