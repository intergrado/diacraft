use super::*;

fn read(pairs: &[(&str, &str)]) -> BoxStyle {
    let mut style = BoxStyle::default();
    for (name, value) in pairs {
        style.declare(name, value);
    }
    style
}

fn px(sides: [Option<Length>; 4]) -> [Option<f64>; 4] {
    sides.map(|l| l.and_then(|l| l.px(10.0)))
}

#[test]
fn the_shorthand_sets_top_right_bottom_and_left() {
    let cases = [
        ("1px", [1.0, 1.0, 1.0, 1.0]),
        ("1px 2px", [1.0, 2.0, 1.0, 2.0]),
        ("1px 2px 3px", [1.0, 2.0, 3.0, 2.0]),
        ("1px 2px 3px 4px", [1.0, 2.0, 3.0, 4.0]),
        ("1em auto 50% 0", [10.0, 0.0, 0.0, 0.0]),
    ];
    for (value, want) in cases {
        assert_eq!(px(read(&[("MARGIN", value)]).margin), want.map(Some), "{value}");
    }
}

#[test]
fn a_shorthand_with_one_word_of_another_form_says_nothing() {
    for value in ["1px x", "1px 2px 3px 4px 5px", "", "3", "1px,2px"] {
        assert_eq!(px(read(&[("margin", value)]).margin), [None; 4], "{value}");
    }
}

#[test]
fn a_side_of_its_own_and_the_later_of_two_values_count() {
    let style = read(&[("margin", "20px"), ("margin-top", "3px")]);
    assert_eq!(px(style.margin), [3.0, 20.0, 20.0, 20.0].map(Some));
    let style = read(&[("margin-top", "3px"), ("margin", "20px")]);
    assert_eq!(px(style.margin), [20.0; 4].map(Some));
    let style = read(&[("padding-left", "4px"), ("padding-left", "x")]);
    assert_eq!(px(style.padding), [None, None, None, Some(4.0)], "a value of another form changes nothing");
}

#[test]
fn a_negative_margin_and_indent_count_and_a_negative_padding_does_not() {
    let style = read(&[("margin-left", "-5px"), ("text-indent", "-4px"), ("padding", "-1px"), ("padding-top", "-2px")]);
    assert_eq!(px(style.margin)[3], Some(-5.0));
    assert_eq!(style.indent.and_then(|l| l.px(10.0)), Some(-4.0));
    assert_eq!(px(style.padding), [None; 4]);
}

#[test]
fn line_height_is_normal_a_number_or_a_length_and_never_negative() {
    let line = |value| read(&[("line-height", value)]).line;
    assert_eq!(line("normal"), Some(LineValue::Normal));
    assert_eq!(line("1.5"), Some(LineValue::Number(1.5)));
    assert_eq!(line("0"), Some(LineValue::Number(0.0)));
    assert_eq!(line("20px"), Some(LineValue::Length(Length { value: 20.0, unit: Unit::Px })));
    assert_eq!(line("150%"), Some(LineValue::Length(Length { value: 150.0, unit: Unit::Percent })));
    assert_eq!(line("-2"), None);
    assert_eq!(line("big"), None);
}

#[test]
fn list_style_position_is_inside_or_outside() {
    assert_eq!(read(&[("list-style-position", "INSIDE")]).list_inside, Some(true));
    assert_eq!(read(&[("list-style-position", "outside")]).list_inside, Some(false));
    assert_eq!(read(&[("list-style-position", "middle")]).list_inside, None);
}
