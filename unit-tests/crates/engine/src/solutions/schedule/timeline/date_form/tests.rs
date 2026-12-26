use super::*;

#[test]
fn a_form_is_known_by_its_picture_and_by_nothing_else() {
    let forms: Vec<DateForm> = DateForm::every().collect();
    assert_eq!(forms.len(), 18, "that of a drop and the seventeen of Shape Data");
    assert_eq!(forms.first(), Some(&DateForm::default()));
    for form in &forms {
        assert_eq!(DateForm::of_picture(form.picture()), Some(*form));
    }
    for other in ["", "yyyy", "{{yyyy-MM-dd}}", "YYYY-MM-DD", " yyyy-MM-dd"] {
        assert_eq!(DateForm::of_picture(other), None, "{other:?}");
    }
}

#[test]
fn a_date_is_shown_in_its_form() {
    let date = Date::constant(2026, 11, 28);
    let shown = |picture: &str| DateForm::of_picture(picture).unwrap().words(date);
    assert_eq!(DateForm::default().words(date), "28 Nov 2026");
    assert_eq!(shown("yyyy-MM-dd"), "2026-11-28");
    assert_eq!(shown("dddd, MMMM d, yyyy"), "Saturday, November 28, 2026");
    assert_eq!(shown("HH:mm"), "00:00");
}

/// The form of a drop is written as the pictures of Shape Data are, and shows what they would.
#[test]
fn the_form_of_a_drop_is_a_picture_too() {
    for date in [Date::constant(2026, 11, 28), Date::constant(2027, 1, 4)] {
        let shown = field_text(&Value::date(dates::serial(date)), "{{d MMM yyyy}}", None);
        assert_eq!(shown, Some(DateForm::default().words(date)));
    }
}
