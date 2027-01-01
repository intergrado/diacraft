//! A drawing that 0.3.0 saved (`saved-by-0.3.0.diacraft`, made by that program from `saved-by-0.3.0-steps.jsonl`), edited twice: as it was saved, and with former identities for all of its
//! masters. The numbers are what 0.3.0 gives for the same edits. `saved-by-0.2.8.diacraft` holds the two masters whose identities 0.2.8 wrote and 0.3.0 did not.

use diacraft_doc::{CellAddr, Owner, RowKey, SectionKey};
use diacraft_engine::Session;
use diacraft_engine::draw::text_view;
use diacraft_engine::test_support::former_identities::{Declared, known};
use serde_json::{Value, json};

use super::{FORMER, NEAR, WRITTEN, base_id_of, base_ids, change_identities, near, number, own_formula, renew_masters, row_number, sheet_of, value};
use crate::run;
use crate::support::native_common::{Dir, opened};

const DRAWING: &[u8] = include_bytes!("saved-by-0.3.0.diacraft");
const DRAWING_0_2_8: &[u8] = include_bytes!("saved-by-0.2.8.diacraft");

/// The pages of the drawing.
const WALLS: u32 = 1;
const DIMENSIONS: u32 = 2;
const TIMELINE: u32 = 3;
const SIGNAL_LINES: u32 = 4;
const MENUS: u32 = 5;
const BPMN: u32 = 6;
const NOTES: u32 = 7;

/// Each wall of the first page, the door or window in it, and how far up the page it stands, in inches of the paper.
const HOSTED: [(u32, u32, f64, &str); 4] =
    [(1, 2, 9.0, "Uneven"), (3, 4, 7.0, "Opposing"), (5, 6, 5.0, "Sliding glass"), (7, 8, 3.0, "Glider window")];

/// Drawing inches to an inch of the paper on the page of the walls.
const SCALE: f64 = 100.0;

/// The masters of the drawing the tests edit.
#[derive(Clone, Copy, Debug)]
enum Masters {
    /// As 0.3.0 saved them.
    Saved,
    /// Each with a former identity.
    Former,
}

/// The drawing, open. The folder and the identities the table was told of go with it.
struct Old {
    s: Session,
    _dir: Dir,
    _told: Vec<Declared>,
}

impl Old {
    fn open(masters: Masters) -> Old {
        let dir = Dir::new();
        let mut s = opened(&dir.write("old.diacraft", DRAWING));
        let told = match masters {
            Masters::Saved => Vec::new(),
            Masters::Former => renew_masters(&mut s),
        };
        Old { s, _dir: dir, _told: told }
    }

    /// Chooses the row `row` of the menu of the shape `id`.
    fn choose(&mut self, page: u32, id: u32, row: &str) -> Value {
        run(&mut self.s, "shape.run_action", json!({"page": page, "id": id, "row": row}))
    }

    /// The text the first field of the shape `id` shows.
    fn field(&self, page: u32, id: u32) -> String {
        let view = text_view(self.s.document().unwrap(), page, id).unwrap_or_else(|| panic!("no text of {id}"));
        view.fields.first().unwrap_or_else(|| panic!("{id} shows no field")).text.clone()
    }

    /// The stretches along its length that the wall `wall` draws of its own outline, each from its left to its right end, in inches of the drawing from the page's left edge. `None`
    /// for a wall that draws its master's closed band.
    fn stretches(&self, wall: u32) -> Option<Vec<(f64, f64)>> {
        let doc = self.s.document().unwrap();
        let shape = doc.shape(&doc.find_shape(Owner::Page(WALLS), wall).unwrap()).unwrap();
        // The master draws its band in the first two sections; an outline of the wall's own is the one after them.
        let section = shape.sheet.section(&SectionKey::new("Geometry", Some(2)))?;
        let left = number(&self.s, WALLS, wall, "BeginX");
        let at =
            |row: &diacraft_doc::Row, cell: &str| row.cells.get(cell).and_then(|c| c.value.as_ref()).and_then(diacraft_doc::Value::number).unwrap();
        let mut found = Vec::new();
        let mut pen = None;
        for row in section.rows.iter() {
            let to = (left + at(row, "X"), at(row, "Y"));
            if let (Some((x, y)), Some("LineTo")) = (pen, row.row_type.as_deref())
                && f64::abs(y - to.1) <= NEAR
            {
                found.push((f64::min(x, to.0), f64::max(x, to.0)));
            }
            pen = Some(to);
        }
        Some(found)
    }

    /// Whether the wall `wall` draws a line along itself at `x`.
    fn is_drawn_at(&self, wall: u32, x: f64) -> bool {
        self.stretches(wall).is_none_or(|stretches| stretches.iter().any(|(from, to)| *from < x && x < *to))
    }

    /// Holds the wall `wall` to an opening as wide as `hosted`, where that stands.
    fn assert_open(&self, wall: u32, hosted: u32, what: &str) {
        let (middle, half) = (number(&self.s, WALLS, hosted, "PinX"), number(&self.s, WALLS, hosted, "Width") / 2.0);
        for x in [middle - half + 1.0, middle, middle + half - 1.0] {
            assert!(!self.is_drawn_at(wall, x), "{what}: the wall is drawn at {x}, behind {hosted}: {:?}", self.stretches(wall));
        }
        for x in [middle - half - 1.0, middle + half + 1.0] {
            assert!(self.is_drawn_at(wall, x), "{what}: the wall is not drawn at {x}, beside {hosted}: {:?}", self.stretches(wall));
        }
        assert!(
            own_formula(&self.s, WALLS, hosted, &CellAddr::direct("PinX")).contains(&format!("Sheet.{wall}!")),
            "{what}: {hosted} is held by the wall"
        );
    }
}

/// Runs `check` on the drawing with its masters as they were saved, and with former identities.
fn both(check: impl Fn(&mut Old, &str)) {
    for masters in [Masters::Saved, Masters::Former] {
        check(&mut Old::open(masters), &format!("{masters:?}"));
    }
}

// ---- what a shape on the page is and does -----------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_wall_stays_open_behind_an_old_door_or_window_when_the_wall_or_the_door_moves() {
    both(|old, masters| {
        for (wall, hosted, y, name) in HOSTED {
            let what = format!("{masters}, {name}");
            old.assert_open(wall, hosted, &format!("{what} as saved"));
            run(&mut old.s, "shape.set_end", json!({"page": WALLS, "id": wall, "end": "end", "x": 6.0, "y": y}));
            near(number(&old.s, WALLS, wall, "Width"), 5.0 * SCALE, &format!("{what}: the wall is longer"));
            old.assert_open(wall, hosted, &format!("{what} after the wall's end moved"));
            let was = number(&old.s, WALLS, hosted, "PinX") - number(&old.s, WALLS, hosted, "Width") / 2.0;
            run(&mut old.s, "shape.move", json!({"page": WALLS, "ids": [hosted], "dx": 0.5, "dy": 0.0}));
            near(number(&old.s, WALLS, hosted, "PinX"), 3.5 * SCALE, &format!("{what}: it moved along the wall"));
            old.assert_open(wall, hosted, &format!("{what} after it moved along the wall"));
            assert!(old.is_drawn_at(wall, was + 1.0), "{what}: the wall is closed again where it stood");
        }
    });
}

/// The engineering dimension is 10 mm long and the architectural one an inch. Their fields are worked out again with every other of the page, whatever master a shape has.
#[test]
fn the_number_of_an_old_dimension_follows_the_units_of_its_page() {
    both(|old, masters| {
        assert_eq!([old.field(DIMENSIONS, 1), old.field(DIMENSIONS, 2)], ["0.39", "1.00"], "{masters}: in inches, as saved");
        run(&mut old.s, "page.units", json!({"page": DIMENSIONS, "units": "CM"}));
        assert_eq!([old.field(DIMENSIONS, 1), old.field(DIMENSIONS, 2)], ["1.00", "2.54"], "{masters}: in centimetres");
    });
}

/// The timeline runs from 1 January to 31 December 2026 and is given another year: 364 days become 729.
#[test]
fn old_milestones_intervals_and_marks_go_to_their_dates_when_their_timeline_ends_later() {
    const TIMELINE_SHAPE: u32 = 1;
    let riders =
        [(38, "Diamond milestone"), (42, "Synchronized milestone"), (46, "Today marker"), (50, "Block interval"), (54, "Synchronized interval")];
    both(|old, masters| {
        // The timeline begins past the left edge of its page, which grows there with the edit and carries everything on it.
        let begin = |s: &Session| number(s, TIMELINE, TIMELINE_SHAPE, "BeginX");
        let places = |s: &Session| riders.map(|(id, _)| number(s, TIMELINE, id, "PinX") - begin(s));
        let held = begin(&old.s);
        let was = places(&old.s);
        run(&mut old.s, "timeline.configure", json!({"page": TIMELINE, "id": TIMELINE_SHAPE, "finish": "2027-12-31"}));
        for (((id, name), was), is) in riders.iter().zip(was).zip(places(&old.s)) {
            near(is, was * 364.0 / 729.0, &format!("{masters}, {name} ({id}): how far along the timeline it stands"));
        }
        near(
            number(&old.s, TIMELINE, 42, "PinX") - begin(&old.s) + held,
            1.740_513_917_24,
            &format!("{masters}: where 0.3.0 puts the synchronized milestone"),
        );
        near(number(&old.s, TIMELINE, 54, "Width"), 1.120_508_084_64, &format!("{masters}: how long 0.3.0 draws the synchronized interval"));
    });
}

/// The timeline is 364 days long, from 1 January to 31 December 2026, and the milestone is on 1 July.
#[test]
fn an_old_timeline_shows_its_dates_in_another_form_and_an_old_milestone_takes_the_date_of_its_place() {
    const TIMELINE_SHAPE: u32 = 1;
    const MILESTONE: u32 = 38;
    /// What the caption of the milestone says.
    fn caption(s: &Session) -> String {
        let doc = s.document().unwrap();
        let group = doc.shape(&doc.find_shape(Owner::Page(TIMELINE), MILESTONE).unwrap()).unwrap();
        let text = group.children.iter().next_back().unwrap().text.as_ref().unwrap();
        text.parts.iter().filter_map(|part| if let diacraft_doc::TextPart::Chars(chars) = part { Some(&**chars) } else { None }).collect()
    }
    both(|old, masters| {
        assert!(caption(&old.s).contains("1 Jul 2026"), "{masters}: {}", caption(&old.s));
        run(&mut old.s, "timeline.configure", json!({"page": TIMELINE, "id": TIMELINE_SHAPE, "date_format": "yyyy-MM-dd"}));
        assert!(caption(&old.s).contains("2026-07-01"), "{masters}: {}", caption(&old.s));
        let ends = ["BeginX", "EndX"].map(|cell| number(&old.s, TIMELINE, TIMELINE_SHAPE, cell));
        let month = (ends[1] - ends[0]) * 31.0 / 364.0;
        run(&mut old.s, "shape.move", json!({"page": TIMELINE, "ids": [MILESTONE], "dx": month, "dy": 0.0}));
        assert!(caption(&old.s).contains("2026-08-01"), "{masters}: moved by 31 days: {}", caption(&old.s));
        // Its marker stands where the old figure draws it.
        for row in ["AutomaticMilestonePosition", "MiddleMilestonePosition"] {
            let answer = old.s.execute("shape.run_action", &json!({"page": TIMELINE, "id": MILESTONE, "row": row}));
            let words = answer.map_or_else(|refused| refused.to_string(), |done| panic!("{masters}: {row} does something: {done}"));
            assert!(words.contains("cannot be chosen"), "{masters}: {row}: {words}");
        }
    });
}

/// The tag was dragged off the middle of the line: a route keeps its share of the way and its distance from the line. The points of an instrument face into it, and the new route leaves both
/// instruments outward, where the saved one ran through them.
#[test]
fn the_tag_of_an_old_signal_line_keeps_its_place_on_the_line_when_the_line_is_routed_again() {
    let pin = |old: &mut Old| {
        let block = run(&mut old.s, "text.block", json!({"page": SIGNAL_LINES, "id": 3}));
        (block["pin"][0].as_f64().unwrap(), block["pin"][1].as_f64().unwrap())
    };
    both(|old, masters| {
        let saved = pin(old);
        near(saved.0, 2.75, &format!("{masters}: the tag as saved"));
        near(saved.1, 7.0, &format!("{masters}: the tag as saved"));
        run(&mut old.s, "shape.move", json!({"page": SIGNAL_LINES, "ids": [2], "dx": 1.0, "dy": 0.0}));
        near(number(&old.s, SIGNAL_LINES, 3, "EndX"), 6.0, &format!("{masters}: the line follows the instrument"));
        let moved = pin(old);
        // The line goes up out of its begin, down beside it at x 2.3056 and round to its end from below: the tag has its share of that way, and stays half an inch to the left of it.
        near(moved.0, 2.805_610_236, &format!("{masters}: the tag"));
        near(moved.1, 5.766_074_251, &format!("{masters}: the tag"));
    });
}

// ---- its menu and its handles ------------------------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn the_menu_items_of_old_shapes_do_what_they_did() {
    // The page, the shape, the row of its menu, the cell it changes and what that holds before and after.
    let items = [
        (WALLS, 4, "ReverseInOutOpening", "FlipY", 0.0, 1.0),
        (WALLS, 2, "ReverseLeftRightOpening", "FlipX", 0.0, 1.0),
        (MENUS, 1, "FlipHorizontal", "FlipX", 0.0, 1.0),
        (MENUS, 3, "FlipWidth", "FlipX", 0.0, 1.0),
        (MENUS, 3, "FlipDepth", "FlipY", 0.0, 1.0),
    ];
    both(|old, masters| {
        for (page, id, row, cell, was, is) in items {
            assert_eq!(number(&old.s, page, id, cell), was, "{masters}: {cell} of {id} before {row}");
            assert_eq!(old.choose(page, id, row)["changed"], true, "{masters}: {row}");
            assert_eq!(number(&old.s, page, id, cell), is, "{masters}: {cell} of {id} after {row}");
        }
        assert_eq!(old.choose(SIGNAL_LINES, 3, "Row_1")["changed"], true, "{masters}: Hide Tag");
        assert_eq!(row_number(&old.s, SIGNAL_LINES, 3, "User", "PEHideTag"), 1.0, "{masters}: Hide Tag");
        for (id, row, cell) in [(14, "FlipDepth", "FlipV"), (15, "ShowTurningRadius", "ShowTurning"), (16, "FlipOrientation", "FlipH")] {
            let was = row_number(&old.s, NOTES, id, "User", cell);
            assert_eq!(old.choose(NOTES, id, row)["changed"], true, "{masters}: {row} of {id}");
            assert_eq!(row_number(&old.s, NOTES, id, "User", cell), 1.0 - was, "{masters}: {row} of {id} turns {cell} over");
        }
        assert_eq!(old.choose(MENUS, 4, "ThickRoad")["changed"], true, "{masters}: Thick Road");
        assert_eq!(row_number(&old.s, MENUS, 4, "User", "RoadSize"), 2.0, "{masters}: Thick Road");
    });
}

/// The twelve BPMN masters a drop puts on a page, each with a row of its menu and the Shape Data row it chooses in. (A drop of the Pool places no instance of its master.)
#[test]
fn the_menu_items_of_old_bpmn_shapes_do_what_they_did() {
    let items = [
        (1, "Service", "BpmnTaskType", "None", "Service"),
        (1, "CollapsedSubProcess", "BpmnActivityType", "Task", "Sub-Process"),
        (13, "Parallel", "BpmnGatewayType", "Exclusive", "Parallel"),
        (18, "Message", "BpmnTriggerOrResult", "None", "Message"),
        (25, "Terminate", "BpmnTriggerOrResult", "None", "Terminate"),
        (32, "Timer", "BpmnTriggerOrResult", "None", "Timer"),
        (39, "Task", "BpmnActivityType", "Sub-Process", "Task"),
        (51, "StandardLoop", "BpmnLoopType", "None", "Standard"),
        (52, "StandardLoop", "BpmnLoopType", "None", "Standard"),
        (64, "ConditionDefault", "BpmnConditionType", "None", "Default"),
        (65, "Association", "BpmnConnectingObjectType", "Message Flow", "Association"),
        (66, "DirectionOne", "BpmnDirection", "None", "One"),
        (67, "DirectionBoth", "BpmnDirection", "One", "Both"),
    ];
    both(|old, masters| {
        for (id, row, data, was, is) in items {
            let addr = CellAddr::in_row("Property", None, RowKey::name(data), "Value");
            let held = |old: &Old| {
                let doc = old.s.document().unwrap();
                value(doc, &sheet_of(doc, BPMN, id), &addr).map(|v| v.text().to_owned())
            };
            assert_eq!(held(old).as_deref(), Some(was), "{masters}: {data} of {id} before {row}");
            assert_eq!(old.choose(BPMN, id, row)["changed"], true, "{masters}: {row} of {id}");
            assert_eq!(held(old).as_deref(), Some(is), "{masters}: {data} of {id} after {row}");
        }
    });
}

/// The note of today stands its bracket on the side its menu names and grows with its words. The figure of 0.3.0 reads neither cell, so its items stay as they were: greyed.
#[test]
fn an_old_text_annotation_is_offered_no_item_that_its_figure_does_not_follow() {
    let rows = ["OrientTop", "OrientBottom", "OrientLeft", "OrientRight", "OrientAuto", "ResizeWithText"];
    both(|old, masters| {
        for row in rows {
            let answer = old.s.execute("shape.run_action", &json!({"page": NOTES, "id": 1, "row": row}));
            let words = answer.map_or_else(|refused| refused.to_string(), |done| panic!("{masters}: {row} of the old note does something: {done}"));
            assert!(words.contains("cannot be chosen"), "{masters}: {row}: {words}");
        }
        let new = run(&mut old.s, "shape.drop", json!({"page": NOTES, "master": "bpmn.text-annotation", "x": 7.0, "y": 9.0}));
        let new = u32::try_from(new["id"].as_u64().unwrap()).unwrap();
        assert_eq!(old.choose(NOTES, new, "OrientTop")["changed"], true, "{masters}: the note of today");
    });
}

/// 0.3.0 makes the Class of 2.5 in as much wider as the handle is dragged.
#[test]
fn the_width_handle_of_an_old_class_sets_its_width() {
    both(|old, masters| {
        let answer = run(&mut old.s, "shape.move_control", json!({"page": NOTES, "id": 2, "row": "Row_1", "dx": 0.21, "dy": 0.13}));
        assert_eq!(answer["law"], "uml-class.class", "{masters}: {answer}");
        near(number(&old.s, NOTES, 2, "Width"), 2.71, masters);
    });
}

#[test]
fn an_old_position_of_an_org_chart_becomes_a_manager_by_its_menu() {
    both(|old, masters| {
        assert_eq!(old.choose(NOTES, 10, "Manager")["changed"], true, "{masters}");
        let page = old.s.document().unwrap().page(NOTES).unwrap();
        let ids: Vec<u32> = page.shapes.iter().filter(|shape| shape.master.is_some()).map(|shape| shape.id).collect();
        let kinds: Vec<_> = ids.iter().filter_map(|id| known(&base_id_of(&old.s, NOTES, *id))).filter(|id| id.starts_with("orgchart.")).collect();
        assert_eq!(kinds, ["orgchart.manager"], "{masters}: the one card of the page");
    });
}

/// Synchronize Milestone on a milestone that follows another already changes nothing, so its tie is taken off first.
#[test]
fn an_old_milestone_is_synchronized_again_by_its_menu() {
    both(|old, masters| {
        run(&mut old.s, "sheet.set_cell", json!({"page": TIMELINE, "id": 42, "cell": "User.Follows", "formula": "0"}));
        assert_eq!(old.choose(TIMELINE, 42, "SynchronizeMilestone")["changed"], true, "{masters}");
        assert_eq!(row_number(&old.s, TIMELINE, 42, "User", "Follows"), 38.0, "{masters}: it follows the diamond milestone");
    });
}

/// The outside dimension was drawn by a figure that reads no Extension Lines row: it keeps both lines whatever the row says, and its menu offers no choice that would change nothing.
#[test]
fn an_old_dimension_keeps_both_extension_lines_whatever_its_row_says() {
    let picture = |old: &mut Old| {
        let dir = Dir::new();
        let path = dir.path("page.png");
        run(&mut old.s, "file.export", json!({"path": path, "page": DIMENSIONS, "dpi": 100}));
        std::fs::read(path).unwrap()
    };
    both(|old, masters| {
        let as_saved = picture(old);
        run(&mut old.s, "shapedata.set", json!({"page": DIMENSIONS, "id": 1, "row": "ExtensionLines", "value": "Neither"}));
        assert!(picture(old) == as_saved, "{masters}: the drawing looks as it did");
        let items = run(&mut old.s, "shape.actions", json!({"page": DIMENSIONS, "id": 1}));
        let item = items["items"].as_array().unwrap().iter().find(|item| item["label"] == "Extension Lines...").unwrap();
        assert_eq!(item["enabled"], false, "{masters}: {item}");
    });
}

/// The dimensions of a page have one default, whatever their stencil: an old architectural dimension and an old engineering one write the same three rows, in centimetres (the unit 7).
#[test]
fn set_as_page_default_of_an_old_dimension_writes_the_one_default_of_the_page() {
    let default = |old: &Old, row: &str| {
        let page = old.s.document().unwrap().page(DIMENSIONS).unwrap();
        let addr = CellAddr::in_row("User", None, RowKey::name(row), "Value");
        match page.sheet.lookup(&addr) {
            diacraft_doc::Lookup::Found(cell) => cell.value.as_ref().and_then(diacraft_doc::Value::number),
            _ => None,
        }
    };
    both(|old, masters| {
        for id in [2, 1] {
            run(&mut old.s, "shapedata.set", json!({"page": DIMENSIONS, "id": id, "row": "Units", "value": "Centimeters"}));
            assert_eq!(old.choose(DIMENSIONS, id, "SetAsPageDefault")["changed"], true, "{masters}: shape {id}");
            let rows = ["LPrec", "LUnits", "ShowUnits"].map(|row| default(old, row));
            assert_eq!(rows[1], Some(7.0), "{masters}: shape {id}: {rows:?}");
            assert!(rows.iter().all(Option::is_some), "{masters}: shape {id}: {rows:?}");
            run(&mut old.s, "edit.undo", json!({}));
            assert_eq!(default(old, "LUnits"), None, "{masters}: undone");
        }
    });
}

#[test]
fn the_measuring_handle_of_an_old_marker_dragged_to_a_reference_point_holds_to_it() {
    let handle = CellAddr::in_row("Control", None, RowKey::name("Row_1"), "X");
    both(|old, masters| {
        run(&mut old.s, "shape.move_control", json!({"page": MENUS, "id": 1, "row": "Row_1", "x": 5.0, "y": 8.0}));
        assert!(own_formula(&old.s, MENUS, 1, &handle).contains("Sheet.2!"), "{masters}: {}", own_formula(&old.s, MENUS, 1, &handle));
        let was = row_number(&old.s, MENUS, 1, "Control", "Row_1");
        run(&mut old.s, "shape.move", json!({"page": MENUS, "ids": [2], "dx": 1.0, "dy": 0.0}));
        near(row_number(&old.s, MENUS, 1, "Control", "Row_1"), was + 1.0, &format!("{masters}: the handle goes with the reference point"));
    });
}

/// The handle shows while the road's width is Custom. It is dragged 0.2 in up from the edge of a road 0.65 in wide, whose middle is half its height below: 0.525 in.
#[test]
fn the_width_handle_of_an_old_road_sets_its_width() {
    both(|old, masters| {
        assert_eq!(old.choose(MENUS, 4, "Custom")["changed"], true, "{masters}");
        let answer = run(&mut old.s, "shape.move_control", json!({"page": MENUS, "id": 4, "row": "Row_1", "dx": 0.0, "dy": 0.2}));
        assert_eq!(answer["law"], "road-shapes.road-round", "{masters}: {answer}");
        near(row_number(&old.s, MENUS, 4, "User", "CustomWidth"), 0.525, masters);
    });
}

// ---- a drop, a change of master and a save ----------------------------------------------------------------------------------------------------------------------------------------

#[test]
fn a_drop_of_the_same_shape_adds_the_master_of_today_beside_the_old_one() {
    let mut old = Old::open(Masters::Former);
    let before = base_ids(old.s.document().unwrap());
    let held = base_id_of(&old.s, WALLS, 2);
    assert!(held.starts_with(FORMER), "{held}");
    let added = run(&mut old.s, "shape.drop", json!({"page": WALLS, "master": "walls-shell-structure.uneven", "x": 7.0, "y": 1.0}));
    let added = u32::try_from(added["id"].as_u64().unwrap()).unwrap();
    let written = base_id_of(&old.s, WALLS, added);
    assert!(written.starts_with(WRITTEN), "the drop has the identity a master writes now: {written}");
    assert_eq!(base_ids(old.s.document().unwrap()), [before, vec![written]].concat(), "one master more, and the old ones as they were");
    assert_eq!(base_id_of(&old.s, WALLS, 2), held, "the old door keeps its master");
}

#[test]
fn an_old_door_changed_to_the_shape_of_today_keeps_its_place_its_look_and_its_wall() {
    let cells = ["PinX", "PinY", "Angle", "Width", "Height", "FlipX", "FlipY"];
    let mut old = Old::open(Masters::Former);
    old.choose(WALLS, 2, "ReverseInOutOpening");
    run(&mut old.s, "shape.set_text", json!({"page": WALLS, "id": 2, "text": "D 7"}));
    let was = cells.map(|cell| number(&old.s, WALLS, 2, cell));
    let changed = run(&mut old.s, "shape.change", json!({"page": WALLS, "ids": [2], "master": "walls-shell-structure.uneven"}));
    let new = u32::try_from(changed["changed"][0].as_u64().unwrap_or_else(|| panic!("{changed}"))).unwrap();
    assert!(base_id_of(&old.s, WALLS, new).starts_with(WRITTEN), "it is an instance of the master of today");
    for (cell, was) in cells.iter().zip(was) {
        near(number(&old.s, WALLS, new, cell), was, cell);
    }
    assert_eq!(text_view(old.s.document().unwrap(), WALLS, new).unwrap().chars.trim(), "D 7");
    old.assert_open(1, new, "after the change");
    run(&mut old.s, "shape.set_end", json!({"page": WALLS, "id": 1, "end": "end", "x": 6.0, "y": 9.0}));
    old.assert_open(1, new, "after the wall's end moved");
}

/// The changed line stays glued to both instruments: it follows one of them.
#[test]
fn an_old_signal_line_changed_to_the_shape_of_today_keeps_its_ends_glued() {
    let mut old = Old::open(Masters::Former);
    let changed = run(&mut old.s, "shape.change", json!({"page": SIGNAL_LINES, "ids": [3], "master": "pe-instruments.pneumatic"}));
    let new = u32::try_from(changed["changed"][0].as_u64().unwrap_or_else(|| panic!("{changed}"))).unwrap();
    assert!(base_id_of(&old.s, SIGNAL_LINES, new).starts_with(WRITTEN), "it is an instance of the master of today");
    let was = number(&old.s, SIGNAL_LINES, new, "EndX");
    run(&mut old.s, "shape.move", json!({"page": SIGNAL_LINES, "ids": [2], "dx": 1.0, "dy": 0.0}));
    near(number(&old.s, SIGNAL_LINES, new, "EndX"), was + 1.0, "the end glued to the second instrument");
}

#[test]
fn a_save_leaves_the_old_identities_in_the_file() {
    for name in ["again.diacraft", "again.vsdx", "again.odg"] {
        let mut old = Old::open(Masters::Former);
        old.choose(WALLS, 4, "ReverseInOutOpening");
        let held = base_ids(old.s.document().unwrap());
        assert!(held.iter().all(|guid| guid.starts_with(FORMER)), "{held:?}");
        let dir = Dir::new();
        run(&mut old.s, "file.save_as", json!({"path": dir.path(name)}));
        assert_eq!(base_ids(opened(&dir.path(name)).document().unwrap()), held, "{name}");
    }
}

// ---- the drawing of 0.2.8 --------------------------------------------------------------------------------------------------------------------------------------------------------------

/// 0.2.8 drew TQM's Result and No result as figures of a fixed form, and 0.3.0 made them routed connectors. An old one is known, and an edit of it gives what it gives for a master nobody
/// knows: it is not taken for a routed connector.
#[test]
fn the_two_lines_only_0_2_8_wrote_are_known_and_edited_as_the_figures_they_are() {
    let edited = |foreign: bool| {
        let dir = Dir::new();
        let mut s = opened(&dir.write("old.diacraft", DRAWING_0_2_8));
        let held = [1, 2].map(|id| base_id_of(&s, 1, id));
        assert_eq!(held.each_ref().map(|guid| known(guid)), [Some("tqm.result"), Some("tqm.no-result")], "{held:?}");
        if foreign {
            change_identities(&mut s, |_, _| {});
            assert_eq!([1, 2].map(|id| known(&base_id_of(&s, 1, id))), [None, None], "no master is known by the other identities");
        }
        run(&mut s, "shape.set_end", json!({"page": 1, "id": 1, "end": "end", "x": 4.0, "y": 4.0}));
        run(&mut s, "shape.set_end", json!({"page": 1, "id": 2, "end": "end", "x": 7.0, "y": 7.0}));
        run(&mut s, "shape.set_text", json!({"page": 1, "id": 2, "text": "Not yet"}));
        s.document().unwrap().page(1).unwrap().clone()
    };
    assert_eq!(edited(false), edited(true));
}
