//! The links of the shapes a published PDF draws, by the page that holds each shape and the shape's `ID`.

use std::collections::HashSet;

use diacraft_doc::{Document, Resolver, ShapeRef};
use diacraft_pdf::{LinkTo, LinkWords, Links, PublishPage};

use crate::draw::links;
use crate::io::export::shape_links::{self, Destination};

/// The most characters of a link's description that are kept.
const MAX_WORDS_CHARS: usize = 1_000;

/// The links of the shapes `pages` draw, and the descriptions of those that have one. A page drawn with its background pages takes theirs
/// too, when `background`.
pub(super) fn of(doc: &Document, pages: &[PublishPage], background: bool) -> (Links, LinkWords) {
    let res = Resolver::new(doc);
    let (mut to, mut words) = (Links::new(), LinkWords::new());
    let mut walked = HashSet::new();
    for sheet in pages.iter().map(|page| &page.sheet) {
        // A sheet of chosen top shapes draws them alone, and no background page.
        if let Some(chosen) = &sheet.shapes {
            let chosen: HashSet<u32> = chosen.iter().copied().collect();
            read_page(doc, &res, sheet.page, Some(&chosen), &mut to, &mut words);
            continue;
        }
        let behind = if background { doc.background_chain(sheet.page) } else { Vec::new() };
        for page in std::iter::once(sheet.page).chain(behind.iter().map(|page| page.id)) {
            if walked.insert(page) {
                read_page(doc, &res, page, None, &mut to, &mut words);
            }
        }
    }
    (to, words)
}

/// How many links the pages of `pages` hold of their own: a link of a page has no drawing to stand on, so none is in the file.
pub(super) fn of_the_pages(doc: &Document, pages: &[PublishPage]) -> usize {
    let own: HashSet<u32> = pages.iter().map(|page| page.sheet.page).collect();
    // Links that cannot be read are one that could not be written.
    own.into_iter().map(|page| links::read_page_links(doc, page).map_or(1, |found| found.iter().filter(|link| !link.invisible).count())).sum()
}

/// Reads the links of the shapes of `page`, of those inside the top shapes `only` when it is given.
fn read_page(doc: &Document, res: &Resolver<'_>, page: u32, only: Option<&HashSet<u32>>, to: &mut Links, words: &mut LinkWords) {
    let Some(found) = doc.page(page) else { return };
    shape_links::each_shape(found, |at, shape| {
        let chosen = only.is_none_or(|only| top_of(found, &at).is_some_and(|top| only.contains(&top)));
        if chosen {
            read_shape(doc, res, &at, (page, shape.id), to, words);
        }
    });
}

/// The `ID` of the top shape that holds the shape at `at`.
fn top_of(page: &diacraft_doc::Page, at: &ShapeRef) -> Option<u32> {
    let top = usize::try_from(*at.path.first()?).ok()?;
    page.shapes.get(top).map(|shape| shape.id)
}

/// The link the drawing of one shape carries, when it has one.
fn read_shape(doc: &Document, res: &Resolver<'_>, at: &ShapeRef, key: (u32, u32), to: &mut Links, words: &mut LinkWords) {
    let Ok(found) = links::read_links_with(doc, res, at) else {
        // Links that cannot be read (too many rows, too much text) are one link that could not be written.
        to.insert(key, LinkTo::Refused);
        return;
    };
    let Some(link) = shape_links::default_link(&found).and_then(|i| found.get(i)) else { return };
    let goes = match shape_links::destination(doc, link) {
        Some(Destination::Address(address)) => LinkTo::Address(address),
        Some(Destination::Page(page) | Destination::Shape { page, .. }) => LinkTo::Page(page),
        None => LinkTo::Refused,
    };
    to.insert(key, goes);
    let said = link.description.trim();
    if !said.is_empty() {
        words.insert(key, said.chars().take(MAX_WORDS_CHARS).collect());
    }
}
