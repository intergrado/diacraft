//! Kani harness of the mark that DiaCraft's own copy wrote before a bulleted paragraph, with the numbers any program may write there.

use super::*;

/// The three words of the mark with **every** number and with none: a mark of the table is 0 to 7, a share is above 0 and at most 1,000 percent, a size above 0 and at most 7,200 points, and a
/// number that is not above 0 sets no size.
#[kani::proof]
#[kani::unwind(18)]
fn a_mark_of_any_numbers_is_one_of_the_table_with_a_size_inside_the_limits() {
    let number: Option<i64> = kani::any();
    let above_none = number.is_some_and(|n| n > 0);
    let mut mark = std::mem::ManuallyDrop::new(OwnMark::default());
    mark.word("diacraftbullet", number);
    assert!(mark.bullet <= 7 && (mark.bullet > 0) == above_none);
    mark.word("diacraftpercent", number);
    let share = mark.size;
    match share {
        Some(BulletSize::Percent(percent)) => {
            assert!(above_none && percent >= 1.0 && percent <= 1_000.0);
        }
        Some(BulletSize::Points(_)) => {
            assert!(false, "a share is no size in points");
        }
        None => {
            assert!(!above_none);
        }
    }
    mark.word("diacraftpoints", number);
    match mark.size {
        Some(BulletSize::Points(points)) => {
            assert!(above_none && points >= 1.0 && points <= 7_200.0);
        }
        Some(BulletSize::Percent(_)) => {
            assert!(false, "a size in points is no share");
        }
        None => {
            assert!(!above_none);
        }
    }
    kani::cover!((number == Some(i64::MAX)) & (mark.bullet == 7), "the most a number is");
    kani::cover!(number == Some(3), "a mark of the table");
}
