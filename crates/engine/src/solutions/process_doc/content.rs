//! The whole report of a drawing: which pages it tells, its head, a chapter for each page and the resources at the end.

use std::collections::HashSet;
use std::path::Path;

use diacraft_doc::lang::stated_language;
use diacraft_doc::{Document, Page};

use super::counts::{Counts, PageCount};
use super::draft::Draft;
use super::drawn::picture_of;
use super::options::{Options, Pages, Settled};
use super::page_read::PageRead;
use super::words::{Label, Words};
use super::{Made, page, resources};
use crate::draw::{Problem, Reader};
use crate::webpage::default_title;

/// The title a drawing has before it is given one.
const UNTITLED: &str = "Untitled";

/// What every chapter is told from.
pub(super) struct Telling<'r, 'd> {
    pub(super) reader: &'r Reader<'d>,
    pub(super) words: &'r Words,
    pub(super) choices: Settled,
    /// The pages that have a chapter.
    pub(super) told: HashSet<u32>,
}

/// A page of the drawing, and its process or why that could not be read.
pub(super) type Tried<'d> = (&'d Page, Result<PageRead<'d>, Problem>);

/// Makes the report of `doc`, whose file is `path`, as `options` say, in the words `words`. It changes nothing, and equal drawings give equal reports.
///
/// The choices are taken as they are: a caller lays those the drawing keeps under them ([`Options::saved`], [`Options::over`]). A page asked for that is no page of the drawing is
/// refused, and so is one that is told and holds more than a BPMN file may.
pub fn build(doc: &Document, path: Option<&Path>, options: &Options, words: &Words) -> Result<Made, Problem> {
    let reader = Reader::new(doc);
    let mut pages: Vec<Tried<'_>> = doc.numbered_pages().map(|page| (&**page, PageRead::new(&reader, page))).collect();
    let told = told_pages(doc, options, &pages)?;
    let telling = Telling { reader: &reader, words, choices: options.settled(), told };
    let mut draft = Draft::default();
    head(doc, path, options, words, &mut draft);
    // Every page is worked out before the first is written: a link goes to a page that comes later too.
    for (page, tried) in &mut pages {
        if telling.told.contains(&page.id) {
            match tried {
                Ok(read) => read.tell(&telling.choices, words),
                Err(problem) => return Err(problem.clone()),
            }
        }
    }
    let read: Vec<&PageRead<'_>> = pages.iter().filter_map(|(_, tried)| tried.as_ref().ok()).collect();
    let mut counts = Counts::default();
    let mut pictures = Vec::new();
    for page in read.iter().filter(|read| telling.told.contains(&read.page.id)) {
        let slot = u32::try_from(pictures.len()).map_err(|_| Problem::failed("The process document has too many pages."))?;
        let picture = picture_of(&telling, page)?;
        let elements = page::tell(&telling, page, slot, &picture, &mut draft)?;
        pictures.push(picture);
        counts.elements = counts.elements.saturating_add(elements);
        counts.pages.push(PageCount { id: page.page.id, name: page.page.name.to_string(), elements });
    }
    counts.resources = resources::tell(&telling, &read, &mut draft)?;
    (counts.links_dropped, counts.documentation_plain) = (draft.links_dropped, draft.documentation_plain);
    Ok(Made { report: draft.report, pictures, counts })
}

/// The pages that are told: those chosen, else every foreground page with a BPMN element, else every foreground page. A page that could not be read holds too many of them.
pub(super) fn told_pages(doc: &Document, options: &Options, pages: &[Tried<'_>]) -> Result<HashSet<u32>, Problem> {
    let foreground = || pages.iter().filter(|(page, _)| !page.background);
    match &options.pages {
        Some(Pages::These(ids)) => {
            if let Some(gone) = ids.iter().find(|id| doc.pages.iter().all(|page| page.id != **id)) {
                return Err(Problem::bad(format!("There is no page {gone}.")));
            }
            return Ok(ids.iter().copied().collect());
        }
        Some(Pages::All) => {}
        None => {
            let of_process = foreground().filter(|(_, read)| read.as_ref().map_or(true, PageRead::is_bpmn));
            let of_process: HashSet<u32> = of_process.map(|(page, _)| page.id).collect();
            if !of_process.is_empty() {
                return Ok(of_process);
            }
        }
    }
    Ok(foreground().map(|(page, _)| page.id).collect())
}

/// The title of a report: the one chosen, else the document's, else the drawing's name.
pub(super) fn title_of(doc: &Document, path: Option<&Path>, options: &Options) -> String {
    let of_document = given(Some(&*doc.title)).filter(|title| title != UNTITLED);
    let first_page = doc.numbered_pages().next().map_or("", |page| page.name.as_ref());
    given(options.title.as_deref()).or(of_document).unwrap_or_else(|| default_title(path, doc, first_page))
}

/// The line under the title: the one chosen, else the document's subject; empty for none.
pub(super) fn subtitle_of(doc: &Document, options: &Options) -> String {
    given(options.subtitle.as_deref().or(doc.props.subject.as_deref())).unwrap_or_default()
}

/// `text` without the white space at its ends, and nothing when that is all it holds.
fn given(text: Option<&str>) -> Option<String> {
    text.map(str::trim).filter(|text| !text.is_empty()).map(str::to_owned)
}

/// The title, the line under it, the author, and whether there is a table of contents. No date stands here, nor anywhere in the report.
fn head(doc: &Document, path: Option<&Path>, options: &Options, words: &Words, draft: &mut Draft) {
    let report = &mut draft.report;
    report.title = title_of(doc, path, options);
    report.subtitle = subtitle_of(doc, options);
    report.lang = stated_language(doc).map(|tag| tag.to_string());
    report.contents_title = words.of(Label::Contents).to_owned();
    report.without_contents = !options.settled().contents;
    report.facts = given(doc.props.creator.as_deref()).map(|author| (words.of(Label::Author).to_owned(), author)).into_iter().collect();
}
