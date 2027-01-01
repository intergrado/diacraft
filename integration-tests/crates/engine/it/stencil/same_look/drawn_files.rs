//! The masters whose picture is a file of `assets/stencil-art/`: a shape twice as wide and half as high shows the whole drawing still, and so does the shape that a `.vsdx`, a `.diacraft` or an `.odg` gives back.

use std::path::Path;

use diacraft_doc::{Owner, Resolver, ShapeRef};
use diacraft_engine::Session;
use diacraft_engine::stencil::{MasterSpec, builtin_stencil};
use diacraft_render::{Renderer, View, page_paper_size};
use serde_json::json;

use super::drawing::Drawing;
use super::reader::Reader;
use super::shell_and_office::Dropped;
use crate::draw::shapes::edit::id_of;
use crate::stencil::model::figure_scale::{drop_at, lengths_of};
use crate::stencil::store::stencil_open::Dir;

macro_rules! shards {
    ($($size:ident $file:ident $label:ident => $n:expr),* $(,)?) => {
        $(
            #[test]
            fn $size() {
                check_sizes($n);
            }

            #[test]
            fn $file() {
                check_files($n);
            }

            #[test]
            fn $label() {
                check_labels($n);
            }
        )*
    };
}

shards!(
    twice_as_wide_and_half_as_high_0 saved_and_opened_0 labelled_0 => 0,
    twice_as_wide_and_half_as_high_1 saved_and_opened_1 labelled_1 => 1,
    twice_as_wide_and_half_as_high_2 saved_and_opened_2 labelled_2 => 2,
    twice_as_wide_and_half_as_high_3 saved_and_opened_3 labelled_3 => 3,
    twice_as_wide_and_half_as_high_4 saved_and_opened_4 labelled_4 => 4,
    twice_as_wide_and_half_as_high_5 saved_and_opened_5 labelled_5 => 5,
);

/// The tests that share the files.
const SHARDS: usize = 6;

/// The most pixels of a picture of a page. Only the page that grows round a shipping container of its true size has more at 200 to the inch.
const MOST_PIXELS: f64 = 16.0e6;

/// A master with a file: its stencil, the master, and the text of the file.
struct Drawn {
    stencil: String,
    master: &'static MasterSpec,
    file: String,
}

/// The masters of the files dealt to shard `shard`. A report's master has a picture for its tile, and its drop makes a table and no shape of it.
fn drawn(shard: usize) -> Vec<Drawn> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../assets/stencil-art");
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .flat_map(|stencil| std::fs::read_dir(stencil.unwrap().path()).unwrap())
        .map(|file| file.unwrap().path())
        .collect();
    files.sort();
    let read = |path: &std::path::PathBuf| {
        let stencil = path.parent().and_then(Path::file_name).unwrap().to_str().unwrap().to_owned();
        let id = path.file_stem().unwrap().to_str().unwrap();
        let master = builtin_stencil(&stencil).and_then(|spec| spec.masters().iter().find(|master| master.id == id));
        Drawn { stencil, master: master.unwrap_or_else(|| panic!("no master {id}")), file: std::fs::read_to_string(path).unwrap() }
    };
    files
        .iter()
        .enumerate()
        .filter(|(at, _)| at % SHARDS == shard)
        .map(|(_, path)| read(path))
        .filter(|drawn| drawn.master.report().is_none())
        .collect()
}

fn picture(shape: &Dropped) -> Drawing {
    Reader::new(shape.session.document().unwrap(), &shape.shapes).drawing()
}

/// The drawings that keep their form as shares of the box: a family's follows its handles and its menu, and a square one the side it is as long as.
fn check_sizes(shard: usize) {
    let mut wrong = Vec::new();
    for Drawn { stencil, master, file } in drawn(shard) {
        if file.contains("data-goes=\"family\"") || file.contains("data-square=") {
            continue;
        }
        let name = master.id.strip_prefix(&format!("{stencil}.")).unwrap_or(master.id);
        let mut shape = Dropped::new(&stencil, name);
        let before = picture(&shape);
        for (cell, times) in [("Width", 2.0), ("Height", 0.5)] {
            let size = shape.cell(cell) * times;
            // A line's width is held by its two ends (`GUARD`), so the line is made longer in their place.
            if cell == "Width" && master.is_fixed_1d() && shape.holds(cell) {
                shape.run("shape.set_length", json!({"length": size}));
            } else {
                shape.run("sheet.set_cell", json!({"cell": cell, "formula": format!("{size} in")}));
            }
            assert!((shape.cell(cell) - size).abs() < 1e-6, "{}: {cell} is {}, not {size}", master.id, shape.cell(cell));
        }
        let after = picture(&shape);
        if before.strokes().is_empty() || !before.same_places(&after) {
            wrong.push(format!("{}: {} paths before and {} after, or in other places", master.id, before.strokes().len(), after.strokes().len()));
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

/// The pixels of the page of `shape`, at 200 to the inch, or as many as keep a large page within [`MOST_PIXELS`].
fn pixels(shape: &Dropped, renderer: &mut Renderer) -> Vec<u8> {
    let doc = shape.session.document().unwrap();
    let page = doc.pages.get(0).unwrap().id;
    let (width, height) = page_paper_size(doc, page).unwrap_or_else(|| panic!("{}: its page has no size", shape.name));
    let per_inch = (MOST_PIXELS / (width * height)).sqrt().min(200.0);
    let view = View::fit_page(doc, page, per_inch).unwrap_or_else(|| panic!("{}: no view of its page of {width} by {height} inches", shape.name));
    renderer.render(doc, page, &view).rgba_premul
}

/// A label typed on a drawn shape is seen whole: the words of a shape lie over its picture, though the picture is members. The same words are typed twice, on the shape as it drops and on
/// one whose picture is not shown, and most of their ink is there both times.
fn check_labels(shard: usize) {
    let mut renderer = Renderer::new();
    let mut wrong = Vec::new();
    for Drawn { stencil, master, .. } in drawn(shard) {
        let name = master.id.strip_prefix(&format!("{stencil}.")).unwrap_or(master.id);
        let mut inked = |hidden: bool| {
            let mut shape = Dropped::new(&stencil, name);
            let id = Resolver::new(shape.session.document().unwrap()).shape(&shape.shapes[0]).unwrap().id;
            if hidden {
                for (cell, formula) in [("FillPattern", "0"), ("LinePattern", "0")] {
                    shape.run("sheet.set_cell", json!({"cell": cell, "formula": formula}));
                }
            }
            shape.session.execute("shape.set_text", &json!({"id": id, "text": ""})).ok()?;
            let without = pixels(&shape, &mut renderer);
            shape.session.execute("shape.set_text", &json!({"id": id, "text": "MMMM"})).ok()?;
            let with = pixels(&shape, &mut renderer);
            Some(without.as_chunks::<4>().0.iter().zip(with.as_chunks::<4>().0).filter(|(a, b)| a != b).count())
        };
        // A shape whose words are locked takes none.
        let (Some(shown), Some(alone)) = (inked(false), inked(true)) else { continue };
        if shown == 0 || shown * 10 < alone * 6 {
            wrong.push(format!("{}: {shown} pixels of the label are seen of {alone}", master.id));
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

/// The shape on the first page of the file at `path`, opened in a session of its own.
fn opened(path: &str, name: &str) -> Dropped {
    let mut session = Session::isolated();
    session.execute("file.open", &json!({"path": path})).unwrap_or_else(|why| panic!("{name}: {why}"));
    let page = session.document().unwrap().pages.get(0).unwrap().id;
    Dropped { session, shapes: vec![ShapeRef::top(Owner::Page(page), 0)], name: name.to_owned() }
}

fn check_files(shard: usize) {
    let mut wrong = Vec::new();
    for Drawn { stencil, master, .. } in drawn(shard) {
        let name = master.id.strip_prefix(&format!("{stencil}.")).unwrap_or(master.id);
        let mut shape = Dropped::new(&stencil, name);
        let before = picture(&shape);
        let dir = Dir::new();
        for file in ["shape.vsdx", "shape.diacraft", "shape.odg"] {
            let path = dir.path(file);
            shape.session.execute("file.save_as", &json!({"path": path})).unwrap_or_else(|why| panic!("{}: {file}: {why}", master.id));
            let after = picture(&opened(&path, master.id));
            if before.strokes().is_empty() || !before.same_places(&after) {
                wrong.push(format!(
                    "{} in {file}: {} paths before and {} after, or in other places",
                    master.id,
                    before.strokes().len(),
                    after.strokes().len()
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "{} faults:\n{}", wrong.len(), wrong.join("\n"));
}

/// A drawn car is a group with words of its own, and none on drop. A label typed on it has a block as large on the paper of a scaled page as at the car's own scale.
#[test]
fn a_label_typed_on_a_drawn_car_has_its_block_at_every_scale() {
    for master in ["mid-size-2-dr-car", "mini-pickup", "mini-van", "police-car", "sport-utility-vehicle"] {
        let block = |k: f64| {
            let (mut session, dropped) = drop_at(k, &format!("crime-scene-outdoor.{master}"));
            let id = id_of(&dropped);
            session.execute("shape.set_text", &json!({"id": id, "text": "Seen by the second witness"})).unwrap();
            let lengths = lengths_of(session.document().unwrap(), id);
            (lengths["TxtWidth"] / k, lengths["TxtHeight"] / k)
        };
        let ((width, height), (far_width, far_height)) = (block(1.0), block(20.0));
        assert!(width > 0.0 && height > 0.0, "{master}: a block of {width} by {height}");
        assert!(
            (far_width / width - 1.0).abs() < 1e-3 && (far_height / height - 1.0).abs() < 1e-3,
            "{master}: {width} by {height} at its scale, {far_width} by {far_height} at 1:20"
        );
    }
}
