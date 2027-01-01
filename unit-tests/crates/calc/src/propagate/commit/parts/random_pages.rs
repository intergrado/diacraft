//! Small pages made at random, full of loops, of cells that instances inherit and of `SETF` calls, each worked out whole and in parts.

use diacraft_doc::RowKey;
use diacraft_testkit::build::{DocBuilder, MasterBuilder, PageBuilder, ShapeBuilder};
use proptest::prelude::*;
use proptest::test_runner::FileFailurePersistence;

use super::{in_parts, whole, with, without_stats};

/// The shapes of a page: so few that no chain of their cells is as long as the evaluator reads in place.
const SHAPES: u32 = 5;

/// The user cells a formula of a page may name: the shapes hold `A` and `B`, and their masters `C`.
const NAMES: [&str; 3] = ["A", "B", "C"];

/// The formula that `seed` says, for a cell of a page or, with `of_a_master`, of a master, which names a shape of the page by its name.
fn formula(seed: u32, of_a_master: bool) -> String {
    let (kind, shape, name) = (seed % 9, seed / 9 % SHAPES + 1, NAMES[usize::try_from(seed / 81 % 3).unwrap()]);
    let sheet = if of_a_master { format!("S{shape}") } else { format!("Sheet.{shape}") };
    match kind {
        0 => (seed % 50).to_string(),
        1 => format!("User.{name}+1"),
        2 => "ThePage!User.A*2".to_owned(),
        3 => format!("SETF(GETREF({sheet}!User.A),{})", seed % 7),
        4 => "RAND()".to_owned(),
        5 => format!("IF({sheet}!User.{name}>5,User.B,{sheet}!User.A)"),
        _ => format!("{sheet}!User.{name}+{kind}"),
    }
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 400,
        failure_persistence: Some(Box::new(FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn a_page_made_at_random_holds_the_same_in_parts_as_whole(
        cells in prop::array::uniform5((0_u32..20_000, 0_u32..20_000, 0_u8..4)),
        masters in prop::array::uniform2(0_u32..20_000),
        page in 0_u32..20_000,
    ) {
        let mut doc = DocBuilder::new();
        for (id, seed) in (1..).zip(masters) {
            doc = doc.master(id, MasterBuilder::new().shape(with(ShapeBuilder::new(5), "C", &formula(seed, true))));
        }
        let mut sheet = PageBuilder::new().row_formula("User", None, RowKey::name("A"), "Value", &formula(page, false), "9");
        for (id, (a, b, held)) in (1..).zip(&cells) {
            let named = format!("S{id}");
            let mut shape = ShapeBuilder::new(id).named(&named, &named);
            if held % 2 == 0 {
                shape = shape.master(u32::from(held / 2) + 1);
            }
            shape = with(shape, "A", &formula(*a, false));
            sheet = sheet.shape(if *held == 3 { shape } else { with(shape, "B", &formula(*b, false)) });
        }
        let before = doc.page(1, sheet).build();
        let mut once = before.clone();
        let report = whole(&mut once);
        for most in [0, super::first(&before, 3)] {
            let mut parts = before.clone();
            let (done, _) = in_parts(&mut parts, most);
            prop_assert_eq!(&parts, &once, "in parts of {} bytes", most);
            prop_assert_eq!(without_stats(done), without_stats(report), "in parts of {} bytes", most);
        }
    }
}
