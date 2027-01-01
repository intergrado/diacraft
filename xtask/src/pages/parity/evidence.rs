//! The evidence page held to the checklist: each row scored D or P has its evidence row under the heading of its area.

use std::collections::{BTreeMap, BTreeSet};

use super::{CHECKLIST, MOST_LISTED, Row, cells, clip, is_heading, read_row};
use crate::pages::docs_check::style::inline::clean;

pub const EVIDENCE: &str = "docs/parity-evidence.md";

/// The words after "N of M" on the line that counts an area's scored rows.
const COUNT_WORDS: &str = " rows are scored D or P";

/// What the evidence page holds, as far as the checklist can be held against it.
struct Page<'a> {
    lines: Vec<Line<'a>>,
    counts: Vec<Count<'a>>,
    /// The headings of the first and second level, which are the areas and the page's other sections.
    headings: BTreeSet<&'a str>,
}

/// A table line under a heading.
struct Line<'a> {
    number: usize,
    heading: &'a str,
    /// The first cell without its link markup.
    name: String,
    text: &'a str,
    /// The priority and the value, when the second and third cells are a priority and a score: an evidence row.
    score: Option<(u8, f64)>,
}

/// "N of M rows are scored D or P" under a heading.
struct Count<'a> {
    number: usize,
    heading: &'a str,
    scored: usize,
    of: usize,
}

/// A checklist row, its name without its link markup.
struct Wanted<'a> {
    number: usize,
    area: &'a str,
    name: String,
    priority: u8,
    value: f64,
}

/// Fails when `text`, the evidence page, does not agree with `rows`, the checklist's rows with their line numbers: a row scored
/// D or P with no evidence row of the same feature, priority and score under the heading of its area, an evidence row of
/// another priority or score, one that no checklist row has, and a count of scored rows that the checklist does not give.
pub(super) fn check(rows: &[(usize, Row)], text: &str) -> Result<(), String> {
    let page = read(text);
    let wanted: Vec<Wanted> = rows
        .iter()
        .map(|(number, (area, feature, priority, value))| Wanted { number: *number, area, name: clean(feature), priority: *priority, value: *value })
        .collect();
    let mut faults = Vec::new();
    rows_without_evidence(&wanted, &page, &mut faults);
    evidence_without_rows(&wanted, &page, &mut faults);
    wrong_counts(&wanted, &page, &mut faults);
    if faults.is_empty() {
        return Ok(());
    }
    let more = faults.len().saturating_sub(MOST_LISTED);
    Err(format!(
        "{EVIDENCE} does not agree with {CHECKLIST} ({} faults):\n  {}{}",
        faults.len(),
        faults.iter().take(MOST_LISTED).cloned().collect::<Vec<_>>().join("\n  "),
        if more > 0 { format!("\n  and {more} more") } else { String::new() }
    ))
}

fn read(text: &str) -> Page<'_> {
    let mut page = Page { lines: Vec::new(), counts: Vec::new(), headings: BTreeSet::new() };
    let mut heading = "";
    for (i, line) in text.lines().enumerate() {
        let number = i + 1;
        if is_heading(line) {
            heading = line.trim().trim_start_matches('#').trim();
            page.headings.insert(heading);
        } else if let Some((scored, of)) = count_of(line) {
            page.counts.push(Count { number, heading, scored, of });
        } else if line.contains('|')
            && let [name, priority, score, ..] = cells(line)[..]
        {
            let score = read_row(&[heading, name, priority, score]).map(|(_, _, priority, value)| (priority, value));
            page.lines.push(Line { number, heading, name: clean(name), text: line.trim(), score });
        }
    }
    page
}

/// The two numbers of a line that starts with "N of M rows are scored D or P".
fn count_of(line: &str) -> Option<(usize, usize)> {
    let (scored, rest) = line.trim_start().split_once(" of ")?;
    let (of, _) = rest.split_once(COUNT_WORDS)?;
    Some((scored.parse().ok()?, of.parse().ok()?))
}

/// The checklist's side: a row that needs evidence and has none, and evidence that scores a row otherwise. A row scored M needs
/// none, and what it has must still say M.
fn rows_without_evidence(wanted: &[Wanted], page: &Page, faults: &mut Vec<String>) {
    for row in wanted {
        let own: Vec<(usize, u8, f64)> = page
            .lines
            .iter()
            .filter(|l| l.heading == row.area && l.name == row.name)
            .filter_map(|l| l.score.map(|(priority, value)| (l.number, priority, value)))
            .collect();
        let named = format!("{CHECKLIST} line {}: | {} | {} | P{} | {} |", row.number, row.area, row.name, row.priority, letter(row.value));
        if own.is_empty() && row.value > 0.0 {
            faults.push(format!("{named}: {}", instead(row, page)));
        }
        for (number, priority, value) in own {
            if priority != row.priority || value != row.value {
                faults.push(format!("{named}: {EVIDENCE} line {number} has it as P{priority} | {}", letter(value)));
            }
        }
    }
}

/// What the evidence page holds in the place of the missing evidence row of `row`.
fn instead(row: &Wanted, page: &Page) -> String {
    let area = row.area;
    let named = || page.lines.iter().filter(|l| l.name == row.name);
    if let Some(line) = named().find(|l| l.heading == area) {
        format!("{EVIDENCE} line {} is `{}`, with no priority and score in its second and third cells", line.number, clip(line.text))
    } else if !page.headings.contains(area) {
        format!("{EVIDENCE} has no heading `## {area}`")
    } else if let Some(line) = named().find(|l| l.score.is_some()) {
        format!("it is under `## {}` ({EVIDENCE} line {})", line.heading, line.number)
    } else {
        format!("{EVIDENCE} has no row of it under `## {area}`")
    }
}

/// The evidence page's side: a row of a feature that the area of its heading does not have.
fn evidence_without_rows(wanted: &[Wanted], page: &Page, faults: &mut Vec<String>) {
    let known: BTreeSet<(&str, &str)> = wanted.iter().map(|w| (w.area, w.name.as_str())).collect();
    for line in &page.lines {
        if line.score.is_some() && !known.contains(&(line.heading, line.name.as_str())) {
            faults.push(format!(
                "{EVIDENCE} line {}: {}: {CHECKLIST} has no row of that feature in the area `{}`",
                line.number,
                clip(line.text),
                line.heading
            ));
        }
    }
}

/// Each count of the page against the checklist, and an area with scored rows against its count.
fn wrong_counts(wanted: &[Wanted], page: &Page, faults: &mut Vec<String>) {
    let mut areas: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
    for row in wanted {
        let (scored, of) = areas.entry(row.area).or_default();
        *scored += usize::from(row.value > 0.0);
        *of += 1;
    }
    for count in &page.counts {
        let (scored, of) = areas.get(count.heading).copied().unwrap_or_default();
        if (count.scored, count.of) != (scored, of) {
            faults.push(format!(
                "{EVIDENCE} line {}: `## {}` says {} of {}{COUNT_WORDS}, the checklist has {scored} of {of}",
                count.number, count.heading, count.scored, count.of
            ));
        }
    }
    for (area, (scored, of)) in areas {
        if scored > 0 && !page.counts.iter().any(|c| c.heading == area) {
            faults.push(format!("{EVIDENCE}: `## {area}` lacks its line `{scored} of {of}{COUNT_WORDS}`"));
        }
    }
}

/// The status letter of a value.
fn letter(value: f64) -> char {
    if value >= 1.0 {
        'D'
    } else if value > 0.0 {
        'P'
    } else {
        'M'
    }
}
