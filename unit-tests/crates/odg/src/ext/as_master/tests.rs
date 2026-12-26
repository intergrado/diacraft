use proptest::prelude::*;

use super::*;

const STAMP: Fp = Fp(0x0123_4567_89ab_cdef);

fn item(size: (f64, f64), sections: Vec<SectionWay>) -> AsMaster {
    AsMaster { stamp: STAMP, size, sections }
}

fn own(text: &str) -> ValueWay {
    ValueWay::Own(text.to_owned())
}

/// The tokens of an item of the size of V172.
fn tokens(value: &str) -> String {
    format!("1 m.0123456789abcdef z=1,0.75{value}")
}

#[test]
fn an_item_is_written_as_the_vectors_have_it_and_read_back() {
    let cases = [
        (vec![SectionWay::Copy(Some(0), vec![])], " c.0"),
        (vec![SectionWay::Inherits(Some(0))], " i.0"),
        (vec![SectionWay::Copy(Some(0), vec![ValueWay::Masters, own("0.2"), ValueWay::Masters, own("1.8")])], " c.0=,0.2,,1.8"),
        (vec![SectionWay::Copy(None, vec![ValueWay::Missing]), SectionWay::Inherits(Some(12))], " c._=~ i.12"),
        (vec![SectionWay::Copy(Some(3), vec![own("#FF0000"), own("1E-6"), own("+a b,_~é")])], " c.3=#FF0000,1E-6,+a_20b_2C_5F_7E_C3_A9"),
        (vec![], ""),
    ];
    for (sections, text) in cases {
        let made = item((1.0, 0.75), sections);
        assert_eq!(made.text(), Some(tokens(text)));
        assert_eq!(AsMaster::parse(&tokens(text)), Some(made));
    }
}

/// The master's values at the end of a list are left out, and an item that has them says the same as one that has not.
#[test]
fn the_masters_values_at_the_end_of_a_list_are_left_out() {
    let long = item((1.0, 0.75), vec![SectionWay::Copy(Some(0), vec![own("2"), ValueWay::Masters, ValueWay::Masters])]);
    assert_eq!(long.text(), Some(tokens(" c.0=2")));
    assert_eq!(item((1.0, 0.75), vec![SectionWay::Copy(Some(0), vec![ValueWay::Masters])]).text(), Some(tokens(" c.0")));
}

#[test]
fn what_the_form_has_no_text_for_is_not_written() {
    assert_eq!(item((f64::NAN, 1.0), vec![]).text(), None);
    assert_eq!(item((1.0, f64::INFINITY), vec![]).text(), None);
    assert_eq!(item((1.0, 1.0), vec![SectionWay::Copy(Some(0), vec![own("")])]).text(), None);
}

#[test]
fn a_value_of_another_form_is_none() {
    let bad = [
        "",
        "1",
        "2 m.0123456789abcdef z=1,0.75 c.0",
        "1 m.0123456789ABCDEF z=1,0.75 c.0",
        "1 m.0123456789abcde z=1,0.75 c.0",
        "1 0123456789abcdef z=1,0.75 c.0",
        "1 m.0123456789abcdef c.0",
        "1 m.0123456789abcdef z=1 c.0",
        "1 m.0123456789abcdef z=1,2,3 c.0",
        "1 m.0123456789abcdef z=inf,1 c.0",
        "1 m.0123456789abcdef z=,1 c.0",
        "1 m.0123456789abcdef z=1,0.75 c.0 c.0",
        "1 m.0123456789abcdef z=1,0.75 c.0 i.0",
        "1 m.0123456789abcdef z=1,0.75 c.0  c.1",
        "1 m.0123456789abcdef z=1,0.75 c.0 ",
        "1 m.0123456789abcdef z=1,0.75 c.01",
        "1 m.0123456789abcdef z=1,0.75 c.",
        "1 m.0123456789abcdef z=1,0.75 i.0=1",
        "1 m.0123456789abcdef z=1,0.75 c.0=",
        "1 m.0123456789abcdef z=1,0.75 c.0=1,",
        "1 m.0123456789abcdef z=1,0.75 c.0=_41",
        "1 m.0123456789abcdef z=1,0.75 c.0=_c3_a9",
        "1 m.0123456789abcdef z=1,0.75 c.0=_FF",
        "1 m.0123456789abcdef z=1,0.75 c.0=a~",
    ];
    for value in bad {
        assert_eq!(AsMaster::parse(value), None, "{value}");
    }
}

#[test]
fn the_most_sections_are_read_and_one_more_is_not() {
    let of = |n: usize| tokens(&(0..n).map(|k| format!(" i.{k}")).collect::<String>());
    assert_eq!(AsMaster::parse(&of(MOST_SECTIONS)).map(|item| item.sections.len()), Some(MOST_SECTIONS));
    assert_eq!(AsMaster::parse(&of(MOST_SECTIONS + 1)), None);
}

/// What is read is charged before it is made, a value past the bound is not looked at, and both leave one warning.
#[test]
fn a_read_is_charged_and_a_value_that_does_not_read_is_said() {
    let limits = crate::limits::Limits::default();
    let mut r = Reader::new(&limits);
    let list = tokens(&format!(" c.0={}1", ",".repeat(10_000)));
    assert!(read(&mut r, &list).unwrap().is_some());
    assert!(r.report.work.items > 10_000, "{}", r.report.work.items);
    let spent = r.report.work.items;
    assert!(read(&mut r, &"1".repeat(MOST_ITEM_BYTES + 1)).unwrap().is_none());
    assert_eq!(r.report.work.items, spent);
    assert!(read(&mut r, "3").unwrap().is_none());
    assert_eq!(r.report.warning_counts.get("diacraft_tier2_unreadable"), Some(&2));
    let tight = crate::limits::Limits { max_items: 5_000, ..limits };
    assert!(read(&mut Reader::new(&tight), &list).is_err());
}

/// A section is an item and so is a value of its own: the three tokens in front of them cost the bytes of their text alone.
#[test]
fn an_item_costs_its_sections_and_their_values() {
    let limits = crate::limits::Limits::default();
    let cost = |sections: &str| {
        let mut r = Reader::new(&limits);
        assert!(read(&mut r, &tokens(sections)).unwrap().is_some());
        r.report.work.items
    };
    // The text of each is one item, of 56 bytes, or two.
    assert_eq!((cost(""), cost(" c.0"), cost(" c.0 i.1 c.2")), (1, 2, 4));
    assert_eq!(cost(" c.0=1,,2") - cost(" c.0"), 3);
}

fn ways() -> impl Strategy<Value = Vec<SectionWay>> {
    let value = prop_oneof![Just(ValueWay::Masters), Just(ValueWay::Missing), ".{1,6}".prop_map(ValueWay::Own)];
    let list = proptest::collection::vec(value, 0..6).prop_map(|mut list| {
        while list.last() == Some(&ValueWay::Masters) {
            list.pop();
        }
        list
    });
    proptest::collection::btree_map(proptest::option::of(0u32..40), proptest::option::of(list), 0..8).prop_map(|ways| {
        ways.into_iter()
            .map(|(ix, list)| match list {
                Some(list) => SectionWay::Copy(ix, list),
                None => SectionWay::Inherits(ix),
            })
            .collect()
    })
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn every_item_reads_back(stamp in any::<u64>(), w in -1.0e6..1.0e6, h in 0.0..1.0e6, sections in ways()) {
        let made = AsMaster { stamp: Fp(stamp), size: (w, h), sections };
        prop_assert_eq!(made.text().and_then(|text| AsMaster::parse(&text)), Some(made));
    }

    /// One text for one value, and never more sections than tokens.
    #[test]
    fn a_value_that_reads_is_the_text_of_what_it_says(value in "[1 ]{1,2}m.0123456789abcdef z=[0-9.]{1,3},[0-9]( [ci][.][0-9_]{1,2}(=[0-9a,~_#]{0,8})?){0,3} ?") {
        if let Some(item) = AsMaster::parse(&value) {
            prop_assert!(item.sections.len() <= value.split(' ').count());
            let text = item.text().unwrap();
            prop_assert_eq!(value.split(' ').skip(3).collect::<Vec<_>>(), text.split(' ').skip(3).collect::<Vec<_>>());
        }
    }
}
