//! Every catalogue fill pattern master's page is the box of its top shapes, and the `.odg` tile picture of a letter page pattern is the box and not the page.

use std::collections::BTreeSet;

use diacraft_doc::{CellAddr, Document, Owner, Resolver, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{Units, ensure_master_in, find_master_in, stencils};
use diacraft_geom::kurbo::{Affine, Point, Rect};
use diacraft_testkit::package::{MasterSpec, PageSpec, VsdxBuilder, shape};
use serde_json::json;

use crate::run;
use crate::stencil::store::stencil_open::{Dir, ids};
use crate::support::odg_build::part_of;

fn master_number(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> f64 {
    res.resolve(sheet, &CellAddr::direct(name)).and_then(|f| f.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

/// The box of the top shapes of the master `id`, in its page's drawing units.
fn top_box(d: &Document, id: u32) -> Option<Rect> {
    let res = Resolver::new(d);
    let master = d.master(id)?;
    let mut out: Option<Rect> = None;
    for (i, held) in master.shapes.iter().enumerate() {
        if held.del {
            continue;
        }
        let Ok(i) = u32::try_from(i) else { break };
        let at = SheetRef::Shape(ShapeRef::top(Owner::Master(id), i));
        let num = |name: &str| master_number(&res, &at, name);
        let (w, h) = (num("Width"), num("Height"));
        let (pin, loc) = ((num("PinX"), num("PinY")), (num("LocPinX"), num("LocPinY")));
        let flip = (if num("FlipX") == 0.0 { 1.0 } else { -1.0 }, if num("FlipY") == 0.0 { 1.0 } else { -1.0 });
        let map =
            Affine::translate(pin) * Affine::rotate(num("Angle")) * Affine::scale_non_uniform(flip.0, flip.1) * Affine::translate((-loc.0, -loc.1));
        let corners = [Point::new(0.0, 0.0), Point::new(w, 0.0), Point::new(w, h), Point::new(0.0, h)];
        for corner in corners {
            let p = map * corner;
            let point = Rect::new(p.x, p.y, p.x, p.y);
            out = Some(out.map_or(point, |r: Rect| r.union(point)));
        }
    }
    out
}

#[test]
fn every_catalogue_fill_pattern_master_has_the_box_of_its_shapes_as_its_page() {
    let mut checked = 0_usize;
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for stencil in stencils() {
        let listing = stencil.listing();
        let listed =
            listing.get("masters").and_then(|v| v.as_array()).into_iter().chain(listing.get("patterns").and_then(|v| v.as_array())).flatten();
        for row in listed {
            if row.get("pattern").and_then(|v| v.as_str()) != Some("fill") {
                continue;
            }
            let id = row.get("id").and_then(|v| v.as_str()).unwrap_or_else(|| panic!("a listed fill pattern has an id: {row}"));
            let spec = find_master_in(stencil, id).unwrap_or_else(|| panic!("{} is listed and not found", id));
            seen.insert(stencil.id);
            checked += 1;
            for units in [Units::Us, Units::Metric] {
                let mut d = Document::empty();
                let made = ensure_master_in(&mut d, spec, units).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
                let res = Resolver::new(&d);
                let sheet = SheetRef::Master(made);
                let (pw, ph) = (master_number(&res, &sheet, "PageWidth"), master_number(&res, &sheet, "PageHeight"));
                let b = top_box(&d, made).unwrap_or_else(|| panic!("{} has no top shape", spec.id));
                let (tx, ty) = (1.0e-6 * pw.abs().max(1.0e-12), 1.0e-6 * ph.abs().max(1.0e-12));
                assert!(
                    b.x0.abs() <= tx && b.y0.abs() <= ty && (b.x1 - pw).abs() <= tx && (b.y1 - ph).abs() <= ty,
                    "{} in {units:?}: box {b:?} page {pw} by {ph}",
                    spec.id
                );
            }
        }
    }
    assert!(checked > 0);
    for name in ["fill-patterns-scaled", "fill-patterns-unscaled", "garden-accessories"] {
        assert!(seen.iter().any(|s| *s == name), "the fill patterns of {name} were checked: {seen:?}");
    }
}

fn letter_master() -> MasterSpec {
    let sheet = r#"<Cell N="PageWidth" V="8.5"/><Cell N="PageHeight" V="11"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let circle = r##"<Cell N="PinX" V="4.25"/><Cell N="PinY" V="5.5"/><Cell N="Width" V="0.25"/><Cell N="Height" V="0.25"/><Cell N="LocPinX" V="0.125"/><Cell N="LocPinY" V="0.125"/><Cell N="FillPattern" V="1"/><Cell N="FillForegnd" V="#0000FF"/><Cell N="LinePattern" V="0"/><Section N="Geometry" IX="0"><Row T="Ellipse" IX="1"><Cell N="X" V="0.125"/><Cell N="Y" V="0.125"/><Cell N="A" V="0.25"/><Cell N="B" V="0.125"/><Cell N="C" V="0.125"/><Cell N="D" V="0.25"/></Row></Section>"##;
    let attrs = format!("{} PatternFlags=\"4\"", ids(301, 401));
    MasterSpec { sheet: Some(sheet.to_owned()), ..MasterSpec::new(1, "Dots").attrs(&attrs).shapes(&shape(5, circle)) }
}

fn letter_page() -> PageSpec {
    let sheet = r#"<Cell N="PageWidth" V="4"/><Cell N="PageHeight" V="4"/><Cell N="PageScale" V="1"/><Cell N="DrawingScale" V="1"/>"#;
    let frame = r##"<Cell N="PinX" V="0.5"/><Cell N="PinY" V="0.5"/><Cell N="Width" V="3"/><Cell N="Height" V="2"/><Cell N="LocPinX" V="0"/><Cell N="LocPinY" V="0"/><Cell N="FillPattern" V="254" F="USE(&quot;Dots&quot;)"/><Cell N="FillForegnd" V="#FF0000"/><Cell N="LinePattern" V="0"/><Section N="Geometry" IX="0"><Row T="MoveTo" IX="1"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="2"><Cell N="X" V="3"/><Cell N="Y" V="0"/></Row><Row T="LineTo" IX="3"><Cell N="X" V="3"/><Cell N="Y" V="2"/></Row><Row T="LineTo" IX="4"><Cell N="X" V="0"/><Cell N="Y" V="2"/></Row><Row T="LineTo" IX="5"><Cell N="X" V="0"/><Cell N="Y" V="0"/></Row></Section>"##;
    PageSpec { sheet: Some(sheet.to_owned()), ..PageSpec::new(1, "Page-1").shapes(&shape(1, frame)) }
}

fn attribute<'a>(text: &'a str, name: &str) -> &'a str {
    let key = format!("{name}=\"");
    let start = text.find(&key).unwrap_or_else(|| panic!("no {name} in the styles")) + key.len();
    let end = start + text[start..].find('"').unwrap_or_else(|| panic!("unterminated {name}"));
    &text[start..end]
}

fn length_inches(text: &str, name: &str) -> f64 {
    let raw = attribute(text, name);
    let cut = raw.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(raw.len());
    let number: f64 = raw[..cut].parse().unwrap_or_else(|_| panic!("{name}: {raw}"));
    number
        * match &raw[cut..] {
            "in" => 1.0,
            "cm" => 1.0 / 2.54,
            "mm" => 1.0 / 25.4,
            "pt" => 1.0 / 72.0,
            "pc" => 1.0 / 6.0,
            other => panic!("{name}: {other}"),
        }
}

#[test]
fn the_odg_tile_picture_of_a_letter_page_pattern_has_the_circles_size() {
    let bytes = VsdxBuilder::new().master(letter_master()).page(letter_page()).build();
    let dir = Dir::new();
    let opened = dir.write("case.vsdx", &bytes);
    let mut s = Session::isolated();
    run(&mut s, "file.open", json!({"path": opened}));
    run(&mut s, "file.save_as", json!({"path": dir.path("case.odg")}));
    let odg = std::fs::read(dir.path("case.odg")).expect("the saved .odg");
    let styles = part_of(&odg, "content.xml");
    let width = length_inches(&styles, "draw:fill-image-width");
    let height = length_inches(&styles, "draw:fill-image-height");
    assert!((width - 0.25).abs() < 1.0e-4, "the tile's width is the circle's: {width} inch");
    assert!((height - 0.25).abs() < 1.0e-4, "the tile's height is the circle's: {height} inch");
}
