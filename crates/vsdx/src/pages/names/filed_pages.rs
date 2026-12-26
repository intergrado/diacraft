//! The names under which the file saved into holds the pages of a drawing.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Page};

/// The pages of the file beside those of the drawing. Two pages of a damaged file may have one number: a page is held against the one that has its place among the pages of its number, where the file and
/// the drawing have as many of them, and else against all of that number.
pub(super) struct FiledPages<'f> {
    /// By the place of a page in the drawing: the page of the file that has its place. `None` where the two have not as many pages of its number.
    beside: Vec<Option<&'f Page>>,
    /// The number and the two names of each page of the file.
    named: HashSet<(u32, &'f str, Option<&'f str>)>,
}

impl<'f> FiledPages<'f> {
    /// The pages of `file`, none for a drawing that is not saved into one, beside those of `doc`.
    pub(super) fn of(doc: &Document, file: Option<&'f Document>) -> FiledPages<'f> {
        let mut there: HashMap<u32, Vec<&'f Page>> = HashMap::new();
        for page in file.into_iter().flat_map(|file| file.pages.iter()) {
            there.entry(page.id).or_default().push(page);
        }
        let mut here: HashMap<u32, usize> = HashMap::new();
        // The place of each page among those of its number. When all are counted, `here` says how many there are.
        let places: Vec<(u32, usize)> = doc
            .pages
            .iter()
            .map(|page| {
                let count = here.entry(page.id).or_default();
                let place = *count;
                *count = count.saturating_add(1);
                (page.id, place)
            })
            .collect();
        let beside = |(id, place): (u32, usize)| there.get(&id).filter(|pages| here.get(&id) == Some(&pages.len()))?.get(place).copied();
        let named = there.values().flatten().map(|page| (page.id, &*page.name, page.name_u.as_deref())).collect();
        FiledPages { beside: places.into_iter().map(beside).collect(), named }
    }

    /// Whether the file holds the page at the place `at` of the drawing under the names that `page` has.
    pub(super) fn holds(&self, at: usize, page: &Page) -> bool {
        match self.beside.get(at).copied().flatten() {
            Some(filed) => filed.name == page.name && filed.name_u == page.name_u,
            None => self.named.contains(&(page.id, &*page.name, page.name_u.as_deref())),
        }
    }
}
