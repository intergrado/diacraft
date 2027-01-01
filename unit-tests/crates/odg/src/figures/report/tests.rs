use super::*;
use crate::Unrouted;
use crate::ext::docfile::NativeStyle;
use crate::index::ReadCost;
use crate::read::MasterInfo;
use crate::report::Skew;

/// The names of 1,000 things, of twelve letters each.
fn names() -> Vec<String> {
    (0..1_000).map(|at| format!("The name {at:03}")).collect()
}

/// A report to which `change` was done.
fn report(change: impl FnOnce(&mut ReadReport)) -> ReadReport {
    let mut report = ReadReport::default();
    change(&mut report);
    report
}

/// Each list of a report whose length the file gives weighs at least what stands in it.
#[test]
fn each_list_of_a_report_is_weighed() {
    let empty = held_by_a_report(&ReadReport::default());
    let sheet = || Arc::new(Sheet { sections: vec![Arc::new(diacraft_doc::Section::new("Character", None))], ..Sheet::default() });
    let skew = || Some(Box::new(Skew { said: Arc::from("1cm 2cm"), named: [None; 2] }));
    let styles = || names().into_iter().map(|name| NativeStyle { name: Some(Arc::from(name)), name_u: None, sheet: sheet() }).collect();
    let reports: [(&str, u64, ReadReport); 5] = [
        ("the warnings", 24 + 12, report(|report| report.warnings = names())),
        (
            "the connectors with no path",
            24 + 24,
            report(|report| report.unrouted = (0..1_000).map(|id| Unrouted { page: 0, id, skew: skew() }).collect()),
        ),
        (
            "the master pages",
            100,
            report(|report| report.masters.0 = names().into_iter().map(|name| MasterInfo { name, ..MasterInfo::default() }).collect()),
        ),
        ("the styles", 200, report(|report| report.native.styles = styles())),
        ("the copies", 72, report(|report| report.native.copies = names().into_iter().map(|name| (name.clone(), name)).collect())),
    ];
    for (what, each, report) in &reports {
        let more = held_by_a_report(report) - empty;
        assert!((1_000 * each..=1_000 * (6 * each + 1_000)).contains(&more), "{what}: {more} for {each} each");
    }
}

/// The shapes that an entry of the index holds beside the drawing are weighed as the shapes of a drawing.
#[test]
fn a_shape_of_the_index_alone_is_weighed() {
    let weight = |held: bool| {
        let mut page = crate::PageShapes::new(crate::PageSource::Page(0));
        page.leave_to_master(1, 2);
        if held {
            let shape = diacraft_doc::Shape { id: 2, name: Some(Arc::from("A member of the master")), ..diacraft_doc::Shape::default() };
            page.hold_left_to_master(&mut [(2, Some(Arc::new(shape)))].into_iter().collect());
        }
        let index = crate::ShapeIndex::from_pages(vec![page], ReadCost::default());
        held_by_a_report(&ReadReport { index, ..ReadReport::default() })
    };
    assert!(weight(true) >= weight(false) + size_of::<diacraft_doc::Shape>() as u64);
}
