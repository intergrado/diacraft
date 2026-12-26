use super::{description, label};

/// The steps of the escaping in their order.
#[test]
fn a_label_has_its_codes_in_the_order_of_the_steps() {
    for (given, written) in [
        ("a\nb", "a<br>b"),
        ("#quot; #a_1;", "#35;quot; #35;a_1;"),
        ("# ; #; # a;", "# ; #; # a;"),
        ("##a;", "##35;a;"),
        ("%%% $$x$$ % $", "#37;#37;% #36;$x#36;$ % $"),
        ("direction  LR", "#100;irection  LR"),
        ("direction\u{a0}BT", "#100;irection\u{a0}BT"),
        ("directionTB direction up", "directionTB direction up"),
        ("style;", "#115;tyle;"),
        ("classDef stylet", "classDef stylet"),
        ("classDefa:direction TB", "#99;lassDefa:#100;irection TB"),
        ("#style x;", "##115;tyle x;"),
        ("#style x", "#style x"),
        ("}{", "}{"),
    ] {
        assert_eq!(label(given), written, "{given:?}");
    }
}

#[test]
fn a_description_keeps_its_lines_and_writes_a_closing_brace_as_a_code() {
    assert_eq!(description("a}\nb{ #125; }"), "a#125;\nb{ #35;125; #125;");
}
