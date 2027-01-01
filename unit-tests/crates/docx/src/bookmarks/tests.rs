use diacraft_report::{Run, TextKind};

use super::*;

/// A report of one listed heading for each of `anchors`.
fn headed(anchors: &[Anchor]) -> Report {
    let mut report = Report::default();
    for anchor in anchors {
        let kind = TextKind::Heading { level: 1, anchor: Some(anchor.clone()), listed: true };
        report.push(Block::Text { kind, runs: vec![Run::plain("A heading")] }).unwrap();
    }
    report
}

fn of(report: &Report) -> Bookmarks {
    Bookmarks::of(report, &Outline::of(report))
}

#[test]
fn a_name_has_letters_digits_and_underscores_a_letter_first() {
    assert_eq!(word_name("r-3-17"), "r_3_17");
    assert_eq!(word_name("1-x"), "a1_x");
    assert_eq!(word_name(&"x".repeat(60)), "x".repeat(40));
}

#[test]
fn anchors_that_give_one_name_get_numbers_within_the_length() {
    let long = "x".repeat(50);
    let anchors = [Anchor::new(&long, &[1]), Anchor::new(&long, &[2]), Anchor::new(&long, &[3])];
    let bookmarks = of(&headed(&anchors));
    let names: HashSet<&str> = anchors.iter().filter_map(|anchor| bookmarks.name(anchor)).collect();
    assert_eq!(names.len(), 3, "{names:?}");
    assert!(names.iter().all(|name| name.len() <= MAX_NAME), "{names:?}");
}

#[test]
fn one_anchor_has_one_name_and_an_anchor_no_heading_has_has_none() {
    let anchor = Anchor::new("r", &[1]);
    let bookmarks = of(&headed(&[anchor.clone(), anchor.clone()]));
    assert_eq!(bookmarks.name(&anchor), Some("r_1"));
    assert_eq!(bookmarks.name(&Anchor::new("r", &[2])), None);
}
