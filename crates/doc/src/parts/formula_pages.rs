//! The pages of a drawing by the names a formula gives them (`docs/commands/sheet.md`, "The name of a page").
//!
//! A page has the name of its tab (`Name`), which a person changes, and a universal name (`NameU`), which stays. A formula is **kept** with the universal name, so that a rename leaves it as it is
//! and another program finds the page, and it is **shown** with the name of the tab, which is what a person types. Between the two only the bytes in the brackets of `Pages[...]` change.

use std::cell::OnceCell;
use std::collections::HashMap;

use diacraft_formula::{Formula, Index, page_index, page_index_text, parse, with_page_names};

use crate::{Document, Page};

/// The pages of one drawing by the names a formula gives them. The names are listed once, when a formula first names a page, whatever the number of formulas read.
pub struct FormulaPages<'d> {
    doc: &'d Document,
    names: OnceCell<Names<'d>>,
}

/// The first page of the list that has each name. The names are compared as they are written.
struct Names<'d> {
    universal: HashMap<&'d str, &'d Page>,
    of_the_tab: HashMap<&'d str, &'d Page>,
}

impl<'d> FormulaPages<'d> {
    /// For the formulas of `doc`.
    pub fn new(doc: &'d Document) -> FormulaPages<'d> {
        FormulaPages { doc, names: OnceCell::new() }
    }

    /// Whether `name` is the universal name of a page.
    pub fn is_universal(&self, name: &str) -> bool {
        self.names().universal.contains_key(name)
    }

    /// The formula `typed` as it is kept: each page it names, by the name of its tab first and by its universal name after it, is named so that a formula reads that page.
    ///
    /// `None` when it stands so already, when it names no page of the drawing, and for a text that does not parse. A page that no name reads keeps the name typed: one with no universal
    /// name of its own whose tab has the universal name of another page.
    pub fn kept(&self, typed: &str) -> Option<Formula> {
        let text = with_page_names(typed, &mut |index, held| {
            // The digits as they were typed: `007` is the name of a tab before it is the number 7.
            let name = if let Index::Name(name) = index { &**name } else { held.trim() };
            let page = self.typed(name).or_else(|| self.read(index))?;
            self.name_that_reads(page).filter(|name| name != held)
        })?;
        Some(parse(&text)).filter(Formula::is_parsed)
    }

    /// The text of the formula `kept` as a person reads and types it: each page it reads is named by its tab. A tab whose name, typed, would find another page (a file may give two pages one
    /// name) leaves the page its universal name.
    ///
    /// `None` when it stands so already and when it reads no page.
    pub fn shown(&self, kept: &str) -> Option<String> {
        with_page_names(kept, &mut |index, _| {
            let page = self.read(index)?;
            let finds = |name: &&str| self.typed(name).is_some_and(|found| std::ptr::eq(found, page));
            let name = [Some(&*page.name), page.name_u.as_deref()].into_iter().flatten().find(finds).unwrap_or(&page.name);
            let stands = match index {
                Index::Name(held) => **held == *name,
                Index::Number(number) => number.to_string() == name,
            };
            (!stands).then(|| in_brackets(name))
        })
    }

    fn names(&self) -> &Names<'d> {
        self.names.get_or_init(|| {
            let mut names = Names { universal: HashMap::new(), of_the_tab: HashMap::new() };
            for page in self.doc.pages.iter() {
                if let Some(name) = page.name_u.as_deref() {
                    names.universal.entry(name).or_insert(page);
                }
                names.of_the_tab.entry(&page.name).or_insert(page);
            }
            names
        })
    }

    /// The page a person means by `name`: the one whose tab says so, else the one with that universal name.
    fn typed(&self, name: &str) -> Option<&'d Page> {
        let names = self.names();
        names.of_the_tab.get(name).or_else(|| names.universal.get(name)).copied()
    }

    /// The page a formula reads by `index`, as [`Document::page_an_index_finds`] says: by its universal name first, and a number by that name alone.
    fn read(&self, index: &Index) -> Option<&'d Page> {
        let names = self.names();
        match index {
            Index::Name(name) => names.universal.get(&**name).or_else(|| names.of_the_tab.get(&**name)).copied(),
            Index::Number(number) => names.universal.get(number.to_string().as_str()).copied(),
        }
    }

    /// The text between the brackets by which a formula reads `page`: its universal name, or its tab's when it has none or another page has the same. In quotes where the name without them is
    /// a number or cannot stand there.
    fn name_that_reads(&self, page: &Page) -> Option<String> {
        let reads = |index: &Index| self.read(index).is_some_and(|found| std::ptr::eq(found, page));
        [page.name_u.as_deref(), Some(&*page.name)].into_iter().flatten().find_map(|name| {
            if reads(&page_index(name)) {
                Some(in_brackets(name))
            } else {
                reads(&Index::Name(name.into())).then(|| format!("'{}'", name.replace('\'', "''")))
            }
        })
    }
}

/// `name` as it stands between the brackets, without quotes where it can ([`page_index_text`]).
fn in_brackets(name: &str) -> String {
    let text = page_index_text(name);
    text.strip_prefix('[').and_then(|text| text.strip_suffix(']')).unwrap_or(&text).to_owned()
}
