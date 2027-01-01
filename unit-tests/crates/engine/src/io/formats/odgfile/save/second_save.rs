//! **A session saves a large drawing into its `.odg` file again and again**, in memory that holds the drawing once beside what the session holds. The drawing is a page of outlines of many points, so that
//! one model of it is nearly all that a save holds. A save that reads the whole file beside the drawing holds two: there is no room for it, and the file is written whole again or the save is refused.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use diacraft_doc::{Cell, CellName, Document, Row, Section, Shape, Value};
use serde_json::json;

use crate::Session;
use crate::odgfile::hold::Sizer;
use crate::tally::io::set_memory_override;

/// The outlines of the page, and the points of each.
pub(super) const OUTLINES: u32 = 200;
const POINTS: u32 = 40;

/// A scratch folder, removed on drop.
pub(super) struct Dir(PathBuf);

impl Dir {
    pub(super) fn new() -> Dir {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let dir = std::env::temp_dir().join(format!("diacraft-engine-second-save-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir_all(&dir).unwrap();
        Dir(dir)
    }

    pub(super) fn path(&self) -> String {
        self.0.join("outlines.odg").to_str().unwrap().to_owned()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// An outline of [`POINTS`] corners, each at a share of the shape's size that no other outline has.
pub(super) fn outline(id: u32) -> Shape {
    let mut shape = Shape::new(id);
    let sheet = Arc::make_mut(&mut shape.sheet);
    let (x, y) = (1.0 + f64::from(id % 16) * 0.4, 1.0 + f64::from(id / 16) * 0.4);
    for (name, value) in [("PinX", x), ("PinY", y), ("Width", 0.3), ("Height", 0.3), ("LocPinX", 0.15), ("LocPinY", 0.15)] {
        sheet.cells.insert(CellName::new(name), Cell::constant(Value::from_number(value).unwrap()).with_unit("IN"));
    }
    let mut geometry = Section::new("Geometry", Some(0));
    for point in 0..=POINTS {
        let kind = if point == 0 { "MoveTo" } else { "LineTo" };
        let mut row = Row { row_type: Some(Arc::from(kind)), ix: Some(point + 1), ..Row::default() };
        let share = |step: u32| f64::from((point * step + id * 7) % 1_000) / 1_000.0;
        for (name, size, share) in [("X", "Width", share(41)), ("Y", "Height", share(173))] {
            let cell = Cell::with_formula(&format!("{size}*{share}"), Value::from_number(0.3 * share));
            row.cells.insert(CellName::new(name), cell.with_unit("IN"));
        }
        geometry.rows.push(Arc::new(row));
    }
    sheet.sections.push(Arc::new(geometry));
    shape
}

/// A session with a new drawing of [`OUTLINES`] outlines, saved at `path`.
fn new_drawing(path: &str) -> Session {
    let mut s = Session::isolated();
    s.execute("file.new", &json!({})).unwrap();
    s.edit("Test edit", |doc: &mut Document| {
        let page = Arc::make_mut(doc.pages.get_mut(0).unwrap());
        for id in 1..=OUTLINES {
            page.shapes.push(Arc::new(outline(id)));
        }
        Ok(())
    })
    .unwrap();
    s.execute("file.save_as", &json!({ "path": path })).unwrap_or_else(|e| panic!("the first save: {e}"));
    s
}

/// A session with the drawing that [`new_drawing`] saves, opened from its file.
fn opened_drawing(path: &str) -> Session {
    drop(new_drawing(path));
    let mut s = Session::isolated();
    s.execute("file.open", &json!({ "path": path })).unwrap();
    s
}

/// The memory that holds one model of the drawing in the file at `path`, all that a save has beside it, and half of a model to spare. The model is what a read of the file says it costs, and what stands
/// beside it is counted from the sizes of the file.
fn room_for_one_model(path: &str) -> u64 {
    let bytes = std::fs::read(path).unwrap();
    let (_, report) = diacraft_odg::read(&bytes, &diacraft_odg::Limits::default()).unwrap();
    let cost = report.index.read_cost();
    let file = bytes.len() as u64;
    let beside = cost.transient_bytes() + 3 * (cost.inflated_bytes + file) + 256 * u64::from(OUTLINES);
    assert!(cost.model_bytes() > 2 * beside, "one model is most of what a save holds: {} beside {beside}", cost.model_bytes());
    cost.model_bytes() / 2 * 3 + beside
}

/// What the shapes of the drawing hold: the shapes of a new drawing stay in the session beside the copies that a save is given.
fn own_shapes(s: &Session) -> u64 {
    let mut sizer = Sizer::default();
    s.document().unwrap().pages.iter().flat_map(|page| page.shapes.iter()).map(|shape| sizer.shape(shape)).sum()
}

/// Moves a shape and saves into the file, five times, each time another shape, in `room` bytes of memory for the save (all it may have for `None`). The file opened after that has each shape where the
/// session has it. Each save changes the file in place.
#[track_caller]
fn save_five_times(s: &mut Session, path: &str, room: Option<u64>) {
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    for turn in 1..=5u32 {
        s.execute("shape.move", &json!({ "page": page, "ids": [turn * 9], "dx": 0.25, "dy": 0.5, "snap": false })).unwrap();
        set_memory_override(room);
        let said = s.execute("file.save", &json!({}));
        set_memory_override(None);
        let said = said.unwrap_or_else(|e| panic!("save {turn}: {e}"));
        // A file that DiaCraft wrote is written whole from the drawing when there is no room to change it in place, and the save says so: that save is made, and is not the one meant here.
        assert!(!said["warnings"].to_string().contains("written whole from the drawing"), "save {turn} changes the file in place: {said}");
    }
    let mut again = Session::isolated();
    again.execute("file.open", &json!({ "path": path })).unwrap();
    let (made, read) = (places(s), places(&again));
    assert_eq!(made.len(), read.len());
    for (a, b) in made.iter().zip(&read) {
        assert!((a.0 - b.0).abs() < 1e-4 && (a.1 - b.1).abs() < 1e-4, "{a:?} against {b:?}");
    }
}

/// The pins of the shapes of the first page.
fn places(s: &Session) -> Vec<(f64, f64)> {
    let pin = |shape: &Shape, name: &str| shape.sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).unwrap();
    s.document().unwrap().pages.get(0).unwrap().shapes.iter().map(|shape| (pin(shape, "PinX"), pin(shape, "PinY"))).collect()
}

/// Each save finds the room to change the file in place.
#[test]
fn a_drawing_is_saved_five_times_in_a_session() {
    let dir = Dir::new();
    let mut s = opened_drawing(&dir.path());
    let room = room_for_one_model(&dir.path());
    save_five_times(&mut s, &dir.path(), Some(room));
}

/// The same for a drawing that the session made and saved first: its shapes are the session's own, and the save is given copies of them.
#[test]
fn a_new_drawing_is_saved_again_after_each_change() {
    let dir = Dir::new();
    let mut s = new_drawing(&dir.path());
    let room = room_for_one_model(&dir.path()) + own_shapes(&s);
    save_five_times(&mut s, &dir.path(), Some(room));
}

/// The same saves where the memory holds both models: nothing but the memory refuses one of them.
#[test]
fn the_same_saves_are_made_when_the_memory_holds_two_models() {
    let dir = Dir::new();
    let mut s = opened_drawing(&dir.path());
    save_five_times(&mut s, &dir.path(), None);
    let mut s = new_drawing(&dir.path());
    save_five_times(&mut s, &dir.path(), None);
}
