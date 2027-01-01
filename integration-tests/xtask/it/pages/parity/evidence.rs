//! `cargo xtask parity --check` against docs/parity-evidence.md: each checklist row scored D or P has its evidence row under the
//! heading of its area. Every page here is made up.

use xtask::ci::Outcome;
use xtask::pages::parity::{check, render};

const ROWS: &str = "\
| Area | Feature | Priority | Status |
|---|---|---|---|
| Shapes | [Stacked stencils](ui-parity.md#stencil-gallery) | P0 | D |
| Shapes | Change shape | P1 | P |
| Shapes | Drag to a tab | P1 | M |
| Data | Shape reports | P2 | D |
| Cloud | Live sharing | P2 | M |
";

const PAGE: &str = "\
# Parity evidence

One paragraph of prose with no table.

## Shapes

2 of 3 rows are scored D or P.

| Feature | Priority | Score | Evidence |
|---|---|---|---|
| Stacked stencils | P0 | D | `window.shapes` |
| Change shape | P1 | P | Missing: the menu. |
| Drag to a tab | P1 | M | Why it is M. |

## Data

1 of 1 rows are scored D or P. More words on the same line.

### Reports

| Feature | Priority | Score | Evidence |
|---|---|---|---|
| [Shape reports](commands/data.md) | P2 | D | `report.run` |

## Reader checks

| Fixture | In the reader |
|---|---|
| One drawing | It opened. |
";

/// A checklist of `ROWS` with its summary written.
fn checklist() -> String {
    render(&format!("# Parity checklist\n\n<!-- SUMMARY -->\n\n## Rows\n\n{ROWS}")).unwrap()
}

/// The number of the first line of `text` that starts with `start`.
fn line_of(text: &str, start: &str) -> usize {
    text.lines().position(|l| l.starts_with(start)).unwrap() + 1
}

/// What `parity --check` says of the made-up checklist with `page` as its evidence page.
fn said(page: &str) -> Result<Outcome, String> {
    let dir = crate::TempDir::new("parity-evidence");
    dir.write("docs/parity-checklist.md", &checklist());
    dir.write("docs/parity-evidence.md", page);
    check(dir.path())
}

/// `PAGE` with `old` replaced by `new`, which must be there to replace.
fn changed(old: &str, new: &str) -> String {
    assert!(PAGE.contains(old), "the page has no {old:?}");
    PAGE.replacen(old, new, 1)
}

/// The error of the check of `page`, after the whole page has passed: a check that fails anything would pass no test.
fn fault(page: &str) -> String {
    assert!(matches!(said(PAGE), Ok(Outcome::Ok)), "the whole page fails: {:?}", said(PAGE));
    said(page).unwrap_err()
}

/// A scored row whose evidence is gone is named, with its line in the checklist and what is there instead.
#[test]
fn a_scored_row_with_no_evidence_row_fails_and_is_named_with_its_line() {
    for (row, evidence) in [
        ("| Shapes | Change shape | P1 | P |", "| Change shape | P1 | P | Missing: the menu. |\n"),
        ("| Shapes | Stacked stencils | P0 | D |", "| Stacked stencils | P0 | D | `window.shapes` |\n"),
    ] {
        let error = fault(&changed(evidence, ""));
        let written = if row.contains("Stacked") { "| Shapes | [Stacked stencils]" } else { row };
        let line = line_of(&checklist(), written);
        assert!(error.contains(row) && error.contains(&format!("docs/parity-checklist.md line {line}:")), "{error}");
        assert!(error.contains("no row of it under `## Shapes`"), "{error}");
    }
}

/// The evidence row must carry the checklist's score and priority.
#[test]
fn an_evidence_row_of_another_score_or_priority_fails_and_says_what_it_has() {
    for (other, has) in [("| Change shape | P1 | D |", "P1 | D"), ("| Change shape | P2 | P |", "P2 | P"), ("| Change shape | P1 | M |", "P1 | M")] {
        let page = changed("| Change shape | P1 | P |", other);
        let error = fault(&page);
        let line = line_of(&page, "| Change shape |");
        assert!(error.contains("| Shapes | Change shape | P1 | P |"), "{other}: {error}");
        assert!(error.contains(&format!("docs/parity-evidence.md line {line} has it as {has}")), "{other}: {error}");
    }
}

/// A row for a feature scored M may stay, and it must say M: a D or a P there is a score the checklist does not give.
#[test]
fn an_evidence_row_that_scores_a_missing_feature_fails() {
    let page = changed("| Drag to a tab | P1 | M |", "| Drag to a tab | P1 | D |");
    let error = fault(&page);
    assert!(error.contains("| Shapes | Drag to a tab | P1 | M |"), "{error}");
    assert!(error.contains(&format!("line {} has it as P1 | D", line_of(&page, "| Drag to a tab |"))), "{error}");
}

/// The heading is the area: a row under another area's heading is no evidence, and it is a row of no feature there.
#[test]
fn a_row_under_the_heading_of_another_area_fails_and_says_where_it_is() {
    let row = "| Change shape | P1 | P | Missing: the menu. |\n";
    let page = changed(row, "").replace("\n## Reader checks", &format!("{row}\n## Reader checks"));
    let error = fault(&page);
    let line = line_of(&page, "| Change shape |");
    assert!(error.contains(&format!("it is under `## Data` (docs/parity-evidence.md line {line})")), "{error}");
    assert!(error.contains(&format!("docs/parity-evidence.md line {line}: | Change shape | P1 | P |")), "{error}");
    assert!(error.contains("no row of that feature in the area `Data`"), "{error}");
}

/// A table line whose priority or score is not one of the letters is shown as what is there instead.
#[test]
fn a_row_with_no_readable_score_is_shown_as_what_is_there() {
    for bad in ["| Change shape | P1 | Partial | x |", "| Change shape | p1 | P | x |"] {
        let page = changed("| Change shape | P1 | P | Missing: the menu. |", bad);
        let error = fault(&page);
        assert!(error.contains(&format!("line {} is `{bad}`", line_of(&page, "| Change shape |"))), "{bad}: {error}");
    }
}

#[test]
fn an_area_with_scored_rows_and_no_heading_fails() {
    let page = changed("## Data\n", "");
    let error = fault(&page);
    assert!(error.contains("| Data | Shape reports | P2 | D |") && error.contains("has no heading `## Data`"), "{error}");
}

#[test]
fn an_evidence_row_with_no_checklist_row_fails() {
    let ghost = "| Ghost feature | P1 | D | `ghost.run` |\n";
    for (what, page, area) in [
        ("under an area", changed("\n## Data", &format!("{ghost}\n## Data")), "Shapes"),
        ("under no area", format!("{PAGE}\n## Scene import\n\n{ghost}"), "Scene import"),
    ] {
        let error = fault(&page);
        let line = line_of(&page, "| Ghost feature |");
        assert!(error.contains(&format!("docs/parity-evidence.md line {line}: | Ghost feature | P1 | D |")), "{what}: {error}");
        assert!(error.contains(&format!("no row of that feature in the area `{area}`")), "{what}: {error}");
    }
}

/// The count under each heading is made from the checklist and compared.
#[test]
fn a_wrong_count_of_scored_rows_fails() {
    for (old, new, says) in
        [("2 of 3 rows", "3 of 3 rows", "3 of 3"), ("2 of 3 rows", "2 of 4 rows", "2 of 4"), ("1 of 1 rows", "0 of 1 rows", "0 of 1")]
    {
        let page = changed(old, new);
        let error = fault(&page);
        let line = line_of(&page, new);
        assert!(error.contains(&format!("docs/parity-evidence.md line {line}:")) && error.contains(says), "{new}: {error}");
    }
}

#[test]
fn an_area_with_scored_rows_and_no_count_line_fails() {
    let error = fault(&changed("2 of 3 rows are scored D or P.\n", ""));
    assert!(error.contains("`## Shapes` lacks its line `2 of 3 rows are scored D or P`"), "{error}");
}

/// An area whose rows are all M needs no heading, and a heading it has needs no count. One it has is compared.
#[test]
fn an_area_of_missing_features_alone_needs_no_heading() {
    let page = format!("{PAGE}\n## Cloud\n\nNo row of this area is scored D or P (1 row).\n");
    assert!(matches!(said(&page), Ok(Outcome::Ok)), "{:?}", said(&page));
    let page = format!("{PAGE}\n## Cloud\n\n1 of 1 rows are scored D or P.\n");
    let error = fault(&page);
    assert!(error.contains("the checklist has 0 of 1"), "{error}");
}

/// Many faults are counted and the first twenty listed.
#[test]
fn many_faults_are_counted_and_the_message_stays_short() {
    let ghosts: String = (0..100).map(|i| format!("| Ghost {i} | P1 | D | x |\n")).collect();
    let error = fault(&changed("\n## Data", &format!("{ghosts}\n## Data")));
    assert!(error.contains("100 faults") && error.contains("and 80 more"), "{error}");
    assert!(error.contains("Ghost 19 ") && !error.contains("Ghost 20 "), "{error}");
    assert!(error.len() < 4_000, "{} bytes", error.len());
}

/// The evidence page has been committed, as the checklist has.
#[test]
fn check_fails_without_an_evidence_page() {
    let dir = crate::TempDir::new("parity-no-evidence");
    dir.write("docs/parity-checklist.md", &checklist());
    let error = check(dir.path()).unwrap_err();
    assert!(error.contains("docs/parity-evidence.md does not exist"), "{error}");
}
