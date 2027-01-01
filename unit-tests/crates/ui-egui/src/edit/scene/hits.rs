//! What a click meets (the pointer's `Scene`): the fill, the outline, the text of a shape and the label of a group.
//!
//! A shape's geometry that is hidden (`NoShow`) is absent to a hit test (`Shape.HitTest`), so the markers a BPMN gateway hides are passed over. **A path the page does not fill is met
//! by its line alone**, and a fill of any transparency is a fill. **Geometry that is shown and paints nothing is still the shape's** (a path with
//! neither fill nor line is neither hidden nor absent): the text box of the Text tool, a shape with no line and no fill and the box a group's name is typed in are met on their outlines and in
//! their text blocks. **A shape that shows text and has no geometry shown is met in its text block.** These tests hold that for the Text tool's box, for shapes of every no-paint kind, for the
//! label of every group the engine has and for a connector's text.

use std::sync::Arc;

use diacraft_doc::{CellMark, MemberMark};
use diacraft_engine::Session;
use diacraft_testkit_base::parts::Part;
use serde_json::json;

use super::*;
use crate::edit::plain_text;

/// A drawing with a page: the session and the page's id.
fn drawing() -> (Session, u32) {
    let mut s = Session::new();
    s.execute("file.new", &json!({})).unwrap();
    let page = s.document().unwrap().pages.get(0).unwrap().id;
    (s, page)
}

/// A drop; a `rectangle` or an `ellipse` is the legacy one (`synthetic::legacy`), whose box these tests are about.
fn dropped(s: &mut Session, page: u32, master: &str, x: f64, y: f64) -> u32 {
    let _legacy = diacraft_engine::stencil::synthetic::legacy::install();
    let master = if matches!(master, "rectangle" | "ellipse") { format!("legacy.{master}") } else { master.to_owned() };
    let made = s.execute("shape.drop", &json!({"master": master, "page": page, "x": x, "y": y})).unwrap();
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

fn set_cell(s: &mut Session, page: u32, id: u32, cell: &str, formula: &str) {
    s.execute("sheet.set_cell", &json!({"id": id, "page": page, "cell": cell, "formula": formula})).unwrap();
}

/// The text block of shape `id` as `text.block` gives it: its four corners on the page, in inches.
fn block(s: &mut Session, page: u32, id: u32) -> [P; 4] {
    let answer = s.execute("text.block", &json!({"id": id, "page": page})).unwrap();
    let corner = |i: usize| (answer["corners"][i][0].as_f64().unwrap(), answer["corners"][i][1].as_f64().unwrap());
    [corner(0), corner(1), corner(2), corner(3)]
}

/// Where a person may click on a label: the middle of its text block and a quarter of the block's width to each side of it along the block's own axis, which are on the line of the text and
/// off the glyphs of a short one.
fn along(corners: &[P; 4]) -> Vec<P> {
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    let quarter = ((corners[1].0 - corners[0].0) / 4.0, (corners[1].1 - corners[0].1) / 4.0);
    vec![middle, (middle.0 - quarter.0, middle.1 - quarter.1), (middle.0 + quarter.0, middle.1 + quarter.1)]
}

/// Where a person may click inside a text block of a box: its middle, and a point a fifth of the way in from each corner, which are away from the glyphs of a short text.
fn inside(corners: &[P; 4]) -> Vec<P> {
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    let towards = |c: P| (c.0 + (middle.0 - c.0) * 0.2, c.1 + (middle.1 - c.1) * 0.2);
    std::iter::once(middle).chain(corners.iter().map(|c| towards(*c))).collect()
}

fn scene_of(s: &Session, page: u32) -> Scene {
    Scene::build(s.document().unwrap(), page, s.revision()).unwrap()
}

/// A shape that holds text and paints nothing is met anywhere in its text block, not only on the glyphs: the box the Text tool makes, a shape with no line and no fill, a shape whose
/// section has neither (`NoLine` and `NoFill`), and a shape whose geometry is all hidden, which is met in its text block as a shape with no geometry is.
#[test]
fn a_shape_that_holds_text_and_paints_nothing_is_met_anywhere_in_its_text_block() {
    let (mut s, page) = drawing();
    let tool = s.execute("text.box", &json!({"page": page, "x": 2.0, "y": 2.0, "text": "A label"})).unwrap();
    let tool = u32::try_from(tool["id"].as_u64().unwrap()).unwrap();
    let mut shapes = vec![("the Text tool's box", tool)];
    let cases: [(&str, &[(&str, &str)]); 4] = [
        ("no line and no fill", &[("LinePattern", "0"), ("FillPattern", "0")]),
        ("no line and no fill in the section", &[("Geometry1.NoLine", "1"), ("Geometry1.NoFill", "1")]),
        ("both", &[("LinePattern", "0"), ("FillPattern", "0"), ("Geometry1.NoLine", "1"), ("Geometry1.NoFill", "1")]),
        ("geometry that is all hidden", &[("Geometry1.NoShow", "1")]),
    ];
    for (n, (name, cells)) in cases.iter().enumerate() {
        let id = dropped(&mut s, page, "rectangle", 2.0 + 3.0 * (n + 1) as f64, 2.0);
        s.execute("shape.set_text", &json!({"id": id, "page": page, "text": "A label"})).unwrap();
        for (cell, formula) in *cells {
            set_cell(&mut s, page, id, cell, formula);
        }
        shapes.push((name, id));
    }
    let scene = scene_of(&s, page);
    for (name, id) in shapes {
        let corners = block(&mut s, page, id);
        for p in inside(&corners) {
            assert_eq!(scene.hit(p, 0.02).map(|i| i.id), Some(id), "{name}: a click at ({:.2}, {:.2}) in its text block {corners:?}", p.0, p.1);
        }
    }
}

/// The same shapes with no text are another thing: a shape whose geometry is all hidden and that shows nothing is passed over, and one with shown geometry that paints nothing is met
/// on its outline and not inside it, where it is not filled.
#[test]
fn a_shape_with_no_text_is_passed_over_when_its_geometry_is_hidden_and_met_when_it_is_shown_and_paints_nothing() {
    let (mut s, page) = drawing();
    let clear = dropped(&mut s, page, "rectangle", 2.0, 2.0);
    let hidden = dropped(&mut s, page, "rectangle", 5.0, 2.0);
    for (cell, formula) in [("LinePattern", "0"), ("FillPattern", "0")] {
        set_cell(&mut s, page, clear, cell, formula);
    }
    set_cell(&mut s, page, hidden, "Geometry1.NoShow", "1");
    let scene = scene_of(&s, page);
    let on_the_outline = scene.get(clear).unwrap().outline[0][0];
    assert_eq!(scene.hit(on_the_outline, 0.02).map(|i| i.id), Some(clear));
    assert!(scene.hit((2.0, 2.0), 0.02).is_none(), "its empty inside");
    assert!(scene.hit((5.0, 2.0), 0.02).is_none());
    // Text typed into the hidden one makes it met again, in its text block.
    s.execute("shape.set_text", &json!({"id": hidden, "page": page, "text": "Now it says something"})).unwrap();
    assert_eq!(scene_of(&s, page).hit((5.0, 2.0), 0.02).map(|i| i.id), Some(hidden));
}

/// A picture inserted at (`x`, `y`) on page `page`, from a small PNG written to a folder of the test's own. → its `ID`.
fn picture_at(s: &mut Session, page: u32, x: f64, y: f64, name: &str) -> u32 {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, 8, 8);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header().unwrap().write_image_data(&[90u8; 8 * 8 * 4]).unwrap();
    let dir = std::env::temp_dir().join(format!("diacraft-scene-picture-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("p.png");
    std::fs::write(&file, &bytes).unwrap();
    let made = s.execute("insert.picture", &json!({"path": file.to_str().unwrap(), "page": page, "x": x, "y": y})).unwrap();
    let _ = std::fs::remove_dir_all(&dir);
    u32::try_from(made["id"].as_u64().unwrap()).unwrap()
}

/// **A picture is met inside the box it is drawn in, even where its shape's geometry is hidden** (`NoShow`): the pointer does not pass over what the page shows. An org chart
/// position's picture member draws no frame of its own, and an inserted picture given a hidden outline is the same case. The box is the one the
/// renderer draws in (`ImgOffsetX`, `ImgOffsetY`, `ImgWidth`, `ImgHeight`), cut to the shape's frame; a picture of no size is passed over, as a shape with hidden geometry and no
/// picture is.
#[test]
fn a_picture_whose_geometry_is_hidden_is_met_inside_the_box_it_is_drawn_in() {
    let (mut s, page) = drawing();
    let id = picture_at(&mut s, page, 4.0, 4.0, "hidden");
    s.execute("sheet.add_section", &json!({"id": id, "page": page, "section": "Geometry"})).unwrap();
    set_cell(&mut s, page, id, "Geometry1.NoShow", "1");
    let frame = scene_of(&s, page).get(id).unwrap().frame;
    let middle = ((frame.0.0 + frame.1.0) / 2.0, (frame.0.1 + frame.1.1) / 2.0);
    assert_eq!(
        scene_of(&s, page).hit(middle, 0.0).map(|i| i.id),
        Some(id),
        "the picture is met in its middle though its geometry is hidden: {frame:?}"
    );
    // The picture drawn in the left half of the frame: met there, passed over in the right half.
    set_cell(&mut s, page, id, "ImgWidth", "Width*0.5");
    set_cell(&mut s, page, id, "ImgOffsetX", "0");
    let width = frame.1.0 - frame.0.0;
    let (left, right) = ((frame.0.0 + width * 0.25, middle.1), (frame.0.0 + width * 0.75, middle.1));
    let scene = scene_of(&s, page);
    assert_eq!(scene.hit(left, 0.0).map(|i| i.id), Some(id), "where the picture is drawn");
    assert_eq!(scene.hit(right, 0.0).map(|i| i.id), None, "and not where it is not");
    // A picture of no size draws nothing, and is passed over.
    set_cell(&mut s, page, id, "ImgWidth", "0");
    assert_eq!(scene_of(&s, page).hit(left, 0.0).map(|i| i.id), None, "a picture of no size");
    // An inserted picture with no geometry of its own is met in its box, as before.
    let shown = picture_at(&mut s, page, 8.0, 4.0, "shown");
    let item = scene_of(&s, page).get(shown).unwrap().clone();
    assert_eq!(
        scene_of(&s, page).hit(item.centre(), 0.0).map(|i| i.id),
        Some(shown),
        "an inserted picture with no geometry of its own is met in its box"
    );
}

/// A cell of a table of an `.odg` is met anywhere in its box, filled or not: a click anywhere in the table takes it.
#[test]
fn a_cell_of_a_table_that_paints_nothing_is_met_in_its_middle() {
    let (mut s, page) = drawing();
    let id = dropped(&mut s, page, "rectangle", 4.0, 3.0);
    for cell in ["FillPattern", "LinePattern"] {
        set_cell(&mut s, page, id, cell, "0");
    }
    assert_eq!(scene_of(&s, page).hit((4.0, 3.0), 0.0).map(|i| i.id), None, "a shape that paints nothing is passed over in its middle");
    let mut doc = s.document().unwrap().clone();
    let mut held = diacraft_engine::doc::Page::clone(doc.pages.get(0).unwrap());
    let mut shape = diacraft_engine::doc::Shape::clone(held.shapes.iter().next().unwrap());
    let mark = MemberMark::Cell(CellMark { row: 0, column: 0, rows_spanned: 1, columns_spanned: 1, old_height: None });
    shape.ext.make_mut().odf.held.push(mark.held());
    let _ = held.shapes.set(0, Arc::new(shape));
    let _ = doc.pages.set(0, Arc::new(held));
    let scene = Scene::build(&doc, page, s.revision()).unwrap();
    assert_eq!(scene.hit((4.0, 3.0), 0.0).map(|i| i.id), Some(id), "a cell is met in its middle");
}

/// The ids of the shapes under `id` (itself too) that show text, at every depth, as the document holds them.
fn text_holders(doc: &diacraft_engine::doc::Document, page: u32, id: u32) -> Vec<u32> {
    fn walk(doc: &diacraft_engine::doc::Document, page: u32, shape: &diacraft_engine::doc::Shape, out: &mut Vec<u32>) {
        if !plain_text(doc, page, shape.id).is_empty() {
            out.push(shape.id);
        }
        for child in shape.children.iter() {
            walk(doc, page, child, out);
        }
    }
    let mut out = Vec::new();
    if let Some(at) = doc.find_shape(Owner::Page(page), id)
        && let Some(shape) = doc.shape(&at)
    {
        walk(doc, page, shape, &mut out);
    }
    out
}

/// Whether the words of the shape `id` are hidden (`HideText`), as those of a further line of a dimension that does not show.
fn hides_its_words(doc: &diacraft_engine::doc::Document, page: u32, id: u32) -> bool {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id).unwrap());
    look_number(&Resolver::new(doc), &Worked::new(doc), &sheet, "HideText", 0.0) != 0.0
}

/// What is wrong, in words, with clicking the labels of `master` dropped on a drawing. Every shape and member that can show a label is given one, and the places looked at are the middle of each
/// label's text block and a quarter of its width to each side, **wherever the block lies**: inside its shape or outside it (the name under a BPMN event or a network device). A click there must
/// meet the shape that was dropped (the group, for a group master). With the group selected, **each further click selects the front-most member one level down under the pointer**
/// ("a second, separate click selects the direct member under the pointer"), so a label `n` levels down is reached by `n` more clicks, each
/// through the next group of its branch, and the clicks must end at a member that shows text. **One exception, by the same rule:** a group that draws its own figure and stands in front
/// of the label's branch (an org chart position's band, which holds the name elsewhere) takes the click where its drawing is under the pointer, and the clicks end at it. Every label
/// must still be reached, at one of its places at least, by clicks that end at a member that shows text. `Ok` with how many clicks were made.
fn label_problem(master: &crate::stencils::MasterInfo) -> Result<usize, String> {
    let (mut s, page) = drawing();
    let id = dropped(&mut s, page, &master.id, 5.0, 4.0);
    let first = scene_of(&s, page);
    let labelled: Vec<u32> = first.items.iter().chain(first.members.iter()).filter(|m| !m.hidden && m.kind == Kind::Shape).map(|m| m.id).collect();
    for member in labelled {
        if plain_text(s.document().unwrap(), page, member).is_empty() {
            // As the engine writes its own words: a program may not type on a member whose text is locked.
            s.edit("test: a label", |d| diacraft_engine::draw::set_text(d, page, member, "Label").map_err(|problem| problem.into_engine("test")))
                .unwrap();
        }
    }
    let holders = text_holders(s.document().unwrap(), page, id);
    let scene = scene_of(&s, page);
    let top = scene.get(id).ok_or("the dropped shape is not in the scene")?;
    let mut clicks = 0;
    for holder in &holders {
        // The words of a member that are hidden take no click.
        if *holder != id && hides_its_words(s.document().unwrap(), page, *holder) {
            continue;
        }
        // A label inside a path the page does not fill is not met: the click passes by it to what lies behind.
        if scene.get(*holder).is_some_and(|shape| shape.text_blocks.is_empty()) {
            continue;
        }
        let corners = block(&mut s, page, *holder);
        let entered = *holder != id && top.select_mode != 0 && top.kind == Kind::Group;
        let mut ended_at_text = !entered;
        for p in along(&corners) {
            clicks += 1;
            let found = scene.hit(p, 0.02).map(|i| i.id);
            if found != Some(id) {
                return Err(format!("a click at ({:.2}, {:.2}) on the label of shape {holder} meets {found:?}, not shape {id}", p.0, p.1));
            }
            if !entered {
                continue;
            }
            // The group is selected: each further click goes one level down, to the front-most member under the pointer, and stops at a member that is no group.
            let (mut at, mut levels) = (id, 0_usize);
            while let Some(member) = scene.hit_child(at, p, 0.02) {
                (at, levels) = (member.id, levels + 1);
                if member.kind != Kind::Group {
                    break;
                }
            }
            if at != id && holders.contains(&at) {
                // One click for each level: as many as the member is deep.
                let depth = branch_of(&scene, id, at).map(|b| b.len());
                if depth != Some(levels) {
                    return Err(format!("the clicks on the label of shape {holder} reach shape {at} in {levels} levels, and it is {depth:?} deep"));
                }
                ended_at_text = true;
                continue;
            }
            if !drawn_group_in_front(&scene, id, at, *holder, p) {
                return Err(format!(
                    "a click at ({:.2}, {:.2}) on the label of shape {holder}, after {levels} more, selects shape {at}, which shows no text",
                    p.0, p.1
                ));
            }
        }
        if !ended_at_text {
            return Err(format!("no place on the label of shape {holder} is reached by clicks that end at a member that shows text"));
        }
    }
    Ok(clicks)
}

/// The groups between the top-level shape `top` and the member `id`, and `id` itself, outermost first: the shapes the clicks after the first select, one for each level.
/// `None` when `id` is not a member the scene offers under `top`.
fn branch_of(scene: &Scene, top: u32, id: u32) -> Option<Vec<u32>> {
    let mut branch = vec![id];
    let mut at = scene.get(id)?;
    for _ in 0..=MAX_GROUP_DEPTH {
        match at.parent {
            Some(parent) if parent == top => {
                branch.reverse();
                return Some(branch);
            }
            Some(parent) => {
                branch.push(parent);
                at = scene.get(parent)?;
            }
            None => return None,
        }
    }
    None
}

/// Whether the clicks at `p` rightly end at the group `at` of the top-level group `top`: it is a group met by its own drawing at `p`, and it stands in front of (later in the list
/// than) the member of the same group that leads to the label's `holder`, so that it is the front-most member under the pointer at its level.
fn drawn_group_in_front(scene: &Scene, top: u32, at: u32, holder: u32, p: P) -> bool {
    let Some(group) = scene.get(at).filter(|g| g.kind == Kind::Group && g.hit(p, 0.02)) else { return false };
    let (Some(parent), Some(branch)) = (group.parent, branch_of(scene, top, holder)) else { return false };
    // The member of `parent` on the label's branch: the branch's shape whose parent is `parent`.
    let Some(wanted) = branch.iter().copied().find(|b| scene.get(*b).and_then(|m| m.parent) == Some(parent)) else { return false };
    let order: Vec<u32> = scene.children_of(parent).map(|m| m.id).collect();
    matches!((order.iter().position(|m| *m == at), order.iter().position(|m| *m == wanted)), (Some(a), Some(b)) if a > b)
}

/// Every master the engine has, dropped: a click on its label, wherever the label lies, selects the shape, and for a group the clicks after it reach the member that holds the text, one
/// level for each click (a band that holds the name of an org chart position takes one more click). The BPMN, UML and
/// C4 groups put their names in a member with no line and no fill, which is what a click must find; a label that sits outside its shape's frame is found by its text block. The masters are
/// shared among parts that run beside each other, and each part holds its share of the clicks that the whole must reach.
fn every_label_of_every_master_is_met_in_its_text_block_and_the_clicks_after_it_reach_the_member_that_holds_it_level_by_level(share: Part) {
    let masters = crate::stencils::render_agreement::every_builtin_master();
    let (mut failed, mut looked) = (Vec::new(), 0);
    // A Separator on a bare page is refused: it has no drop to click on.
    // A report master places no shape of its own but a report's table.
    let droppable = masters.iter().filter(|m| {
        !m.id.starts_with("xfunc.separator")
            && !crate::stencils::runs_report(m)
            && !diacraft_engine::schedule::seams::follows_another(&m.id)
            && !diacraft_engine::test_support::builds_on_drop(&m.id)
    });
    for master in share.of(droppable) {
        match label_problem(master) {
            Ok(n) => looked += n,
            Err(why) => failed.push(format!("{}: {why}", master.id)),
        }
    }
    assert!(looked > 25, "{looked} clicks on labels in this part of {} masters", masters.len());
    assert!(failed.is_empty(), "{} of {} masters:\n{}", failed.len(), masters.len(), failed.join("\n"));
}
diacraft_testkit_base::in_parts!(every_label_of_every_master_is_met_in_its_text_block_and_the_clicks_after_it_reach_the_member_that_holds_it_level_by_level: part_1, part_2, part_3, part_4);

/// A connector's text is clicked where it is: the middle of its text block, which is the middle of the line for a connector that is made with its text.
#[test]
fn a_connectors_text_is_met_in_its_text_block() {
    let (mut s, page) = drawing();
    let (a, b) = (dropped(&mut s, page, "rectangle", 2.0, 3.0), dropped(&mut s, page, "rectangle", 7.0, 3.0));
    let made = s.execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}, "page": page})).unwrap();
    let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.execute("shape.set_text", &json!({"id": connector, "page": page, "text": "yes"})).unwrap();
    let scene = scene_of(&s, page);
    let corners = block(&mut s, page, connector);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    assert_eq!(scene.get(connector).unwrap().kind, Kind::Connector);
    assert_eq!(scene.hit(middle, 0.05).map(|i| i.id), Some(connector), "the text block of the connector is {corners:?}");
}

/// A connector's text block that sits off its path, where a person has moved the label (the Text Block tool, `text.block_move`): a click in the block meets the connector, and the space
/// between the line and the block is still nothing.
#[test]
fn a_connectors_text_block_that_sits_off_its_path_is_met() {
    let (mut s, page) = drawing();
    let (a, b) = (dropped(&mut s, page, "rectangle", 2.0, 3.0), dropped(&mut s, page, "rectangle", 7.0, 3.0));
    let made = s.execute("connector.add", &json!({"from": {"id": a}, "to": {"id": b}, "page": page})).unwrap();
    let connector = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    s.execute("shape.set_text", &json!({"id": connector, "page": page, "text": "yes"})).unwrap();
    s.execute("text.block_move", &json!({"id": connector, "page": page, "dx": 0.0, "dy": 1.5})).unwrap();
    let scene = scene_of(&s, page);
    let corners = block(&mut s, page, connector);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    assert!(middle.1 > 4.2, "the label was moved up off the line, which runs at 3.0: {corners:?}");
    assert_eq!(scene.hit(middle, 0.05).map(|i| i.id), Some(connector), "a click in the moved text block");
    let line_above = (middle.0, 3.3);
    assert!(scene.hit(line_above, 0.05).is_none(), "between the line and the block is nothing");
    assert_eq!(scene.hit((middle.0, 3.0), 0.05).map(|i| i.id), Some(connector), "and the line is met where it is");
}

/// The label of an event hangs from the event's lower edge, outside its frame, and a click on it selects the event, as does a click on the circle; no space lies between them, and beside the label
/// is nothing. A second click on the label goes to the member that holds the name.
#[test]
fn the_name_under_a_bpmn_event_is_met_and_no_space_lies_between_the_event_and_its_name() {
    let (mut s, page) = drawing();
    let event = dropped(&mut s, page, "bpmn.start-event", 5.0, 4.0);
    let scene = scene_of(&s, page);
    let group = scene.get(event).unwrap();
    let name = scene.children_of(event).rfind(|m| !m.hidden && m.kind == Kind::Shape).unwrap().id;
    s.execute("shape.set_text", &json!({"id": name, "page": page, "text": "Order received"})).unwrap();
    let scene = scene_of(&s, page);
    let corners = block(&mut s, page, name);
    let (low, high) = (group.frame.0, group.frame.1);
    let top_of_block = corners.iter().map(|c| c.1).fold(f64::MIN, f64::max);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    assert!(
        (top_of_block - low.1).abs() < 1e-6,
        "the name's block hangs from the event's lower edge: block top {top_of_block}, event bottom {}",
        low.1
    );
    assert_eq!(scene.hit(middle, 0.02).map(|i| i.id), Some(event), "a click on the name meets the event");
    assert_eq!(scene.hit_child(event, middle, 0.02).map(|i| i.id), Some(name), "and a second click, the member that holds the name");
    assert_eq!(scene.hit(((low.0 + high.0) / 2.0, (low.1 + high.1) / 2.0), 0.02).map(|i| i.id), Some(event), "the circle is met as before");
    for up in [0.005, 0.0, -0.005] {
        let at_the_edge = ((low.0 + high.0) / 2.0, low.1 + up);
        assert_eq!(
            scene.hit(at_the_edge, 0.001).map(|i| i.id),
            Some(event),
            "where the circle and the name meet, one of them is met: {at_the_edge:?}"
        );
    }
    let beside = (corners.iter().map(|c| c.0).fold(f64::MAX, f64::min) - 0.1, middle.1);
    assert!(scene.hit(beside, 0.0).is_none(), "beside the name is nothing: {beside:?}");
}

/// A shape whose geometry is met is met as it always was, before any shape's text block: a text block in front of another shape does not take its clicks.
#[test]
fn a_click_on_a_shapes_geometry_is_not_taken_by_the_text_block_of_a_shape_in_front() {
    let (mut s, page) = drawing();
    let behind = dropped(&mut s, page, "rectangle", 4.0, 3.0);
    let in_front = dropped(&mut s, page, "ellipse", 4.4, 3.0);
    s.execute("shape.set_text", &json!({"id": in_front, "page": page, "text": "Front"})).unwrap();
    let scene = scene_of(&s, page);
    // The ellipse is 1.5 by 1 about (4.4, 3), its box 3.65 to 5.15 and 2.5 to 3.5: the upper left corner of its box is outside the ellipse and inside the rectangle (3.25 to 4.75, 2.5 to 3.5).
    let in_the_rectangle = (3.75, 3.4);
    assert_eq!(
        scene.hit(in_the_rectangle, 0.01).map(|i| i.id),
        Some(behind),
        "the rectangle's own geometry is there, and the ellipse's text block is only the box of its text"
    );
    assert_eq!(scene.hit((4.4, 3.0), 0.01).map(|i| i.id), Some(in_front), "the ellipse is met in front where its geometry is");
    // The upper right corner of its box is on no geometry: the text block meets the shape.
    assert_eq!(scene.hit((5.05, 3.4), 0.01).map(|i| i.id), Some(in_front));
}

/// The labels of a group set to group only are met too: its members are not offered to the pointer, and their text blocks still are the group's.
#[test]
fn the_name_under_a_group_set_to_group_only_is_met() {
    let (mut s, page) = drawing();
    let event = dropped(&mut s, page, "bpmn.start-event", 5.0, 4.0);
    let name = scene_of(&s, page).children_of(event).rfind(|m| !m.hidden && m.kind == Kind::Shape).unwrap().id;
    set_cell(&mut s, page, event, "SelectMode", "0");
    s.execute("shape.set_text", &json!({"id": name, "page": page, "text": "Order received"})).unwrap();
    let scene = scene_of(&s, page);
    assert_eq!(scene.children_of(event).count(), 0, "no member is offered to the pointer");
    let corners = block(&mut s, page, name);
    let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
    assert_eq!(scene.hit(middle, 0.02).map(|i| i.id), Some(event), "a click on the name meets the group");
    assert_eq!(scene.get(event).unwrap().text_blocks.len(), 1);
}

/// A group of one dimension offers no member to the pointer, and is met at the words of its members all the same, on the page and in a group: the further number of a baseline dimension of the
/// architectural stencil, which stands past the frame of the shape and above its line.
#[test]
fn the_words_of_the_members_of_a_group_of_one_dimension_are_met() {
    let (mut s, page) = drawing();
    let line = dropped(&mut s, page, "dimensioning-architectural.horizontal-baseline", 4.0, 5.0);
    let member = |s: &Session, at: usize| {
        let doc = s.document().unwrap();
        doc.shape(&doc.find_shape(Owner::Page(page), line).unwrap()).unwrap().children.get(at).unwrap().id
    };
    let middle = |s: &mut Session, id: u32| {
        let corners = block(s, page, id);
        ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0)
    };
    let second = member(&s, 0);
    let hidden = middle(&mut s, second);
    assert_eq!(scene_of(&s, page).hit(hidden, 0.02).map(|i| i.id), None, "a number that does not show takes no click");
    set_cell(&mut s, page, line, "Controls.Row_1", "50 mm");
    let at = middle(&mut s, second);
    assert_eq!(scene_of(&s, page).hit(at, 0.02).map(|i| i.id), Some(line), "a click on the second number meets the dimension");
    let other = dropped(&mut s, page, "rectangle", 1.5, 1.5);
    let made = s.execute("shape.group", &json!({"ids": [line, other], "page": page})).unwrap();
    let group = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let scene = scene_of(&s, page);
    assert_eq!(scene.hit(at, 0.02).map(|i| i.id), Some(group), "in a group the first click takes the group");
    assert_eq!(scene.hit_child(group, at, 0.02).map(|i| i.id), Some(line), "and the second the dimension");
}

/// A dimension between ends at two heights is met at its number, over the middle of its level line or before the begin of an outside form, and at its lines, and not on the way from one end to the
/// other, where nothing of it is.
#[test]
fn the_number_of_a_dimension_between_two_heights_is_met_over_its_level_line() {
    let kinds = ["horizontal", "vertical", "horizontal-outside", "vertical-outside", "horizontal-baseline", "vertical-baseline"];
    for stencil in ["dimensioning-architectural", "dimensioning-engineering"] {
        for short in kinds {
            let (upright, outside) = (short.starts_with("vertical"), short.ends_with("outside"));
            let (mut s, page) = drawing();
            let line = dropped(&mut s, page, &format!("{stencil}.{short}"), 4.0, 5.0);
            let placed = s.execute("shape.placement", &json!({"ids": [line], "page": page})).unwrap()["shapes"][0].clone();
            let begin = (placed["begin"]["x"].as_f64().unwrap(), placed["begin"]["y"].as_f64().unwrap());
            let high = placed["height"].as_f64().unwrap();
            // From the begin: along the axis, and to the side of the lines, up or to the left.
            let from_begin = |along: f64, side: f64| if upright { (begin.0 - side, begin.1 + along) } else { (begin.0 + along, begin.1 + side) };
            let end = from_begin(2.0, 1.5);
            s.execute("shape.set_end", &json!({"id": line, "page": page, "end": "end", "x": end.0, "y": end.1})).unwrap();
            let corners = block(&mut s, page, line);
            let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
            let along = if upright { middle.1 - begin.1 } else { middle.0 - begin.0 };
            let is_there = if outside { along < 0.0 } else { (along - 1.0).abs() < 1.0e-6 };
            assert!(is_there, "{stencil}.{short}: the place of its number: {middle:?}");
            let scene = scene_of(&s, page);
            let met = |p: P| scene.hit(p, 0.02).map(|i| i.id);
            assert_eq!(met(middle), Some(line), "{stencil}.{short}: its number");
            assert_eq!(
                met(from_begin(if outside { -0.1 } else { 1.5 }, high)),
                Some(line),
                "{stencil}.{short}: its line, or the tail before its begin"
            );
            assert_eq!(met(from_begin(2.0, 1.0)), Some(line), "{stencil}.{short}: the extension line of its end");
            assert_eq!(met(from_begin(1.0, 0.75)), None, "{stencil}.{short}: between its ends");
        }
    }
}

/// An ordinate whose end is higher than its number is met at the number, beside its leader, and at the leader, and not between them and its begin, where it draws nothing.
#[test]
fn an_ordinate_is_met_at_its_number_and_its_leader_and_not_on_the_way_to_its_begin() {
    for short in ["ordinate-horizontal", "ordinate-vertical", "ordinate-multi-horizontal", "ordinate-multi-vertical"] {
        let upright = short.contains("vertical");
        let (mut s, page) = drawing();
        let line = dropped(&mut s, page, &format!("dimensioning-engineering.{short}"), 4.0, 5.0);
        let placed = s.execute("shape.placement", &json!({"ids": [line], "page": page})).unwrap()["shapes"][0].clone();
        let begin = (placed["begin"]["x"].as_f64().unwrap(), placed["begin"]["y"].as_f64().unwrap());
        let from_begin = |along: f64, side: f64| if upright { (begin.0 - side, begin.1 + along) } else { (begin.0 + along, begin.1 + side) };
        let end = from_begin(2.0, 1.5);
        s.execute("shape.set_end", &json!({"id": line, "page": page, "end": "end", "x": end.0, "y": end.1})).unwrap();
        let corners = block(&mut s, page, line);
        let middle = ((corners[0].0 + corners[2].0) / 2.0, (corners[0].1 + corners[2].1) / 2.0);
        let along = if upright { middle.1 - begin.1 } else { middle.0 - begin.0 };
        assert!(along > 1.5 && along < 2.0, "{short}: its number before the leader: {middle:?}");
        let scene = scene_of(&s, page);
        let met = |p: P| scene.hit(p, 0.02).map(|i| i.id);
        assert_eq!(met(middle), Some(line), "{short}: its number");
        assert_eq!(met(from_begin(2.0, 1.0)), Some(line), "{short}: its leader");
        assert_eq!(met(from_begin(0.5, 0.0)), None, "{short}: beside its begin");
        assert_eq!(met(from_begin(1.0, 0.75)), None, "{short}: between its ends");
    }
}

/// A group of more members that show text than an item holds blocks of keeps its first [`MAX_BLOCKS`] and no more, and is still met at all of them that it holds.
#[test]
fn a_group_of_a_great_many_labels_holds_the_blocks_it_may_and_no_more() {
    let (mut s, page) = drawing();
    let mut ids = Vec::new();
    for k in 0..(MAX_BLOCKS + 40) {
        let id = dropped(&mut s, page, "rectangle", 1.0 + 0.01 * k as f64, 4.0);
        s.execute("shape.set_text", &json!({"id": id, "page": page, "text": "x"})).unwrap();
        ids.push(id);
    }
    let made = s.execute("shape.group", &json!({"ids": ids, "page": page})).unwrap();
    let group = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let scene = scene_of(&s, page);
    assert_eq!(scene.get(group).unwrap().text_blocks.len(), MAX_BLOCKS);
}

/// Reading the text blocks of a page of shapes that all show text builds the model's lookups a few times for the page, not once for each shape: the blocks are read through the resolver the
/// scene already holds.
#[test]
fn reading_the_text_blocks_of_two_hundred_labelled_shapes_builds_no_lookup_for_each() {
    let (mut s, page) = drawing();
    for k in 0..200 {
        let id = dropped(&mut s, page, "rectangle", 1.0 + 0.04 * f64::from(k), 4.0);
        s.execute("shape.set_text", &json!({"id": id, "page": page, "text": "x"})).unwrap();
    }
    diacraft_doc::work::reset();
    let scene = scene_of(&s, page);
    let lookups = diacraft_doc::work::resolver_builds();
    assert_eq!(scene.items.len(), 200);
    assert!(scene.items.iter().all(|item| item.text_blocks.len() == 1));
    assert!(lookups <= 64, "{lookups} lookups built to read 200 shapes with their text blocks");
}

/// A shape of a themed page paints what its theme gives it, and the scene says so as the picture does. The `LinePattern` and `FillPattern` of a Basic Flowchart Process and
/// Decision hold the theme's marker, which the scene read as 0: neither path was painted, so a preview of a drag drew the shape's box and not its outline.
#[test]
fn a_themed_shape_paints_its_paths_as_the_picture_does() {
    let mut s = Session::new();
    s.execute("file.new", &json!({"template": "basic_flowchart", "units": "us"})).unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    for (master, x) in [("Process", 2.0), ("Decision", 5.0)] {
        let made = s.execute("shape.drop", &json!({"master": master, "stencil": "flowchart", "page": page, "x": x, "y": 3.0})).unwrap();
        let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
        let scene = scene_of(&s, page);
        let item = scene.get(id).unwrap();
        assert!(!item.painted.is_empty() && item.painted.iter().all(|painted| *painted), "{master}: {:?}", item.painted);
        assert_eq!(item.painted_paths().count(), item.outline.len(), "{master}: a preview draws its outline");
    }
}

/// Glue and a drop on a shape take it inside its outline, filled or not, where the pointer does not.
#[test]
fn the_box_a_drop_and_a_glued_end_go_by_is_the_outline_whatever_the_fill() {
    let (mut s, page) = drawing();
    let id = dropped(&mut s, page, "rectangle", 4.0, 3.0);
    set_cell(&mut s, page, id, "FillPattern", "0");
    let scene = scene_of(&s, page);
    assert!(scene.hit((4.0, 3.0), 0.02).is_none(), "the pointer passes by the empty inside");
    assert_eq!(scene.covering_where((4.0, 3.0), 0.02, |_| true).map(|i| i.id), Some(id), "a drop and a glued end do not");
    assert!(scene.covering_where((4.0, 3.0), 0.02, |_| false).is_none(), "but a shape that is not taken");
}

/// A section the page fills, whose runs stop short of one another and close only all together (a side left out of the line), is met inside.
#[test]
fn a_filled_section_drawn_in_open_runs_that_close_as_one_is_met_inside() {
    let mut shape = diacraft_testkit::build::ShapeBuilder::new(1)
        .cell("PinX", "1")
        .cell("PinY", "1")
        .cell("Width", "2")
        .cell("Height", "2")
        .cell("LocPinX", "1")
        .cell("LocPinY", "1")
        .cell("FillPattern", "1")
        .cell("LinePattern", "1");
    let rows = [("MoveTo", 0.0, 0.0), ("LineTo", 2.0, 0.0), ("LineTo", 2.0, 2.0), ("MoveTo", 0.0, 2.0), ("LineTo", 0.0, 0.0)];
    for (at, (kind, x, y)) in rows.into_iter().enumerate() {
        let key = diacraft_doc::RowKey::Ix(u32::try_from(at + 1).unwrap());
        shape = shape.row_type("Geometry", Some(0), key.clone(), kind).row_cell("Geometry", Some(0), key.clone(), "X", &x.to_string()).row_cell(
            "Geometry",
            Some(0),
            key,
            "Y",
            &y.to_string(),
        );
    }
    let doc = diacraft_testkit::build::DocBuilder::new().page(1, diacraft_testkit::build::PageBuilder::new().shape(shape)).build();
    let scene = Scene::build(&doc, 1, 0).unwrap();
    assert_eq!(scene.get(1).unwrap().filled, [Fill::Joined(2), Fill::Open]);
    assert_eq!(scene.hit((1.5, 1.0), 0.02).map(|i| i.id), Some(1), "inside the fill");
    assert!(scene.hit((2.5, 1.0), 0.02).is_none());
}

/// A click asks each top-level shape once at the most: the members of a group are not asked, the group holds what it is met by.
#[test]
fn a_click_on_nothing_asks_each_top_level_shape_once_whatever_it_holds() {
    let (mut s, page) = drawing();
    let ids: Vec<u32> = (0..4).map(|k| dropped(&mut s, page, "rectangle", 2.0 + 2.0 * f64::from(k), 4.0)).collect();
    s.execute("shape.group", &json!({"ids": &ids[..3], "page": page})).unwrap();
    let scene = scene_of(&s, page);
    crate::test_support::edit::reset_hit_asks();
    assert!(scene.hit((9.5, 7.5), 0.02).is_none());
    assert_eq!(crate::test_support::edit::hit_asks(), scene.items.len());
    assert!(!scene.members.is_empty(), "there are members that are not asked");
}
