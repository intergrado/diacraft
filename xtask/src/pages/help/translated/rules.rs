//! What a catalog of one topic says wrong: a row that the program would leave out, a translation that it would skip, and a title or a description of a width that a
//! result of a search does not show whole.

use diacraft_help::catalog::{Catalog, Segment, segments, translate};
use diacraft_help::{Problem, Topic};

use super::pieces::{self, Row};
use crate::code::i18n::width::{DESCRIPTION_WIDTHS, TITLE_WIDTH, width_units};
use crate::pages::help::site::SUFFIX;

/// The problems of the catalog `text` of `topic`, each with the line of the catalog it is on, in the order of the lines.
pub fn problems(topic: &Topic, text: &str) -> Vec<(usize, String)> {
    let (catalog, unread) = Catalog::parse(text, false);
    let mut out: Vec<(usize, String)> = unread.iter().map(|problem| (problem.line, words(problem))).collect();
    let rows = pieces::rows(text);
    skipped(topic, &catalog, &rows, &mut out);
    widths(topic, &rows, &mut out);
    out.sort();
    out
}

/// The translations that `translate` skips, each at the line of its row.
fn skipped(topic: &Topic, catalog: &Catalog, rows: &[Row], out: &mut Vec<(usize, String)>) {
    let done = translate(topic, catalog);
    if done.skipped.is_empty() {
        return;
    }
    let all = segments(topic);
    for (label, problem) in &done.skipped {
        let row = all
            .iter()
            .filter(|segment| segment.line == problem.line && label_of(segment) == *label)
            .find_map(|segment| rows.iter().find(|row| row.context == segment.context && row.english == segment.source));
        out.push((row.map_or(0, |row| row.line), format!("the translation is skipped, so the piece stays English: {}", words(problem))));
    }
}

/// The page's title and description, when the catalog has a translation of them: a result of a search shows them whole or cuts them.
fn widths(topic: &Topic, rows: &[Row], out: &mut Vec<(usize, String)>) {
    let header = &topic.header;
    if !header.site.publish {
        return;
    }
    let (context, english) = header.site.seo_title.as_ref().map_or(("title", header.title.as_str()), |title| ("seo_title", title.as_str()));
    let row_of = |context: &str, english: &str| rows.iter().find(|row| row.context == context && row.english == english);
    if let Some(row) = row_of(context, english) {
        let units = width_units(&format!("{}{SUFFIX}", row.translation));
        if units > TITLE_WIDTH {
            out.push((row.line, format!("the title is {units} width units wide with `{SUFFIX}`, over {TITLE_WIDTH}")));
        }
    }
    let (least, most) = DESCRIPTION_WIDTHS;
    if let Some(row) = header.site.description.as_ref().and_then(|description| row_of("description", description)) {
        let units = width_units(&row.translation);
        if !(least..=most).contains(&units) {
            out.push((row.line, format!("the description is {units} width units wide, not {least} to {most}")));
        }
    }
}

/// The words of a problem.
fn words(problem: &Problem) -> String {
    if problem.detail.is_empty() { problem.code.words().to_owned() } else { format!("{} (`{}`)", problem.code.words(), problem.detail) }
}

/// The name that `translate` gives a skipped segment.
fn label_of(segment: &Segment) -> String {
    format!("{}: {}", segment.context, segment.source.chars().take(60).collect::<String>())
}
