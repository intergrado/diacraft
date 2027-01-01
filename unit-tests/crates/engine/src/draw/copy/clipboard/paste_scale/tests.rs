use std::collections::BTreeSet;

use diacraft_doc::Resolver;
use serde_json::json;

use super::*;
use crate::Session;
use crate::stencil::scale::{PageSides, TABLE, of};
use crate::stencil::{MasterSpec, Units, builtin_stencil};

/// No coordinate, side or diagonal of the shapes in a box is more than its reach.
#[test]
fn the_reach_of_a_box_is_its_far_side_or_its_diagonal() {
    let of = |x0: f64, y0: f64, x1: f64, y1: f64| reach(&Rect { x0, y0, x1, y1 });
    assert_eq!(of(2.0, 1.0, 5.0, 5.0), 5.0);
    assert_eq!(of(-9.0, 1.0, -6.0, 5.0), 9.0, "left of the page");
    assert_eq!(of(0.0, 0.0, 3.0, 4.0), 5.0, "a line across the box is longer than its sides");
}

/// The scaling of shapes copied from a page without a scale and pasted at 1 to 48.
fn by_48() -> Scaling {
    let page = |drawing: &str, kind: &str| {
        let sheet = diacraft_testkit::build::PageBuilder::new().cell("PageScale", "1").cell("DrawingScale", drawing).cell("DrawingScaleType", kind);
        diacraft_testkit::build::DocBuilder::new().page(1, sheet).build()
    };
    Scaling::of_paste((&page("1", "0"), 1), (&page("48", "3"), 1), 10.0)
}

/// A plain length is scaled in the unit it is held in; a formula and a text are left.
#[test]
fn a_length_held_as_a_number_is_scaled_and_a_formula_is_not() {
    let scaled = scaled_length(Cell::constant(Value::from_text("0.25")).with_unit("MM"), &by_48()).unwrap();
    assert_eq!((scaled.value.as_ref().and_then(Value::number), scaled.unit.as_deref()), (Some(12.0), Some("MM")));
    assert!(scaled_length(Cell::with_formula("Width*0.5", Some(Value::from_text("1"))), &by_48()).is_none());
    assert!(scaled_length(Cell::constant(Value::from_text("Strip")), &by_48()).is_none());
}

/// Of the formulas only the text block's own form, a length from the box's edge, has that length scaled.
#[test]
fn a_length_from_the_edge_of_the_box_is_scaled_in_its_formula() {
    let text = |source: &str| {
        let held = Cell::with_formula(source, Some(Value::from_text("1"))).with_unit("IN");
        scaled_from_edge(&held, &by_48()).and_then(|cell| cell.formula.text().map(str::to_owned))
    };
    assert_eq!(text("Height-0.1").as_deref(), Some("Height-4.8"));
    assert_eq!(text("Width-0.25").as_deref(), Some("Width-12"));
    for other in ["Height*0.5", "Height-Geometry1.Y2", "(Height+Geometry2.Y1)*0.5", "Height", "Angle-0.1"] {
        assert_eq!(text(other), None, "{other}");
    }
}

/// The masters of the stencils that are drawn for paper on a page of `units`.
fn paper_masters(units: Units) -> Vec<&'static MasterSpec> {
    let stencils: BTreeSet<&str> = TABLE.iter().map(|row| row.stencil).collect();
    let on_paper = |spec: &&MasterSpec| of(spec, units).is_some_and(|found| found.scale.follows_page != PageSides::Neither);
    stencils.into_iter().filter_map(builtin_stencil).flat_map(|stencil| stencil.masters()).filter(on_paper).collect()
}

/// A page of the drawing scale `drawing` to 1, said in a unit of `units`: the scale's unit makes a page a US or a metric one.
fn page_of(s: &mut Session, units: Units, drawing: &str) -> u64 {
    let unit = if units == Units::Metric { "mm" } else { "in" };
    let page = s.execute("page.add", &json!({})).unwrap()["id"].as_u64().unwrap();
    for (cell, formula) in [("PageScale", format!("1 {unit}")), ("DrawingScale", format!("{drawing} {unit}")), ("DrawingScaleType", "3".to_owned())] {
        s.execute("sheet.set_cell", &json!({"page": page, "cell": cell, "formula": formula})).unwrap();
    }
    page
}

/// What every formula of the shape `id` of `page` comes to, and of the shapes below it, but for where the shape stands.
fn worked(s: &Session, page: u64, id: u64) -> Vec<(CellAddr, Option<Value>)> {
    let doc = s.document().unwrap();
    let at = doc.find_shape(Owner::Page(u32::try_from(page).unwrap()), u32::try_from(id).unwrap()).unwrap();
    let resolver = Resolver::new(doc);
    let pins = [CellAddr::direct("PinX"), CellAddr::direct("PinY")];
    diacraft_calc::formula_cells(doc, &at, |_| true)
        .into_iter()
        .filter(|(_, addr)| !pins.contains(addr))
        .map(|(sheet, addr)| {
            let value = resolver.resolve(&sheet, &addr).and_then(|found| found.value.cell?.value.clone());
            (addr, value)
        })
        .collect()
}

fn alike(a: &Option<Value>, b: &Option<Value>) -> bool {
    match (a.as_ref().and_then(Value::number), b.as_ref().and_then(Value::number)) {
        (Some(a), Some(b)) => (a - b).abs() <= 1.0e-6 * (1.0 + b.abs()),
        _ => a == b,
    }
}

/// What a paste on a page at `drawing` to 1 of a `spec` dropped at 1 to 1 does not hold as a drop there holds it.
fn forgotten(spec: &MasterSpec, units: Units, drawing: &str) -> Option<String> {
    let mut s = Session::new();
    s.execute("file.new", &json!({"units": units.word()})).unwrap();
    let put = |s: &mut Session, page: u64| {
        let params = json!({"master": spec.id, "page": page, "x": 4.0, "y": 4.0, "snap": false});
        s.execute("shape.drop", &params).unwrap_or_else(|e| panic!("{}: {e}", spec.id))["id"].as_u64().unwrap()
    };
    let first = s.document().unwrap().pages.get(0).unwrap().id.into();
    let plain = put(&mut s, first);
    s.execute("edit.copy", &json!({"ids": [plain], "page": first})).unwrap();
    let (onto, beside) = (page_of(&mut s, units, drawing), page_of(&mut s, units, drawing));
    let pasted = s.execute("edit.paste", &json!({"page": onto})).unwrap()["ids"][0].as_u64().unwrap();
    let dropped = put(&mut s, beside);
    let (got, want) = (worked(&s, onto, pasted), worked(&s, beside, dropped));
    if got.len() != want.len() {
        return Some(format!("{} {} 1:{drawing}: {} formulas, a drop has {}", spec.id, units.word(), got.len(), want.len()));
    }
    let off: Vec<String> =
        got.iter().zip(&want).filter(|((_, a), (_, b))| !alike(a, b)).map(|((addr, a), (_, b))| format!("{addr:?} {a:?} for {b:?}")).collect();
    (!off.is_empty()).then(|| format!("{} {} 1:{drawing}: {}", spec.id, units.word(), off.join("; ")))
}

/// Every symbol drawn for paper, dropped on a page at 1 to 1 and pasted on a page of another drawing scale, stands as a drop there does, within the range of eight and beyond it.
#[test]
fn a_symbol_on_paper_pasted_at_another_scale_stands_as_a_drop_there_does() {
    let mut wrong = Vec::new();
    for units in [Units::Metric, Units::Us] {
        let masters = paper_masters(units);
        assert!(masters.len() > 100, "{}: {} masters", units.word(), masters.len());
        for spec in masters {
            wrong.extend(["4", "48"].into_iter().filter_map(|drawing| forgotten(spec, units, drawing)));
        }
    }
    assert!(wrong.is_empty(), "{}:\n{}", wrong.len(), wrong.join("\n"));
}
