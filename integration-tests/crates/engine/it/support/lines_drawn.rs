//! The lines of words that a page draws.

use diacraft_engine::Session;
use serde_json::json;

use super::odg_build::Dir;
use crate::run;

/// The words of a line, with the blanks at its ends left out, and how far down the page it stands.
pub(crate) type Line = (f64, String);

/// The lines of the page that is shown, from the top: the words of runs that stand on one height are one line.
pub(crate) fn lines_drawn(s: &mut Session, dir: &Dir) -> Vec<Line> {
    run(s, "file.export", json!({ "path": dir.path("lines.svg") }));
    let svg = String::from_utf8(dir.read("lines.svg")).unwrap();
    let mut lines: Vec<Line> = Vec::new();
    for element in svg.split("<text ").skip(1) {
        let (tag, after) = element.split_once('>').expect("the element's tag is closed");
        let words = after.split('<').next().unwrap_or_default();
        let height = height_of(tag);
        match lines.iter_mut().find(|(at, _)| (at - height).abs() < 0.5) {
            Some((_, line)) => line.push_str(words),
            None => lines.push((height, words.to_owned())),
        }
    }
    lines.sort_by(|a, b| a.0.total_cmp(&b.0));
    lines.into_iter().map(|(at, words)| (at, words.trim().to_owned())).filter(|(_, words)| !words.is_empty()).collect()
}

/// The height of the first letter of a `text` element that is not turned.
fn height_of(tag: &str) -> f64 {
    let said = |name: &str, end: char| tag.split_once(&format!("{name}\"")).and_then(|(_, after)| after.split(end).next()).unwrap_or_default();
    let number = |text: Option<&str>| text.and_then(|text| text.parse::<f64>().ok()).unwrap_or_default();
    let shift = said("transform=", ')').rsplit([' ', ',']).next();
    number(shift) + number(said(" y=", '"').split(' ').next())
}

/// The lines `made` are the lines `want`: the same words, each at its height.
#[track_caller]
pub(crate) fn same_lines(made: &[Line], want: &[Line], what: &str) {
    let same = made.len() == want.len() && made.iter().zip(want).all(|(a, b)| a.1 == b.1 && (a.0 - b.0).abs() < 0.2);
    assert!(same, "{what}: {made:?} for {want:?}");
}
