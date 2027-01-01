use super::*;

#[test]
fn a_name_is_one_of_the_three_types_in_any_case() {
    for (name, want) in [("a.vdx", Some("vdx")), ("b/a.VSX", Some("vsx")), ("a.b.Vtx", Some("vtx")), ("a.xml", None), ("vdx", None), ("a.vsd", None)]
    {
        assert_eq!(extension_of(Path::new(name)), want, "{name}");
    }
}

#[test]
fn a_named_file_is_ours_only_when_it_starts_as_xml() {
    let named = Path::new("a.vdx");
    for xml in [&b"<nonsense/>"[..], b" \r\n<a", &[0xEF, 0xBB, 0xBF, b'<'], &[0xFF, 0xFE, b'<', 0], &[0xFE, 0xFF, 0, b'<']] {
        assert!(is_ours(named, xml), "{xml:02x?}");
        assert!(!is_ours(Path::new("a.xml"), xml));
    }
    for other in [&b""[..], b"PK\x03\x04", &[0xD0, 0xCF, 0x11, 0xE0]] {
        assert!(!is_ours(named, other), "{other:02x?}");
    }
}

#[test]
fn a_refusal_for_memory_beside_what_is_open_is_no_fault_of_the_file() {
    let held = HeldMemory { drawing: 700, stencils: 30, process: 900 };
    assert_eq!(problem(&Error::NoRoom, &held), OpenProblem::OutOfMemory);
    assert!(refused(&Error::NoRoom, &held, 0).starts_with("not enough memory beside what is open (too_much_memory)"));
    assert_eq!(problem(&Error::NoRoom, &HeldMemory::default()), OpenProblem::TooBig);
    assert!(refused(&Error::TooMuch { what: "shapes", most: 5 }, &held, 0).contains("more than 5 shapes"));
}

#[test]
fn a_drawing_whose_memo_does_not_fit_is_refused_before_a_page_is_worked_out() {
    use diacraft_doc::{Cell, CellAddr, RowKey, Value};
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let mut page = PageBuilder::new();
    for id in 1..=40 {
        let user = CellAddr::in_row("User", None, RowKey::name("Sum"), "Value");
        page = page.shape(ShapeBuilder::new(id).set(user, Cell::with_formula("1+1", Some(Value::from_text("2")))));
    }
    let mut doc = DocBuilder::new().page(1, page).build();
    let model = diacraft_sheetxml::model::held_bytes_of([&doc], u64::MAX);
    let memo = diacraft_calc::commit_scratch_estimate(&doc, diacraft_calc::Scope::Page(1));
    assert!(memo > 0);
    let before = doc.clone();
    diacraft_calc::work::reset();
    // The drawing itself fits, and its memo does not.
    let refused = work_out(&mut doc, model + memo - 1);
    assert!(matches!(refused, Err(Error::NoRoom)), "{refused:?}");
    assert_eq!(diacraft_calc::work::steps(), 0, "no cell was worked out");
    assert_eq!(doc, before);
}

#[test]
fn a_page_with_more_to_remember_than_there_is_room_for_is_worked_out_in_parts() {
    use crate::drawiofile::room::part_in;
    use diacraft_doc::RowKey;
    use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
    let shape = |id: u32| {
        let read = format!("Sheet.{}!User.U0+1", if id == 1 { 2000 } else { id - 1 });
        (0..100).fold(ShapeBuilder::new(id), |made, row| {
            let formula: &str = match row {
                0 => "3*2",
                1 => &read,
                _ => "User.U0+1",
            };
            made.row_formula("User", None, RowKey::name(&format!("U{row}")), "Value", formula, "7")
        })
    };
    let before = DocBuilder::new().page(1, (1..=2000).map(shape).fold(PageBuilder::new(), PageBuilder::shape)).build();
    let model = diacraft_sheetxml::model::held_bytes_of([&before], u64::MAX);
    let left = 2 * part_in(0);
    assert!(diacraft_calc::commit_scratch_estimate(&before, diacraft_calc::Scope::Page(1)) > left, "the page does not fit whole");
    let (mut free, mut tight) = (before.clone(), before);
    work_out(&mut free, u64::MAX).unwrap();
    work_out(&mut tight, model + left).unwrap();
    assert_eq!(tight, free);
}
