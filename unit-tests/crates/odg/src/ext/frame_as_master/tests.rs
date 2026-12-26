use proptest::prelude::*;

use super::*;

const STAMP: Fp = Fp(0x91ef_b0fd_d364_8ba6);

fn held(cell: FrameCell, value: &str) -> HeldCell {
    HeldCell { cell, value: Some(value.to_owned()) }
}

fn item(cells: Vec<HeldCell>) -> FrameAsMaster {
    FrameAsMaster { stamp: STAMP, cells }
}

/// A value with these tokens behind the version and the stamp.
fn value(tokens: &str) -> String {
    format!("1 m.91efb0fdd3648ba6{tokens}")
}

#[test]
fn an_item_is_written_as_the_vectors_have_it_and_read_back() {
    let cases = [
        (
            vec![
                held(FrameCell::PinX, "1.7"),
                held(FrameCell::PinY, "0.7"),
                held(FrameCell::LocPinX, "0"),
                held(FrameCell::LocPinY, "0"),
                held(FrameCell::Width, "0.2"),
                held(FrameCell::Height, "0.2"),
            ],
            " c.PinX=1.7 c.PinY=0.7 c.LocPinX=0 c.LocPinY=0 c.Width=0.2 c.Height=0.2",
        ),
        (vec![HeldCell { cell: FrameCell::LocPinX, value: None }, held(FrameCell::FlipY, "a b,_~é")], " c.LocPinX=~ c.FlipY=a_20b_2C_5F_7E_C3_A9"),
        (vec![held(FrameCell::PinX, "-1E-06"), held(FrameCell::Angle, "+2")], " c.PinX=-1E-06 c.Angle=+2"),
        (vec![held(FrameCell::Width, "nan")], " c.Width=nan"),
    ];
    for (cells, text) in cases {
        let made = item(cells);
        assert_eq!(made.text(), Some(value(text)));
        assert_eq!(FrameAsMaster::parse(&value(text)), Some(made));
    }
    // An empty text would read as no value, and an item with no cell says nothing.
    assert_eq!(item(vec![held(FrameCell::PinX, "")]).text(), None);
    assert_eq!(item(vec![]).text(), None);
}

/// A number with more digits than a save writes reads as it is: a reader does not judge the digits.
#[test]
fn a_number_reads_whatever_its_digits() {
    for number in ["0.30000000000000004", "1.70", "1e999"] {
        let read = FrameAsMaster::parse(&value(&format!(" c.Width={number}"))).unwrap();
        assert_eq!(read.value(FrameCell::Width), Some(number));
        assert_eq!(read.value(FrameCell::Height), None);
    }
}

/// Those of V218 that are of another form, and more.
#[test]
fn a_value_of_another_form_is_none() {
    let whole = [
        "",
        "1",
        "1 m.91efb0fdd3648ba6",
        "2 m.91efb0fdd3648ba6 c.PinX=1.7",
        "1 m.91EFB0FDD3648BA6 c.PinX=1.7",
        "1 m.91efb0fdd3648ba c.PinX=1.7",
        "1 91efb0fdd3648ba6 c.PinX=1.7",
        "1 c.PinX=1.7",
        "1  m.91efb0fdd3648ba6 c.PinX=1.7",
        " 1 m.91efb0fdd3648ba6 c.PinX=1.7",
    ];
    let tokens = [
        " c.PinX=1.7 c.PinX=1.7",
        " c.PinY=0.7 c.PinX=1.7",
        " c.PinX=1.7  c.PinY=0.7",
        " c.PinX=1.7 ",
        " c.PinX",
        " c.PinX=",
        " c.PinX=1_2E7",
        " c.PinX=1=7",
        " c.PinX=_FF",
        " c.PinX=_c3_a9",
        " c.PinX=1~",
        " i.PinX",
        " i.PinX=1.7",
        " PinX=1.7",
        " c.pinx=1.7",
        " c.Rounding=0",
        " c.BeginX=0",
        " c.=0",
    ];
    for bad in whole.into_iter().map(str::to_owned).chain(tokens.into_iter().map(value)) {
        assert_eq!(FrameAsMaster::parse(&bad), None, "{bad}");
    }
}

/// However many tokens a value has, no more is made of it than a frame has cells.
#[test]
fn all_nine_cells_are_read_and_a_tenth_token_is_none() {
    let all: String = FrameCell::ALL.iter().map(|cell| format!(" c.{}=1", cell.name())).collect();
    let read = FrameAsMaster::parse(&value(&all)).unwrap();
    assert_eq!(read.cells.len(), 9);
    assert!(FrameCell::ALL.into_iter().all(|cell| read.named().holds(cell)));
    for cell in FrameCell::ALL {
        assert_eq!(FrameAsMaster::parse(&value(&format!("{all} c.{}=1", cell.name()))), None);
    }
    assert_eq!(FrameAsMaster::parse(&value(&all.repeat(10_000))), None);
}

/// What is read is charged before it is made, a value past the bound is not looked at, and each that does not read leaves one warning.
#[test]
fn a_read_is_charged_and_a_value_that_does_not_read_is_said() {
    let limits = crate::limits::Limits::default();
    let mut r = Reader::new(&limits);
    let long = value(&format!(" c.PinX={}", "1".repeat(100_000)));
    assert!(read(&mut r, &long).unwrap().is_some());
    let spent = r.report.work.items;
    assert!(spent >= 100_000 / 64, "{spent}");
    assert!(read(&mut r, &value(&format!(" c.PinX={}", "1".repeat(MOST_ITEM_BYTES)))).unwrap().is_none());
    assert_eq!(r.report.work.items, spent);
    assert!(read(&mut r, "3").unwrap().is_none());
    assert_eq!(r.report.warning_counts.get("diacraft_tier2_unreadable"), Some(&2));
    let tight = crate::limits::Limits { max_items: 1_000, ..limits };
    assert!(read(&mut Reader::new(&tight), &long).is_err());
}

/// A set takes a cell that comes after all it holds, in the order of the frame's cells, and no other.
#[test]
fn a_set_of_cells_is_made_in_their_order() {
    for (at, first) in FrameCell::ALL.into_iter().enumerate() {
        let one = NamedCells::default().then(first).unwrap();
        assert_ne!(one, NamedCells::default());
        for (next, second) in FrameCell::ALL.into_iter().enumerate() {
            assert_eq!(one.holds(second), at == next);
            let two = one.then(second);
            assert_eq!(two.is_some(), next > at, "{first:?} {second:?}");
            if let Some(two) = two {
                assert!(two.holds(first) && two.holds(second));
                assert!(one.is_within(two) && !two.is_within(one));
            }
        }
        assert_eq!(FrameCell::of(first.name()), Some(first));
    }
    assert!(NamedCells::default().is_within(NamedCells::default()));
    assert_eq!(FrameCell::of("pinx"), None);
}

/// What the data carries wins over the item, a cell that the item does not name is the markup's, and one of an item for another master is its value.
#[test]
fn a_cell_is_judged_as_what_the_data_says_of_it() {
    for others in 0..8u8 {
        let of = |carried, named| CellFate::of(carried, named, others & 1 == 1, others & 2 == 2);
        assert_eq!(of(true, others & 4 == 4), CellFate::Carried);
        assert_eq!(of(false, false), CellFate::Markups);
    }
    assert_eq!(CellFate::of(false, true, true, true), CellFate::Masters);
    assert_eq!(CellFate::of(false, true, true, false), CellFate::Masters);
    assert_eq!(CellFate::of(false, true, false, true), CellFate::Number);
    assert_eq!(CellFate::of(false, true, false, false), CellFate::Markups);
}

/// A cell inherits while its shape is linked and all that its formula names is there. Else it has the formula itself where the page may hold it, and is a number where it may not.
#[test]
fn a_cell_inherits_while_nothing_that_it_needs_is_lost() {
    for copied in [true, false] {
        assert_eq!(LastSlot::of(true, false, copied), LastSlot::Inherited);
        for (linked, names_lost) in [(true, true), (false, false), (false, true)] {
            let want = if copied { LastSlot::Own } else { LastSlot::Number };
            assert_eq!(LastSlot::of(linked, names_lost, copied), want);
        }
    }
}

fn cells() -> impl Strategy<Value = Vec<HeldCell>> {
    proptest::collection::btree_map(0usize..9, proptest::option::of(".{1,6}"), 1..9)
        .prop_map(|cells| cells.into_iter().map(|(at, value)| HeldCell { cell: FrameCell::ALL[at], value }).collect())
}

proptest! {
    #![proptest_config(ProptestConfig {
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn every_item_reads_back(stamp in any::<u64>(), cells in cells()) {
        let made = FrameAsMaster { stamp: Fp(stamp), cells };
        prop_assert_eq!(made.text().and_then(|text| FrameAsMaster::parse(&text)), Some(made));
    }

    /// One text for one value.
    #[test]
    fn a_value_that_reads_is_the_text_of_what_it_says(value in "1 m.0123456789abcdef( c[.](PinX|PinY|Width|Height|FlipX)=[0-9a~_]{0,5}){0,3} ?") {
        if let Some(item) = FrameAsMaster::parse(&value) {
            prop_assert_eq!(item.text(), Some(value));
        }
    }
}
