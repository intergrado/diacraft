use diacraft_doc::{RawAttrs, RawElement};

use super::{count_of, stated, stated_in};

#[test]
fn a_count_that_is_no_whole_number_of_one_or_more_is_one() {
    for text in [None, Some(""), Some("0"), Some("-2"), Some("2.5"), Some("many")] {
        assert_eq!(count_of(text), 1, "{text:?}");
    }
    assert_eq!(count_of(Some(" 3 ")), 3);
}

#[test]
fn a_count_too_long_to_hold_is_the_largest() {
    assert_eq!(count_of(Some("99999999999999999999999999")), u64::MAX);
}

#[test]
fn a_count_is_a_whole_number_of_one_or_more_with_white_space_or_none_round_it() {
    let texts = [
        (None, 1),
        (Some("3"), 3),
        (Some(" 3\n"), 3),
        (Some("003"), 3),
        (Some("0"), 1),
        (Some(""), 1),
        (Some(" "), 1),
        (Some("+3"), 1),
        (Some("-3"), 1),
        (Some("3.0"), 1),
        (Some("1 2"), 1),
    ];
    for (text, count) in texts {
        assert_eq!((count_of(text), stated(text)), (count, count as u32), "{text:?}");
    }
    assert_eq!((count_of(Some("4294967297")), stated(Some("4294967297"))), (4_294_967_297, u32::MAX));
    assert_eq!((count_of(Some("99999999999999999999")), stated(Some("99999999999999999999"))), (u64::MAX, u32::MAX));
}

#[test]
fn an_element_counts_by_its_attribute_under_any_prefix_and_not_by_a_declaration() {
    let element =
        |attrs: &[(&str, &str)]| RawElement { name: "t:table-cell".into(), attrs: RawAttrs::from_pairs(attrs.iter().copied()), children: Vec::new() };
    let local = "number-columns-repeated";
    assert_eq!(stated_in(&element(&[]), local), 1);
    assert_eq!(stated_in(&element(&[("t:number-rows-repeated", "4"), ("t:number-columns-repeated", " 3 ")]), local), 3);
    assert_eq!(stated_in(&element(&[("xmlns:number-columns-repeated", "4"), ("table:number-columns-repeated", "3")]), local), 3);
}
