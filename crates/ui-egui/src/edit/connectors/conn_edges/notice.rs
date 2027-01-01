//! The words of the status bar for what a doubling or a halving did. Each sentence is one text with its places and its counts, and each of the two has sentences of its
//! own: in most languages "doubled" and "halved" change more than one word.

use diacraft_i18n::{filled, reason, tl, tn};
use serde_json::Value;

use super::Act;

/// The words of the status bar for what a call did: "Connection points doubled on 1 edge of shape 3 (1 to 3)", the points of the shape in all when it was several edges, and a
/// shape the engine left as it was. The numbers are joined by a word ("1 to 3"), as the notice has always said them, where an arrow could be; the window's faces draw
/// U+2192, so the word is the notice's own wording and not a gap in the faces.
pub(super) fn notice_of(act: Act, answer: &Value) -> String {
    let shapes = answer["shapes"].as_array().map_or(&[][..], Vec::as_slice);
    let changed: Vec<&Value> = shapes.iter().filter(|s| length(&s["edges"]) > 0).collect();
    let mut text = match changed.as_slice() {
        [] => nothing_done(act).to_owned(),
        [only] => on_one_shape(act, only),
        many => on_shapes(act, many),
    };
    // What the engine left as it was: a shape that could not be changed, in its words, and the edges that had no room under the minimum distance.
    add_left(&mut text, shapes);
    add_no_room(&mut text, shapes);
    text
}

fn length(list: &Value) -> usize {
    list.as_array().map_or(0, Vec::len)
}

fn counted(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}

fn nothing_done(act: Act) -> &'static str {
    match act {
        Act::Double => tl!("No connection points were doubled"),
        Act::Halve => tl!("No connection points were halved"),
    }
}

/// The sentence for the one shape changed: its one edge, or how many of its edges and the points of the shape in all.
fn on_one_shape(act: Act, shape: &Value) -> String {
    let id = shape["id"].as_u64().unwrap_or(0).to_string();
    let number = |value: &Value| value.as_u64().unwrap_or(0).to_string();
    if let Some([edge]) = shape["edges"].as_array().map(Vec::as_slice) {
        let form = match act {
            // i18n: A notice. {id}: the number of the shape; {before} and {after}: how many connection points the edge had and has now.
            Act::Double => tl!("Connection points doubled on 1 edge of shape {id} ({before} to {after})"),
            // i18n: A notice. {id}: the number of the shape; {before} and {after}: how many connection points the edge had and has now.
            Act::Halve => tl!("Connection points halved on 1 edge of shape {id} ({before} to {after})"),
        };
        return filled(form, &[("id", &id), ("before", &number(&edge["before"])), ("after", &number(&edge["after"]))]);
    }
    let edges = counted(length(&shape["edges"]));
    let form = match act {
        Act::Double => tn!(
            edges,
            "Connection points doubled on {n} edge of shape {id} ({before} to {after} points in all)",
            "Connection points doubled on {n} edges of shape {id} ({before} to {after} points in all)"
        ),
        Act::Halve => tn!(
            edges,
            "Connection points halved on {n} edge of shape {id} ({before} to {after} points in all)",
            "Connection points halved on {n} edges of shape {id} ({before} to {after} points in all)"
        ),
    };
    filled(&form, &[("id", &id), ("before", &number(&shape["points_before"])), ("after", &number(&shape["points_after"]))])
}

/// The sentence for several shapes changed.
fn on_shapes(act: Act, many: &[&Value]) -> String {
    let sum = |key: &str| many.iter().map(|s| s[key].as_u64().unwrap_or(0)).sum::<u64>().to_string();
    let edges = tn!(counted(many.iter().map(|s| length(&s["edges"])).sum()), "{n} edge", "{n} edges");
    let shapes = tn!(counted(many.len()), "{n} shape", "{n} shapes");
    let form = match act {
        // i18n: A notice. {edges}: "3 edges"; {shapes}: "2 shapes"; {before} and {after}: how many connection points they had and have now.
        Act::Double => tl!("Connection points doubled on {edges} of {shapes} ({before} to {after} points in all)"),
        // i18n: A notice. {edges}: "3 edges"; {shapes}: "2 shapes"; {before} and {after}: how many connection points they had and have now.
        Act::Halve => tl!("Connection points halved on {edges} of {shapes} ({before} to {after} points in all)"),
    };
    filled(form, &[("edges", &edges), ("shapes", &shapes), ("before", &sum("points_before")), ("after", &sum("points_after"))])
}

/// Adds the first shape that was left as it was, with the engine's reason in the display language, and how many more there are.
fn add_left(text: &mut String, shapes: &[Value]) {
    let left: Vec<&str> = shapes.iter().filter_map(|s| s["skipped"].as_str()).collect();
    let Some(first) = left.first() else { return };
    text.push_str(". ");
    text.push_str(&reason(first));
    if left.len() > 1 {
        text.push(' ');
        text.push_str(&tn!(counted(left.len() - 1), "({n} more shape was left as it was)", "({n} more shapes were left as they were)"));
    }
}

/// Adds how many edges had no room under the minimum distance.
fn add_no_room(text: &mut String, shapes: &[Value]) {
    let no_room: usize = shapes.iter().map(|s| length(&s["skipped_edges"])).sum();
    if no_room > 0 {
        text.push_str(". ");
        text.push_str(&tn!(
            counted(no_room),
            "{n} edge had no room under the minimum distance (Options)",
            "{n} edges had no room under the minimum distance (Options)"
        ));
    }
}
