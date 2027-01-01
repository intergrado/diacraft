//! The twelve garden tile fill patterns of Garden Accessories: their sizes on a metric and a US page, the copies a filled rectangle
//! shows, the seam of two copies, the thin joints of their figures, the sweep of every fill pattern master and an old drawing that keeps
//! its old tile.

use std::sync::Arc;

use diacraft_color::Rgba;
use diacraft_doc::{CellAddr, CellName, Document, Owner, RawAttrs, Resolver, RowKey, Shape, ShapeRef, SheetRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, Units, ensure_master_in, find_master, find_master_in, stencils};
use diacraft_render::{Limits, Rendered, Renderer, SkipKind, TileColours, View, fill_tile_picture};
use diacraft_testkit::build::{DocBuilder, PageBuilder, ShapeBuilder};
use serde_json::json;

use crate::draw::shapes::edit::doc;
use crate::run;

/// The pixels to the inch of the frames that look for the tile's marks.
const PPI: f64 = 100.0;

/// The twelve garden tiles, their ids and their sizes on paper in inches: the order of the ids.
const TILES: [(&str, f64, f64); 12] = [
    ("garden-accessories.brick-pathway-five", 0.75, 0.375),
    ("garden-accessories.brick-pathway-four", 0.75, 0.375),
    ("garden-accessories.brick-pathway-one", 0.75, 0.375),
    ("garden-accessories.brick-pathway-six", 0.75, 0.375),
    ("garden-accessories.brick-pathway-three", 0.75, 0.375),
    ("garden-accessories.brick-pathway-two", 0.75, 0.375),
    ("garden-accessories.cobblestone-pathway-four", 0.7458, 0.3833),
    ("garden-accessories.cobblestone-pathway-one", 0.75, 0.3125),
    ("garden-accessories.cobblestone-pathway-three", 0.75, 0.3542),
    ("garden-accessories.cobblestone-pathway-two", 0.75, 0.3262),
    ("garden-accessories.concrete-pathway-pattern", 0.75, 0.75),
    ("garden-accessories.grass-lawn-pattern", 0.75, 0.75),
];

fn rooted() -> DocBuilder {
    DocBuilder::new().root(|r| {
        r.cell("FillPattern", "1")
            .cell("FillForegnd", "1")
            .cell("FillBkgnd", "0")
            .cell("FillForegndTrans", "0")
            .cell("FillBkgndTrans", "0")
            .cell("LinePattern", "1")
            .cell("LineColor", "0")
            .cell("LineColorTrans", "0")
            .cell("LineWeight", "0.01")
            .cell("LineCap", "0")
            .cell("Rounding", "0")
            .cell("BeginArrow", "0")
            .cell("EndArrow", "0")
            .cell("BeginArrowSize", "2")
            .cell("EndArrowSize", "2")
            .cell("ShdwPattern", "0")
            .cell("ShapeShdwType", "0")
            .cell("ShapeShdwScaleFactor", "1")
            .cell("ShapeShdwOffsetX", "0")
            .cell("ShapeShdwOffsetY", "0")
            .cell("ShapeShdwShow", "2")
            .cell("FillGradientEnabled", "0")
            .cell("LineGradientEnabled", "0")
            .cell("RotateGradientWithShape", "1")
            .cell("DisplayMode", "2")
            .cell("LayerMember", "")
            .cell("VerticalAlign", "1")
            .cell("LeftMargin", "0")
            .cell("RightMargin", "0")
            .cell("TopMargin", "0")
            .cell("BottomMargin", "0")
            .cell("DefaultTabStop", "0.5")
            .cell("TextBkgnd", "0")
            .cell("TextBkgndTrans", "0")
    })
}

fn rect_shape(id: u32, x: f64, y: f64, w: f64, h: f64, pattern: &str) -> ShapeBuilder {
    let mut shape = ShapeBuilder::new(id)
        .cell("PinX", &x.to_string())
        .cell("PinY", &y.to_string())
        .cell("Width", &w.to_string())
        .cell("Height", &h.to_string())
        .cell("LocPinX", "0")
        .cell("LocPinY", "0")
        .cell("Angle", "0")
        .cell("FlipX", "0")
        .cell("FlipY", "0")
        .formula("FillPattern", &format!("USE(\"{pattern}\")"), "254")
        .cell("FillForegnd", "#FF0000")
        .cell("FillBkgnd", "#0000FF")
        .cell("FillForegndTrans", "0")
        .cell("FillBkgndTrans", "0")
        .cell("LinePattern", "0");
    let points = [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h), (0.0, 0.0)];
    for (i, (px, py)) in points.into_iter().enumerate() {
        let key = RowKey::Ix(u32::try_from(i).unwrap());
        let kind = if i == 0 { "MoveTo" } else { "LineTo" };
        shape = shape.row_type("Geometry", Some(0), key.clone(), kind);
        shape = shape.row_cell("Geometry", Some(0), key.clone(), "X", &px.to_string());
        shape = shape.row_cell("Geometry", Some(0), key, "Y", &py.to_string());
    }
    shape
}

/// A document of a 4 by 4 inch page at scale 1 : `scale`, with a 2 by 1.5 inch rectangle from (1, 1) to (3, 2.5) filled with `spec`'s
/// pattern, over a red first colour and a blue second one. It holds the pattern master too.
fn patterned_document(spec: &MasterSpec, units: Units, scale: f64) -> (Document, u32) {
    let page = PageBuilder::new()
        .cell("PageWidth", &(4.0 * scale).to_string())
        .cell("PageHeight", &(4.0 * scale).to_string())
        .cell("PageScale", "1")
        .cell("DrawingScale", &scale.to_string())
        .shape(rect_shape(1, scale, scale, 2.0 * scale, 1.5 * scale, spec.name));
    let mut doc = rooted().page(1, page).build();
    let made = ensure_master_in(&mut doc, spec, units).unwrap_or_else(|e| panic!("{}: {e:?}", spec.id));
    (doc, made)
}

fn number_in(doc: &Document, sheet: &SheetRef, name: &str) -> f64 {
    Resolver::new(doc).resolve(sheet, &CellAddr::direct(name)).and_then(|found| found.value.cell?.value.as_ref()?.number()).unwrap_or(0.0)
}

fn tile_size(doc: &Document, made: u32) -> (f64, f64) {
    let master = doc.master(made).unwrap_or_else(|| panic!("no master {made}"));
    let name = master.unique_id.as_deref().or(master.name_u.as_deref()).unwrap_or("");
    let colours = TileColours { first: Rgba::rgb(255, 0, 0), second: Rgba::rgb(0, 0, 255) };
    let picture =
        fill_tile_picture(doc, name, 200, colours).unwrap_or_else(|| panic!("{} has no tile picture", master.name_u.as_deref().unwrap_or("?")));
    (picture.width, picture.height)
}

fn render(doc: &Document, ppi: f64) -> Rendered {
    let view = View::fit_page(doc, 1, ppi).expect("the page has a size");
    let mut renderer = Renderer::new();
    renderer.set_limits(Limits::unlimited_time());
    renderer.render(doc, 1, &view)
}

/// Whether the paper rectangle [x0, x1] by [y0, y1] holds first-colour ground and second-colour marks.
fn band_colours(rendered: &Rendered, ppi: f64, x0: f64, x1: f64, y0: f64, y1: f64) -> (bool, bool) {
    let width = usize::try_from(rendered.width).unwrap_or(usize::MAX);
    let page_h = f64::from(rendered.height) / ppi;
    let (mut red, mut blue) = (false, false);
    for (i, [r, g, b, a]) in rendered.rgba_premul.as_chunks::<4>().0.iter().enumerate() {
        if width == 0 || *a < 200 {
            continue;
        }
        let (col, row) = (i % width, i / width);
        let (Ok(col), Ok(row)) = (u32::try_from(col), u32::try_from(row)) else { continue };
        let (x, y) = ((f64::from(col) + 0.5) / ppi, page_h - (f64::from(row) + 0.5) / ppi);
        if x < x0 || x > x1 || y < y0 || y > y1 {
            continue;
        }
        red |= *r > 180 && *b < 60;
        blue |= *b > 20 && *r < 240 && *g < 240;
        if red && blue {
            break;
        }
    }
    (red, blue)
}

#[test]
fn the_garden_tiles_have_their_table_sizes_and_show_three_copies_across_two_inches() {
    for &(id, want_w, want_h) in &TILES {
        let spec = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        for units in [Units::Metric, Units::Us] {
            let (doc, made) = patterned_document(spec, units, 1.0);
            let (w, h) = tile_size(&doc, made);
            assert!(
                (w - want_w).abs() < 1.0e-4 && (h - want_h).abs() < 1.0e-4,
                "{id} on a {units:?} page: the tile is {w} by {h} in, and the table says {want_w} by {want_h} in"
            );
            assert_eq!((2.0 / w).ceil(), 3.0, "{id}: a 2 in box across a {w} in tile takes three copies");
            for scale in [1.0, 50.0, 100.0, 200.0] {
                let (doc, _) = patterned_document(spec, units, scale);
                let rendered = render(&doc, PPI);
                let skipped = rendered.count(SkipKind::CustomPattern);
                assert_eq!(skipped, 0, "{id} on a {units:?} page at 1:{scale}: {:?}", rendered.skipped);
                let (red, blue) = band_colours(&rendered, PPI, 1.0 + 2.0 * w + 0.05, 2.95, 1.05, 2.45);
                assert!(red, "{id} on a {units:?} page at 1:{scale}: the last cut copy has no first-colour ground");
                assert!(blue, "{id} on a {units:?} page at 1:{scale}: the last cut copy has no second-colour marks");
            }
        }
    }
}

#[test]
fn the_garden_tiles_write_the_next_ordinals_of_series_847() {
    for (at, &(id, _, _)) in TILES.iter().enumerate() {
        let spec = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let ordinal = u16::try_from(49 + at).unwrap();
        let want = format!("{{D1AC034F-0000-4000-8000-{ordinal:012X}}}");
        for units in [Units::Metric, Units::Us] {
            let mut doc = Document::empty();
            let made = ensure_master_in(&mut doc, spec, units).unwrap_or_else(|e| panic!("{id}: {e:?}"));
            let got = doc.master(made).and_then(|m| m.raw.get("BaseID")).unwrap_or_default().to_owned();
            assert_eq!(got, want, "{id} on a {units:?} page");
        }
    }
}

#[test]
fn the_garden_tiles_have_thin_joints_and_a_ground_without_a_border() {
    for &(id, _, _) in &TILES {
        let spec = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let mut doc = rooted().build();
        let made = ensure_master_in(&mut doc, spec, Units::Metric).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        let master = doc.master(made).unwrap_or_else(|| panic!("{id}: no master"));
        let shape = master.shapes.get(0).unwrap_or_else(|| panic!("{id}: no shape"));
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(made), 0));
        let weight = number_in(&doc, &sheet, "LineWeight") * 72.0;
        assert!((0.49..=1.01).contains(&weight), "{id}: its marks are {weight} pt wide");
        let ground = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Geometry").unwrap_or_else(|| panic!("{id}: no ground path"));
        let no_line = ground.cells.get(&CellName::new("NoLine")).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
        assert_eq!(no_line, 1.0, "{id}: its ground fill draws a border line");
    }
}

fn row_point(row: &diacraft_doc::Row) -> Option<(f64, f64)> {
    let get = |name: &str| row.cells.get(&CellName::new(name)).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number);
    Some((get("X")?, get("Y")?))
}

/// The open paths of a master's stroked geometry: each from where it begins to where it ends, in its drawing units.
fn open_paths(shape: &Shape) -> Vec<((f64, f64), (f64, f64))> {
    let mut paths = Vec::new();
    for section in shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry") {
        let no_line = section.cells.get(&CellName::new("NoLine")).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap_or(0.0);
        if no_line == 1.0 {
            continue;
        }
        let mut start: Option<(f64, f64)> = None;
        let mut last: Option<(f64, f64)> = None;
        for row in &section.rows {
            let Some(point) = row_point(row) else { continue };
            match row.row_type.as_deref() {
                Some("MoveTo") => {
                    if let (Some(s), Some(e)) = (start.take(), last.take())
                        && ((s.0 - e.0).abs() > 1.0e-12 || (s.1 - e.1).abs() > 1.0e-12)
                    {
                        paths.push((s, e));
                    }
                    start = Some(point);
                    last = Some(point);
                }
                Some("LineTo") => last = Some(point),
                _ => {}
            }
        }
        if let (Some(s), Some(e)) = (start, last)
            && ((s.0 - e.0).abs() > 1.0e-12 || (s.1 - e.1).abs() > 1.0e-12)
        {
            paths.push((s, e));
        }
    }
    paths
}

fn near(a: f64, b: f64, tol: f64) -> bool {
    (a - b).abs() <= tol
}

#[test]
fn two_copies_of_each_garden_tile_join_without_a_seam_at_all_four_sides() {
    for &(id, _, _) in &TILES {
        let spec = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
        let mut doc = rooted().build();
        let made = ensure_master_in(&mut doc, spec, Units::Metric).unwrap_or_else(|e| panic!("{id}: {e:?}"));
        let master = doc.master(made).unwrap_or_else(|| panic!("{id}: no master"));
        let shape = master.shapes.get(0).unwrap_or_else(|| panic!("{id}: no shape"));
        let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(made), 0));
        let (width, height) = (number_in(&doc, &sheet, "Width"), number_in(&doc, &sheet, "Height"));
        let tol = 1.0e-6 * width.max(height).max(1.0);
        let paths = open_paths(shape);
        for &(_start, end) in &paths {
            if near(end.0, width, tol) {
                let found = paths.iter().any(|&(s, _)| near(s.0, 0.0, tol) && near(s.1, end.1, tol));
                assert!(found, "{id}: a path ends on the right edge at height {} and none begins on the left edge there", end.1);
            }
            if near(end.1, height, tol) {
                let found = paths.iter().any(|&(s, _)| near(s.1, 0.0, tol) && near(s.0, end.0, tol));
                assert!(found, "{id}: a path ends on the top edge at x {} and none begins on the bottom edge there", end.0);
            }
        }
    }
}

#[test]
fn the_fill_pattern_sweep_finds_every_unscaled_tile_at_least_0_02_in_and_its_rectangle_without_too_many_copies() {
    let mut checked = 0_usize;
    let mut seen: Vec<&str> = Vec::new();
    for stencil in stencils() {
        let listing = stencil.listing();
        let listed =
            listing.get("masters").and_then(|v| v.as_array()).into_iter().chain(listing.get("patterns").and_then(|v| v.as_array())).flatten();
        for row in listed {
            if row.get("pattern").and_then(|v| v.as_str()) != Some("fill") {
                continue;
            }
            let id = row.get("id").and_then(|v| v.as_str()).unwrap_or_else(|| panic!("a listed fill pattern has an id: {row}"));
            let spec = find_master_in(stencil, id).unwrap_or_else(|| panic!("{id}: listed and not found"));
            let (doc, made) = patterned_document(spec, Units::Metric, 1.0);
            let master = doc.master(made).unwrap_or_else(|| panic!("{id}: no master"));
            let scaled = master.pattern_flags.unwrap_or(0) & 0x4000 != 0;
            let name = master.unique_id.as_deref().or(master.name_u.as_deref()).unwrap_or("");
            let picture = fill_tile_picture(&doc, name, 200, TileColours { first: Rgba::rgb(255, 0, 0), second: Rgba::rgb(0, 0, 255) })
                .unwrap_or_else(|| panic!("{id}: no tile picture"));
            if !scaled {
                let longer = picture.width.max(picture.height);
                assert!(longer >= 0.02, "{id}: its unscaled tile's longer side is {longer} in, under 0.02 in");
            }
            let rendered = render(&doc, 50.0);
            let skipped = rendered.count(SkipKind::CustomPattern);
            assert_eq!(skipped, 0, "{id}: a 2 by 1.5 in rectangle must take the tile without too many copies: {:?}", rendered.skipped);
            checked += 1;
            seen.push(stencil.id);
        }
    }
    assert!(checked > 0, "the sweep checked no fill pattern");
    for name in ["fill-patterns-scaled", "fill-patterns-unscaled", "garden-accessories"] {
        assert!(seen.contains(&name), "the sweep checked the fill patterns of {name}: {seen:?}");
    }
}

#[test]
fn an_old_drawing_keeps_its_garden_tile_and_picking_the_pattern_adds_the_new_one() {
    const OLD: &str = "{D1AC034F-0000-4000-8000-000000000021}";
    const NEW: &str = "{D1AC034F-0000-4000-8000-000000000033}";
    let id = "garden-accessories.brick-pathway-one";
    let spec = find_master(id).unwrap_or_else(|| panic!("no master {id}"));
    let mut s = crate::blank_session();
    run(&mut s, "stencil.open", json!({"id": "garden-accessories"}));
    run(&mut s, "shape.draw", json!({"page": 1, "tool": "rectangle", "points": [[1.0, 1.0], [3.0, 2.5]]}));
    run(&mut s, "shape.format", json!({"page": 1, "ids": [1], "fill_pattern_master": id}));
    let old_id = doc(&s).masters.iter().find(|m| m.name_u.as_deref() == Some(spec.name)).unwrap_or_else(|| panic!("the pattern master is added")).id;
    s.edit("Old garden tile", |d| {
        for at in 0..d.masters.len() {
            if let Some(master) = d.masters.get_mut(at)
                && master.id == old_id
            {
                let pairs =
                    master.raw.iter().map(|(name, value)| (name.to_owned(), if name == "BaseID" { OLD.to_owned() } else { value.to_owned() }));
                Arc::make_mut(master).raw = RawAttrs::from_pairs(pairs.collect::<Vec<_>>());
            }
        }
        Ok(())
    })
    .unwrap();
    let dir = crate::stencil::store::stencil_open::Dir::new();
    let path = dir.path("old-garden.diacraft");
    run(&mut s, "file.save_as", json!({"path": path}));
    let mut opened = Session::isolated();
    run(&mut opened, "file.open", json!({"path": path}));
    run(&mut opened, "stencil.open", json!({"id": "garden-accessories"}));
    let kept =
        doc(&opened).masters.iter().find(|m| m.raw.get("BaseID") == Some(OLD)).unwrap_or_else(|| panic!("the old drawing keeps the master {OLD}"));
    assert_eq!(kept.id, old_id);
    assert_eq!(kept.pattern_flags, Some(4));
    run(&mut opened, "shape.format", json!({"page": 1, "ids": [1], "fill_pattern_master": id}));
    let after = doc(&opened);
    let masters: Vec<String> = after.masters.iter().filter_map(|m| m.raw.get("BaseID").map(str::to_owned)).collect();
    let new_master = after
        .masters
        .iter()
        .find(|m| m.raw.get("BaseID") == Some(NEW))
        .unwrap_or_else(|| panic!("picking the pattern adds the master {NEW} beside the old one; the drawing holds {masters:?}"));
    assert!(after.masters.iter().any(|m| m.raw.get("BaseID") == Some(OLD)), "the old master stays beside the new one");
    let shape = after.find_shape(Owner::Page(1), 1).and_then(|at| after.shape(&at)).unwrap_or_else(|| panic!("the rectangle remains"));
    let formula = shape.sheet.cell("FillPattern").and_then(|c| c.formula.text()).unwrap_or_default().to_owned();
    let name = new_master.name_u.as_deref().unwrap_or_default();
    let unique = new_master.unique_id.as_deref().unwrap_or_default();
    assert!(
        formula == format!("USE(\"{name}\")") || formula == format!("USE({unique})"),
        "the rectangle takes the new master: {formula} does not name {name} or {unique}"
    );
}
