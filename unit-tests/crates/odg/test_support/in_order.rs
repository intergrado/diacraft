//! A value written out in lines that two equal values share: its `Debug` text, with the entries of each map and set in the order of their text and not of their hashes.

use std::fmt::Debug;

/// A line of the text, and how far it is set in, which is counted once: a list of the edits of a large drawing has millions of lines, each inside a dozen others.
#[derive(Clone, Copy)]
struct Line<'t> {
    depth: usize,
    text: &'t str,
}

/// The lines of the pretty `Debug` text of `value`, each map and set in it put in order.
pub(crate) fn in_order(value: &dyn Debug) -> Vec<String> {
    let text = format!("{value:#?}");
    let lines: Vec<Line<'_>> = text.lines().map(|line| Line { depth: line.len() - line.trim_start().len(), text: line }).collect();
    let mut out = Vec::with_capacity(lines.len());
    put(&lines, &mut out);
    out
}

/// Whether a line opens a map or a set: a brace with no name before it.
fn opens_a_map(line: Line<'_>) -> bool {
    line.text.ends_with(": {") || line.text.trim_start() == "{"
}

/// Puts `lines`, those of one depth with what each opens, into `out`.
fn put(lines: &[Line<'_>], out: &mut Vec<String>) {
    let mut at = 0;
    while let Some(line) = lines.get(at) {
        out.push(line.text.to_owned());
        at += 1;
        let inside = lines[at..].iter().take_while(|l| l.depth > line.depth).count();
        let body = &lines[at..at + inside];
        if inside > 0 && opens_a_map(*line) {
            let mut entries: Vec<Vec<String>> = entries(body)
                .into_iter()
                .map(|entry| {
                    let mut one = Vec::with_capacity(entry.len());
                    put(entry, &mut one);
                    one
                })
                .collect();
            entries.sort();
            out.extend(entries.into_iter().flatten());
        } else {
            put(body, out);
        }
        at += inside;
    }
}

/// The entries of a map or a set, by the lines of its body: each begins at a line of the body's own depth that closes nothing (a key or a value of several lines closes at that depth too).
fn entries<'a, 'l>(body: &'a [Line<'l>]) -> Vec<&'a [Line<'l>]> {
    let own = body.first().map_or(0, |line| line.depth);
    let begins = |line: &Line<'_>| line.depth == own && !line.text.trim_start().starts_with([')', ']', '}']);
    let starts: Vec<usize> = (0..body.len()).filter(|at| begins(&body[*at])).collect();
    let ends = starts.iter().skip(1).copied().chain([body.len()]);
    starts.iter().copied().zip(ends).map(|(from, to)| &body[from..to]).collect()
}
