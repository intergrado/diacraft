//! The numbers as the status bar shows them: lengths and angles, cut to the places it has room for.

/// A length as the status bar shows it: up to three decimal places, rounded half away from zero, with
/// the trailing zeros dropped. The pane rounds its numbers to four places, so the value is taken from that rounding before the three
/// places (0.875 in is 22.225 mm, which reads as 22.225 mm and not as 22.224 from the binary value below it).
pub(super) fn three_decimal(value: f64) -> String {
    if !value.is_finite() {
        return "0".to_owned();
    }
    let ten_thousandths = (value * 10_000.0).round();
    let negative = ten_thousandths < 0.0;
    let magnitude = ten_thousandths.abs();
    // A number too big for `i64` is shown as its largest rather than wrapping (a hostile file's coordinate).
    let scaled = if magnitude >= 9.0e15 { i64::MAX - 5 } else { magnitude as i64 };
    let thousandths = scaled.saturating_add(5) / 10;
    let mut fraction = String::new();
    let rest = thousandths % 1000;
    if rest != 0 {
        fraction = format!(".{rest:03}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let text = format!("{}{fraction}", thousandths / 1000);
    if negative && thousandths > 0 { format!("-{text}") } else { text }
}

/// An angle as the status bar shows it: up to two decimal places, rounded half away from zero, with the trailing zeros dropped, and "deg".
pub(super) fn angle_text(degrees: f64) -> String {
    if !degrees.is_finite() {
        return format!("{degrees:.0} deg");
    }
    let hundredths = (degrees * 100.0).round();
    if !hundredths.is_finite() {
        return format!("{degrees:.0} deg");
    }
    let negative = hundredths < 0.0;
    let magnitude = hundredths.abs();
    let scaled = if magnitude >= 9.0e16 { i64::MAX - 5 } else { magnitude as i64 };
    let mut fraction = String::new();
    let rest = scaled % 100;
    if rest != 0 {
        fraction = format!(".{rest:02}");
        while fraction.ends_with('0') {
            fraction.pop();
        }
    }
    let text = format!("{}{fraction}", scaled / 100);
    if negative && scaled > 0 { format!("-{text} deg") } else { format!("{text} deg") }
}
