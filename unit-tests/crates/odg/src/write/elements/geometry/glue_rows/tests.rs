use super::*;
use crate::write::elements::geometry::tests::with_points;
use std::sync::Arc;

/// Rows of the numbers `numbers`, each at the middle of a frame.
fn numbered(numbers: &[u32]) -> Sheet {
    let points: Vec<_> = numbers.iter().map(|_| (("1", None), ("0.5", None), (0.0, 1.0))).collect();
    let mut sheet = with_points(&points);
    let section = Arc::make_mut(&mut sheet.sections[0]);
    for (row, ix) in section.rows.iter_mut().zip(numbers) {
        Arc::make_mut(row).ix = Some(*ix);
    }
    sheet
}

/// The numbers may leave gaps, as a file's ids do; they rise, and a deleted row is not there.
#[test]
fn rows_with_a_gap_are_glue_rows_and_no_list() {
    let sheet = numbered(&[0, 1, 2, 3, 5]);
    let rows = glue_rows_of(&sheet).unwrap();
    assert_eq!(rows.iter().map(|r| r.row).collect::<Vec<_>>(), [0, 1, 2, 3, 5]);
    assert_eq!(rows[4].point, GluePoint { x: 0.5, y: 0.5, way: Some((0.0, 1.0)) });
    assert!(glue_points_of(&sheet).is_none(), "a list would number the row 5 as 4");
    assert_eq!(glue_points_of(&numbered(&[0, 1, 2])).map(|l| l.len()), Some(3));
    assert!(glue_rows_of(&numbered(&[0, 2, 1])).is_none() && glue_rows_of(&numbered(&[0, 1, 1])).is_none(), "numbers that do not rise");
    let mut deleted = numbered(&[0, 1, 2]);
    Arc::make_mut(&mut Arc::make_mut(&mut deleted.sections[0]).rows[1]).del = true;
    assert_eq!(glue_rows_of(&deleted).unwrap().iter().map(|r| r.row).collect::<Vec<_>>(), [0, 2]);
}

#[test]
fn a_row_is_found_by_its_number_and_the_rows_before_the_elements_are_all_there() {
    let rows = glue_rows_of(&numbered(&[0, 1, 2, 3, 5, 9])).unwrap();
    assert!(point_of(&rows, 5).is_some() && point_of(&rows, 9).is_some());
    assert!(point_of(&rows, 4).is_none() && point_of(&rows, 10).is_none());
    assert!(begins_with(&rows, 0) && begins_with(&rows, 4));
    assert!(!begins_with(&rows, 5) && !begins_with(&rows, 7), "the row 4 is missing");
    assert!(!begins_with(&glue_rows_of(&numbered(&[0, 1, 3])).unwrap(), 4));
}
