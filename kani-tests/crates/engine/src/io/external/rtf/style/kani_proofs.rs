//! Kani harnesses of the numbers of rich text that another program wrote: whatever number a control word has, the size, the indents, the spaces and the line spacing that come of it are inside what
//! the Text dialog takes, or there are none.

use super::*;

/// [`half_of`] of every number that [`Style::word`] keeps: the size in points, half the number and at most 1,000.
#[kani::proof]
fn a_size_is_half_its_half_points_and_at_most_1000_points() {
    let half: i64 = kani::any();
    kani::assume(half >= 1 && half <= MAX_HALF_POINTS);
    let points = half_of(half);
    assert!(points >= 0.5 && points <= 1_000.0);
    assert!(points + points == half as f64);
}

/// [`inches`], for **every** number: none for 0, else a finite indent on the number's own side of 0, at most 100 inches.
#[kani::proof]
fn an_indent_of_any_number_is_at_most_100_inches_on_its_own_side() {
    let twips: i64 = kani::any();
    let got = inches(twips);
    assert!(got.is_none() == (twips == 0));
    if let Some(inches) = got {
        assert!(inches >= -MAX_INCHES && inches <= MAX_INCHES);
        assert!((inches > 0.0) == (twips > 0) && inches != 0.0);
    }
    assert!(twips != 1_440 || got == Some(1.0));
    kani::cover!((got == Some(-MAX_INCHES)) & (twips == i64::MIN), "the least number there is");
}

/// [`space`], for **every** number: none for 0 and below, else a finite height above 0, at most 7,200 points.
#[kani::proof]
fn a_space_of_any_number_is_at_most_7200_points_and_none_below_1() {
    let twips: i64 = kani::any();
    let got = space(twips);
    assert!(got.is_none() == (twips <= 0));
    if let Some(points) = got {
        assert!(points > 0.0 && points <= MAX_SPACE_POINTS);
    }
    assert!(twips != 20 || got == Some(1.0));
    kani::cover!((got == Some(MAX_SPACE_POINTS)) & (twips == i64::MAX), "the most a number is");
}

/// [`line_of`], for **every** number: a height, of the number's size whatever its sign, is above 0 and at most 7,200 points; a multiple is above 0, at most 1,000 percent and not that of one
/// line; and there is none for 0, for one line and for a multiple below 0.
#[kani::proof]
fn a_line_spacing_of_any_number_is_inside_what_the_dialog_takes() {
    let (line, multiple): (i64, bool) = (kani::any(), kani::any());
    let got = line_of(line, multiple);
    match got {
        Some(LineSpacing::Points(points)) => {
            assert!(!multiple && line != 0 && points > 0.0 && points <= MAX_SPACE_POINTS);
        }
        Some(LineSpacing::Percent(percent)) => {
            assert!(multiple && line > 0 && percent > 0.0 && percent <= MAX_PERCENT);
            assert!(line != 240);
        }
        None => {
            assert!(line == 0 || (multiple && line <= 240));
        }
    }
    assert!(multiple || line != -240 || got == Some(LineSpacing::Points(12.0)));
    kani::cover!((line == i64::MIN) & got.is_some(), "the least number there is, as a height");
    kani::cover!(multiple & (line == 480) & (got == Some(LineSpacing::Percent(240.0))), "two lines");
    kani::cover!(multiple & (line == 239) & got.is_some(), "a hair under one line");
}

/// `\fs` and `\cf` with **every** number and with none: a size is kept as 1 to 2,000 half points, and a place in the color table is the number itself, 0 where there is none and no place for a
/// number below 0.
#[kani::proof]
#[kani::unwind(14)]
fn a_size_and_a_color_of_any_number_are_kept_only_inside_their_range() {
    let number: Option<i64> = kani::any();
    let mut style = Style::default();
    style.word("fs", number);
    style.word("cf", number);
    let (size, color) = (style.letters.half_points, style.letters.color);
    assert!(size.is_some() == number.is_some_and(|n| n > 0));
    assert!(size.is_none_or(|half| half >= 1 && half <= MAX_HALF_POINTS));
    assert!(color.is_some() == number.is_none_or(|n| n >= 0));
    assert!(color.is_none_or(|at| usize::try_from(number.unwrap_or(0)) == Ok(at)));
    kani::cover!((size == Some(MAX_HALF_POINTS)) & (number == Some(i64::MAX)), "the most a number is");
    kani::cover!(number.is_none(), "a word with no number");
}

/// The words of an indent and of a space with **every** number and with none, in a line that reads either way: what the paragraph's format says of them is inside what the Text dialog takes, and the
/// indent goes to the side the line starts from.
#[kani::proof]
#[kani::unwind(14)]
fn a_paragraph_of_any_numbers_has_indents_and_spaces_inside_what_the_dialog_takes() {
    let (left, before): (Option<i64>, Option<i64>) = (kani::any(), kani::any());
    let rtl: bool = kani::any();
    let mut style = Style::default();
    style.word(if rtl { "rtlpar" } else { "ltrpar" }, None);
    style.word("li", left);
    style.word("sb", before);
    let format = std::mem::ManuallyDrop::new(style.paragraph_format());
    let (own, other) = if rtl { (format.ind_right, format.ind_left) } else { (format.ind_left, format.ind_right) };
    assert!(own.is_none_or(|inches| inches.is_finite() && inches.abs() <= MAX_INCHES));
    assert!(own.is_some() == left.is_some_and(|n| n != 0));
    assert!(other.is_none() && format.ind_first.is_none() && format.space_after.is_none());
    assert!(format.space_before.is_none_or(|points| points > 0.0 && points <= MAX_SPACE_POINTS));
    kani::cover!(rtl & own.is_some(), "the end of a right-to-left line");
}
