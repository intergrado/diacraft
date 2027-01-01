//! The thirteen pairs hold the numbers, each row sets both ends in one command, and a caption joins the names of its two ends.

use super::*;
use crate::ribbon::lines::line_ends::NAMES;

/// The place, begin and end of each choice, as the table lists them.
const WANT: [(u8, u8); 13] = [(0, 0), (0, 3), (3, 0), (3, 3), (0, 4), (4, 0), (4, 4), (0, 13), (13, 0), (13, 13), (10, 4), (10, 10), (22, 4)];

fn caption(begin: u8, end: u8) -> String {
    let begin = if begin == 0 { "No begin".to_owned() } else { format!("{} begin", NAMES[usize::from(begin)]) };
    let end = if end == 0 { "no end".to_owned() } else { format!("{} end", NAMES[usize::from(end)]) };
    format!("{begin}, {end}")
}

#[test]
fn the_thirteen_rows_set_both_ends_in_one_format_shape_by_the_numbers_of_the_table() {
    assert_eq!((ITEMS.len(), ROWS), (13, 13));
    for (n, (row, (begin, end))) in ITEMS.iter().zip(WANT).enumerate() {
        assert_eq!(row.id, format!("ArrowPair{}", n + 1));
        assert_eq!(row.command, Some("format.shape"));
        assert_eq!(row.args, format!("{{\"begin_arrow\":{begin},\"end_arrow\":{end}}}"), "{}", row.id);
        assert_eq!(row.sample, Sample::Ends { begin, end }, "{}", row.id);
        assert_eq!(row.label, caption(begin, end), "{} joins the names of its two ends", row.id);
    }
}
