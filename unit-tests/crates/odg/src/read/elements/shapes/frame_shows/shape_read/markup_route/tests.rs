//! What a route is said to have been charged is held to what the read took as it made the route.

use proptest::prelude::*;

use super::*;
use crate::read::document::comments::PageAnnotations;
use crate::read::elements::connectors::Line;
use crate::read::elements::geometry::Budget;
use crate::read::elements::shapes::PageCx;
use crate::read::elements::shapes::frame_shows::{Units, connector_geometry};
use crate::read::values::names::Names;

/// One command of a path, relative or not: legs, curves of each kind, and a new subpath.
fn command() -> impl Strategy<Value = String> {
    let at = || (-9_000..=9_000i32).prop_map(|n| n.to_string());
    let point = || (at(), at()).prop_map(|(x, y)| format!("{x} {y}"));
    prop_oneof![
        5 => (prop::sample::select(vec!["L", "l", "T", "t"]), point()).prop_map(|(kind, end)| format!("{kind}{end}")),
        2 => (prop::sample::select(vec!["H", "h", "V", "v"]), at()).prop_map(|(kind, end)| format!("{kind}{end}")),
        3 => (prop::sample::select(vec!["C", "c"]), point(), point(), point()).prop_map(|(kind, a, b, end)| format!("{kind}{a} {b} {end}")),
        3 => (prop::sample::select(vec!["Q", "q", "S", "s"]), point(), point()).prop_map(|(kind, a, end)| format!("{kind}{a} {end}")),
        1 => (prop::bool::ANY, prop::bool::ANY, point()).prop_map(|(large, sweep, end)| format!("A700 400 30 {} {} {end}", u8::from(large), u8::from(sweep))),
        1 => (prop::sample::select(vec!["M", "m"]), point()).prop_map(|(kind, end)| format!("{kind}{end}")),
        1 => Just("Z".to_owned()),
    ]
}

/// What the markup of a connector says of its route: a path, one that breaks the syntax, or none.
fn path() -> impl Strategy<Value = Option<String>> {
    prop_oneof![
        12 => proptest::collection::vec(command(), 0..12).prop_map(|commands| Some(format!("M100 200{}", commands.concat()))),
        1 => prop::sample::select(vec!["", "M1", "L1 1", "M0 0 L1"]).prop_map(|broken| Some(broken.to_owned())),
        1 => Just(None),
    ]
}

/// The route that the reader makes of `d`, and the items that it took for the route alone.
fn made(d: Option<&str>) -> (Sheet, usize) {
    let path = d.map(|d| format!(" svg:d=\"{d}\"")).unwrap_or_default();
    let xml = format!(
        "<draw:connector xmlns:draw=\"urn:oasis:names:tc:opendocument:xmlns:drawing:1.0\" xmlns:svg=\"urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0\"{path}/>"
    );
    let el = diacraft_container::xml::parse(xml.as_bytes()).unwrap();
    let mut names = Names::default();
    names.enter(&el);
    let limits = crate::Limits::default();
    let mut r = Reader::new(&limits);
    let mut page = PageCx {
        height: 11.0,
        layers: Default::default(),
        budget: Budget::new(limits.max_path_commands_per_page),
        groups: Default::default(),
        ambiguous: Default::default(),
        annotations: PageAnnotations::default(),
    };
    let line = Line { begin: (1.0, 2.0), end: (4.0, 1.0), unit: Some("CM") };
    let mut sheet = Sheet::default();
    connector_geometry(&mut r, &mut names.attrs(&el), &mut sheet, &line, &mut page, 3.0, Units { width: Some("CM"), height: Some("CM") }).unwrap();
    // The two cells of the kind of route. (The section that says when it is routed anew is one for all the connectors of a drawing, and is paid for beside the route.)
    let beside = 2 * ITEMS_PER_CELL;
    (sheet, usize::try_from(r.report.work.items).unwrap() - beside)
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2048,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    /// A cell with a formula took more than its items: its formula is the reader's, which keeps it.
    #[test]
    fn a_route_gives_back_what_it_was_charged_but_for_its_formulas(d in path()) {
        let (sheet, taken) = made(d.as_deref());
        let route = outline(&sheet).unwrap();
        let has_formula = route.rows.iter().any(|row| row.cells.iter().any(|(_, cell)| cell.formula.text().is_some()));
        prop_assert!(if has_formula { items_of(route) < taken } else { items_of(route) == taken }, "{} of the {} items taken", items_of(route), taken);
    }
}
