//! The pages of a drawing and the choices a report would take, as a card and a program read them before they ask for a process report.

use std::path::Path;

use diacraft_doc::Document;

use super::content::{Tried, subtitle_of, title_of, told_pages};
use super::options::{Options, Pages};
use super::page_read::PageRead;
use super::words::Words;
use crate::draw::Reader;

/// A page of the drawing as the choice of pages offers it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ListedPage {
    /// The page's `ID`.
    pub id: u32,
    /// Its name.
    pub name: String,
    /// Whether it holds a BPMN element.
    pub bpmn: bool,
    /// The elements a report with every kind tells on it; `None` for a page that holds more than a process may, which a report refuses.
    pub elements: Option<usize>,
}

/// Every page of the drawing, in the drawing's page order.
pub fn listed_pages(doc: &Document) -> Vec<ListedPage> {
    let reader = Reader::new(doc);
    let every = Options::default().settled();
    let words = Words::default();
    doc.numbered_pages()
        .map(|page| {
            let read = PageRead::new(&reader, page).ok().map(|mut read| {
                read.tell(&every, &words);
                (read.is_bpmn(), read.chapters.iter().map(|chapter| chapter.elements.len()).sum::<usize>())
            });
            // A page that cannot be read holds too much of a process.
            let (bpmn, elements) = read.map_or((true, None), |(bpmn, elements)| (bpmn, Some(elements)));
            ListedPage { id: page.id, name: page.name.to_string(), bpmn, elements }
        })
        .collect()
}

/// `options` with the title, the line under it and the pages a report takes where they were not chosen. `path` is the drawing's file.
pub fn resolved(doc: &Document, path: Option<&Path>, mut options: Options) -> Options {
    options.title = Some(title_of(doc, path, &options));
    options.subtitle = Some(subtitle_of(doc, &options));
    if options.pages.is_none() {
        let reader = Reader::new(doc);
        let pages: Vec<Tried<'_>> = doc.numbered_pages().map(|page| (&**page, PageRead::new(&reader, page))).collect();
        let told = told_pages(doc, &Options::default(), &pages).unwrap_or_default();
        let ids: Vec<u32> = doc.numbered_pages().map(|page| page.id).filter(|id| told.contains(id)).collect();
        options.pages = (!ids.is_empty()).then_some(Pages::These(ids));
    }
    options
}
