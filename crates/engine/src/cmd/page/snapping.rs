//! Snap & Glue and guides: `snap.settings`, `snap.set`, `snap.at`, and `guide.add`, `guide.move`, `guide.delete`, `guide.list`. A guide is a line
//! (an `orientation` and a place `at`) or a point (`x` and `y`).
//!
//! The settings are the document's (`diacraft_engine::snap::settings`: the words of `DocumentSettings`), and `snap.set` changes them and
//! **is no undo step**: the drawing is unsaved, so a save keeps them, and Ctrl+Z goes on undoing the drawing's
//! edits and leaves them as they are set ([`Session::edit_snap_setting`]). The six snap strengths are the exception: they are the session's, the
//! person's setting ([`Session::set_snap_strength`]), and no drawing keeps them. A guide is a page shape (`snap::guides`), and its commands are undo steps. Lengths are paper inches, as
//! the other editing commands have them.

mod at_phases;
mod size_position;
mod with_shapes;

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{known_keys, optional_bool, optional_number, optional_whole, page_for, required_ids, required_number, target_page};
use crate::cmd::snap_params::{self, Ask, snapped_json};
use crate::cmd::{CommandSpec, has_document, required_text, required_u32};
use crate::error::{Result, bad, failed};
use crate::snap::guides::{
    GuideMoved, add_guide, add_guide_point, delete_guide, delete_guides, move_guide, move_guide_point, move_guides, read_guides,
};
use crate::snap::{Angles, Axis, DEFAULT_ZOOM, Edges, Hovered, MAX_ANGLES, NotAngles, OPTIONS, STRENGTH_MAX, STRENGTHS, SnapSettings, Use};
use crate::undo_label;

/// The most characters of a word that `snap.settings` shows.
const MAX_WORD_SHOWN: usize = 64;

/// The most degrees a `rotate.angle` may be: past any angle a person types.
const MAX_ROTATE_DEGREES: f64 = 1.0e6;

/// The words of `snap.at` beyond a place or a box: the design's subjects `edges`, `nudge` and `rotate`, and the words `lock`, `keep` and `view` (each is the word of the same
/// name that a command takes in its `snap`, and the query tells what the command would do).
struct AtWords {
    /// The sides of the box that move: a resize.
    edges: Option<Edges>,
    keep: bool,
    lock: Option<Axis>,
    /// One press of an arrow key: the axis, whether it goes toward larger numbers, and its tick in inches (`None`: the ruler's at the zoom).
    nudge: Option<(Axis, bool, Option<f64>)>,
    view: Option<[f64; 4]>,
    /// A turn by the rotation handle: the pointer's angle in degrees, and how far it is from the pin in inches.
    rotate: Option<(f64, f64)>,
    /// The shapes the pointer came near, whose extension lines pull a place.
    hovered: Hovered,
}

impl AtWords {
    fn of(p: &Value, cmd: &str) -> Result<AtWords> {
        let edges = match p.get("edges") {
            None | Some(Value::Null) => None,
            Some(Value::Array(sides)) => {
                let refuse = || bad(cmd, "`edges` must name at least one of \"left\", \"bottom\", \"right\" and \"top\", as an array of text");
                let mut e = Edges::default();
                for side in sides {
                    match side.as_str() {
                        Some("left") => e.left = true,
                        Some("bottom") => e.bottom = true,
                        Some("right") => e.right = true,
                        Some("top") => e.top = true,
                        _ => return Err(refuse()),
                    }
                }
                if !(e.left || e.bottom || e.right || e.top) {
                    return Err(refuse());
                }
                Some(e)
            }
            Some(_) => return Err(bad(cmd, "`edges` must name at least one of \"left\", \"bottom\", \"right\" and \"top\", as an array of text")),
        };
        let nudge = match p.get("nudge") {
            None | Some(Value::Null) => None,
            Some(Value::Object(n)) => {
                known_keys(n, &["direction", "tick"], "`nudge`", "it takes direction and tick", cmd)?;
                let (axis, forward) = match n.get("direction").and_then(Value::as_str) {
                    Some("right") => (Axis::X, true),
                    Some("left") => (Axis::X, false),
                    Some("up") => (Axis::Y, true),
                    Some("down") => (Axis::Y, false),
                    _ => return Err(bad(cmd, "`nudge.direction` must be \"right\", \"left\", \"up\" or \"down\": the way the arrow key goes")),
                };
                Some((axis, forward, snap_params::tick_word(n.get("tick"), cmd, "nudge.tick")?))
            }
            Some(_) => return Err(bad(cmd, "`nudge` must be an object {direction, tick}")),
        };
        let rotate = match p.get("rotate") {
            None | Some(Value::Null) => None,
            Some(Value::Object(r)) => {
                known_keys(r, &["angle", "radius"], "`rotate`", "it takes angle and radius", cmd)?;
                let angle = r
                    .get("angle")
                    .and_then(Value::as_f64)
                    .filter(|a| a.is_finite() && a.abs() <= MAX_ROTATE_DEGREES)
                    .ok_or_else(|| bad(cmd, format!("`rotate.angle` must be a number of degrees, at most {MAX_ROTATE_DEGREES} either way")))?;
                let radius = r
                    .get("radius")
                    .and_then(Value::as_f64)
                    .filter(|r| r.is_finite() && *r >= 0.0)
                    .ok_or_else(|| bad(cmd, "`rotate.radius` must be a number, 0 or more: how far the pointer is from the pin, in inches"))?;
                Some((angle, radius))
            }
            Some(_) => return Err(bad(cmd, "`rotate` must be an object {angle, radius}")),
        };
        Ok(AtWords {
            edges,
            keep: snap_params::keep_word(p.get("keep"), cmd, "keep")?,
            lock: snap_params::lock_word(p.get("lock"), cmd, "lock")?,
            nudge,
            view: snap_params::view_word(p.get("view"), cmd, "view")?,
            rotate,
            hovered: snap_params::hovered_word(p.get("hovered"), cmd, "hovered")?,
        })
    }
}

#[expect(clippy::too_many_lines, reason = "command table")]
pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "snap.settings",
            "Snap & Glue Settings",
            ["View", "Visual Aids"],
            None,
            "none",
            has_document,
            settings
        ),
        cmd!(
            "snap.set",
            "Snap & Glue",
            ["View", "Visual Aids"],
            None,
            "snap: boolean, optional, the Snap switch (SnapToggle); glue: boolean, optional, the Glue switch (GlueToggle); ruler: boolean, optional. Snap to the ruler's \
             subdivisions (flag 1 of SnapSettings); grid: boolean, optional, snap to the grid (2); guides: boolean, optional, snap to guides (4); snap_handles: boolean, \
             optional. A shape snaps to the corners and side middles of other shapes' boxes (8); snap_vertices: boolean, optional. A line's end and a drawing tool's \
             point snap to other shapes' vertices, and a dragged shape does not (16); snap_connection_points: boolean, optional. A line's end and a drawing tool's \
             point snap to other shapes' connection points (32); snap_geometry: boolean, optional. A shape snaps to other shapes' outlines, and the end of a line to other lines and connectors too (256); alignment_box: boolean, optional. Snap to the edges and \
             middles of other shapes (512); snap_extensions: boolean, optional, a drawing tool's point snaps along the shape extension lines that the ext_ options turn \
             on (1024); intersections: boolean, optional. A line's end and a drawing tool's point snap to where shape geometry crosses (65536); glue_guides: boolean, \
             optional, a connector's end glues to guides (flag 1 of GlueSettings); glue_handles: boolean, optional. It glues to the \
             middle handles of the sides of a shape's box (2); glue_vertices: boolean, optional, to a shape's vertices (4); glue_connection_points: boolean, optional, to connection points \
             (8); glue_geometry: boolean, optional. It glues to a point on a shape's outline, and on the path of a line or a connector away from its ends and bends (32); ext_alignment_box: boolean, optional. The sides of a shape's alignment box, \
             run on (flag 1 of SnapExtensions); ext_centre_axes: boolean, optional, the lines through the middle of the box (2); ext_tangents: boolean, optional. The tangent \
             of a curve where the pointer was over it (4); ext_segment_ends: boolean, optional, the ends of a segment (8); ext_segment_midpoints: boolean, optional, its \
             middle (16); ext_linear: boolean, optional. A line run on from its end (32); ext_curved: boolean, optional, a curve run on from its end (64); \
             ext_perpendicular_end: boolean, optional. The line at right angles to a segment at its end (128); ext_perpendicular_mid: boolean, optional, at its middle (256); \
             ext_horizontal_end: boolean, optional, the level line through an end (512); ext_vertical_end: boolean, optional. The upright one (1024); ext_ellipse_centres: \
             boolean, optional, the centre of an ellipse or an arc (2048); ext_isometric: boolean, optional. The lines through an end at the isometric angles (4096); \
             isometric_angles: array of numbers, optional, at most 10 angles in degrees from -360 to 360, counterclockwise from level (SnapAngles), in place of the ones the \
             drawing lists; dynamic_grid: boolean, optional. The dynamic grid (DynamicGridEnabled: alignment with other shapes, the page margins, equal spacing); \
             strength_ruler: whole number, optional, 0 to 999 screen pixels. It is how far the ruler's subdivisions pull a shape (4 at first, the Rulers slider of the \
             Advanced tab); strength_grid: whole number, optional, 0 to 999 pixels. It is how far the grid's lines pull (5 at first, Grid); strength_guides: whole number, \
             optional, 0 to 999 pixels. It is for guides (10 at first, Guides); strength_points: whole number, optional, 0 to 999 pixels, connection points, vertices and \
             handles (10 at first, Points); strength_geometry: whole number, optional, 0 to 999 pixels. It is for shape outlines and where they cross (8 at first, Geometry); \
             strength_extensions: whole number, optional, 0 to 999 pixels, the dynamic grid's alignment lines, margins and spacings (13 at first, Extensions)",
            has_document,
            set
        ),
        cmd!(
            query "snap.at",
            "Snap At",
            [],
            None,
            "page: whole number, the id of the page; x: number, optional. A place in inches from the page's left edge (give x and y for a place, or left, bottom, \
             right and top for a box); y: number, optional. Inches from the bottom edge; left: number, optional, a box's left edge; bottom: number, optional; \
             right: number, optional; top: number, optional; ids: array of whole numbers, optional. The shapes that move (never a target, and with a box their \
             connection points are pulled with it to guides and handles, where the box would put them), one shape with keep or rotate; connect: boolean, optional. \
             The place is the end of a connector (glue targets as well), and goes with x and y alone: not with a box, edges, nudge, keep or rotate. Without it the \
             place is the end of a line, which goes onto other lines too while snap_geometry is on; zoom: number, \
             optional. Screen points to an inch (default 96); scaling: number, optional, the screen's device pixels to a point (default 1 at 100% display scaling, 1.25 \
             at 125%), which the grid's lines depend on; edges: array of text, optional, with a box, which without them goes to a guide first, then to other shapes' \
             handles and outlines, then to the other lines. The sides of it that a resize moves, from left, bottom, right and top, \
             and the answer's box is the one the resize comes to; keep: text, optional, proportions, with edges. The resize keeps the proportions of the one \
             shape in ids and snaps inside them, the answer's landed being the box; lock: text, optional, x or y, with a place or a box. The move keeps to that \
             page axis, the snap goes along it only, and the box is where the move keeps it; nudge: object, optional, with a box. It is {direction, tick}, one \
             press of an arrow key, direction being right, left, up or down. The box moves until a side of it comes to a ruler tick or a grid line, as snapped to, or \
             to a guide before that. With none ahead it moves by tick inches (the ruler's tick at the zoom when it is left out). The answer's dx and dy are then the press; view: array of four \
             numbers, optional. [x0, y0, x1, y1], the visible part of the page in inches. A resize then stops at the width or height of a shape in it (every \
             shape when it is left out); hovered: array of objects, optional, with a place. It is [{shape, x, y}], at most 3 places of shapes the pointer came \
             near, the last one first, each with where it was over it. The place is pulled along their extension lines while snap_extensions and the ext_ options \
             have them on; rotate: object, optional, with one id and no place or box. It is {angle, radius}, a turn by the rotation handle, angle being the \
             pointer's in degrees counterclockwise and radius how far it is from the pin in inches. The answer's angle is where the turn comes to",
            has_document,
            at
        ),
        cmd!(
            "guide.add",
            "Add Guide",
            ["View", "Visual Aids"],
            None,
            "page: whole number, the id of the page; orientation: text, optional, vertical or horizontal, with at, for a line \
             guide; at: number, optional, with orientation. It is inches from the page's left edge for a vertical guide, from \
             its bottom edge for a horizontal one; x: number, optional, with y and neither orientation nor at, for a guide \
             point. It is inches from the page's left edge; y: number, optional, with x, inches from the page's bottom edge",
            has_document,
            guide_add
        ),
        cmd!(
            "guide.move",
            "Move Guide",
            ["View", "Visual Aids"],
            None,
            "id: whole number, the guide; at: number, optional, the place a level or upright guide goes to, in inches; x: number, optional, with y. It is the place a guide point \
             goes to, or the pin of a guide that is neither level nor upright, in inches from the page's left edge; y: number, optional, with x, inches from the bottom edge; pin: object, optional, {x, y} in inches with either \
             left out, the pin of a line guide as the Size & Position window types it (one undo step named Size & Position). The axis across the guide moves it and the \
             shapes held to it follow, and the other moves nothing on the page; angle: number, optional, degrees counterclockwise from level. It turns a line guide about its pin \
             (one step named Size & Position), and the shapes and line ends held to it stay held; orientation: text, optional, horizontal, vertical or rotated, turns a line \
             guide so to lie level or upright. The value rotated changes nothing and is a step all the same, but for a guide that is rotated already; ids: array of whole numbers, optional. Several guides of one page moved together by dx and dy in one undo step named Move Objects, \
             with none of id, at, x, y, pin, orientation and angle. A guide point and a guide that is neither level nor upright move by both, and any other line guide \
             across its own direction only; shapes: array of whole numbers, optional, with ids. Shapes of the page that move by dx and dy in the same step. One held to a moved guide goes with it on that axis and is not moved twice; dx: number, optional, with \
             ids. Inches to the right (a vertical line guide moves by it); dy: number, optional, with ids, inches up (a level line guide moves by it); keys: true or false, \
             optional. The arrow keys say true, which names the step Move Objects; unit: object, optional, {x, y} with either left out, with pin or with x and y. The \
             unit of length each is to show in, by its code (IN, FT, F_I, MM, CM, PT); page: whole number, optional. The id of the page (default: the first page with the guide). \
             A guide's own move lock holds its axis: the answer lists under locked the guides held, with says, the words why, and a move held whole is refused",
            has_document,
            guide_move
        ),
        cmd!(
            "guide.delete",
            "Delete Guide",
            ["View", "Visual Aids"],
            None,
            "id: whole number, optional, the guide, with no ids; \
             ids: array of whole numbers, optional. Several guides of one page, points and lines, deleted together in one undo step named Delete (all or none), with no id; \
             page: whole number, optional. The id of the page (default: the first page with the guide or guides)",
            has_document,
            guide_delete
        ),
        cmd!(
            query "guide.list",
            "List Guides",
            [],
            None,
            "page: whole number, optional, the id of the page (default: the first page that is not a background)",
            has_document,
            guide_list
        ),
    ]
}

/// The settings as JSON, and the words they are held in.
fn settings_json(s: &SnapSettings, words: &diacraft_doc::SnapWords) -> Value {
    // A word is whatever a file holds, up to a megabyte: it is escaped and cut as other text from a file is (`shown`), so that a hostile one costs little to read.
    let word = |w: &Option<std::sync::Arc<str>>| w.as_deref().map_or(Value::Null, |t| json!(crate::shown(t, MAX_WORD_SHOWN)));
    let mut out = serde_json::Map::new();
    for (index, option) in OPTIONS.iter().enumerate() {
        out.insert(option.name.to_owned(), Value::Bool(s.get(index)));
    }
    for (index, def) in STRENGTHS.iter().enumerate() {
        out.insert(def.name.to_owned(), json!(s.strength.get(index)));
    }
    out.insert("isometric_angles".to_owned(), json!(s.angles.degrees().collect::<Vec<_>>()));
    out.insert(
        "words".to_owned(),
        json!({ "SnapSettings": word(&words.snap), "GlueSettings": word(&words.glue), "SnapExtensions": word(&words.extensions), "DynamicGridEnabled": word(&words.dynamic_grid) }),
    );
    Value::Object(out)
}

/// → the document's Snap & Glue settings, each option a boolean, the six snap strengths (`strength_ruler`, `strength_grid`, `strength_guides`, `strength_points`,
/// `strength_geometry` and `strength_extensions`: whole screen pixels from 0 to 999), `isometric_angles` in degrees, and `words`: the text of `SnapSettings`, `GlueSettings`, `SnapExtensions` and
/// `DynamicGridEnabled` as the document holds them (`null` for one it lacks). The options are the flags of those words; only the
/// two switches, `snap` and `glue`, are DiaCraft's own, kept in its part of the file. The strengths are the session's and no part of the drawing.
fn settings(s: &mut Session, _: &Value) -> Result<Value> {
    let doc = s.document_or("snap.settings")?;
    Ok(settings_json(&SnapSettings::of(doc), &doc.snap_words()))
}

/// The screen pixels `p` gives for the strength `key`: a whole number from 0 to 999, else a refusal in words.
fn pixels(p: &Value, key: &str, cmd: &str) -> Result<Option<u16>> {
    match p.get(key) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .and_then(|n| u16::try_from(n).ok())
            .filter(|n| *n <= STRENGTH_MAX)
            .map(Some)
            .ok_or_else(|| bad(cmd, format!("`{key}` must be a whole number of screen pixels from 0 to {STRENGTH_MAX}"))),
    }
}

/// The isometric angles `p` gives: an array of at most ten numbers of degrees, else a refusal in words.
fn angles(p: &Value, cmd: &str) -> Result<Option<Angles>> {
    const KEY: &str = "isometric_angles";
    let list = match p.get(KEY) {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Array(list)) => list,
        Some(_) => return Err(bad(cmd, format!("`{KEY}` must be an array of at most {MAX_ANGLES} numbers of degrees"))),
    };
    if list.len() > MAX_ANGLES {
        return Err(bad(cmd, format!("`{KEY}`: {}", NotAngles::TooMany(list.len()))));
    }
    // A value that is no number is refused as a number that is no angle is.
    let degrees: Vec<f64> = list.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)).collect();
    Angles::new(&degrees).map(Some).map_err(|why| bad(cmd, format!("`{KEY}`: {why}")))
}

/// Changes the options, the snap strengths and the isometric angles named → the settings as `snap.settings` has them. The drawing is changed (unsaved) and **no undo step is made** (they are
/// settings of View > Visual Aids, "unsaved, not undo"; undo and redo leave them as they are set); nothing changes when every value given is the one the drawing holds. **A strength changes
/// the session's alone** (never the person's settings, and no drawing): it marks nothing unsaved.
fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "snap.set";
    let mut given: Vec<(usize, bool)> = Vec::new();
    for (index, option) in OPTIONS.iter().enumerate() {
        if let Some(on) = optional_bool(p, option.name, ID)? {
            given.push((index, on));
        }
    }
    let mut strengths: Vec<(usize, u16)> = Vec::new();
    for (index, def) in STRENGTHS.iter().enumerate() {
        if let Some(px) = pixels(p, def.name, ID)? {
            strengths.push((index, px));
        }
    }
    let angles = angles(p, ID)?;
    let mut strength = s.snap_strength();
    for (index, px) in &strengths {
        strength.put(*index, *px);
    }
    let answer = s.edit_snap_setting(ID, |doc| {
        let before = SnapSettings::of(doc);
        let mut now = before;
        for (index, on) in &given {
            now.put(*index, *on);
        }
        if let Some(angles) = angles {
            now.angles = angles;
        }
        let changed = now != before;
        if changed && !now.apply(doc) {
            return Err(failed(
                ID,
                "a word of the file's DocumentSettings is text that is not a whole number or a boolean, its list of isometric angles holds something else than angles, or the file's DiaCraft data is of a version this build does not change, so these options cannot be changed here",
            ));
        }
        Ok((settings_json(&SnapSettings { strength, ..now }, &doc.snap_words()), changed))
    })?;
    s.set_snap_strength(strength);
    Ok(answer)
}

/// → `{x, y, dx, dy, hits, marks, glue, truncated, examined}` for a place, or `{left, bottom, right, top, dx, dy, ...}` for a box: where the snap would put it.
/// With `edges` the box is a resize and the answer's box is the one it comes to (and `landed`, with `keep`); with `nudge` it is one press of an arrow key and `dx` and `dy` are
/// the press; with `lock` the snap goes along that axis only; with `rotate` the answer is the turn's (`angle`, `hits`, `marks`). Nothing is changed.
fn at(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "snap.at";
    let page = required_u32(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    if doc.page(page).is_none() {
        return Err(bad(ID, format!("there is no page {page}")));
    }
    // The page as the session kept it (the window's reader made its index of the shapes and its targets there), else read here, as before.
    let read = snap_params::read_for(s, page);
    let n = |key: &str| optional_number(p, key, ID);
    let (x, y) = (n("x")?, n("y")?);
    let (left, bottom, right, top) = (n("left")?, n("bottom")?, n("right")?, n("top")?);
    let words = AtWords::of(p, ID)?;
    let moving: Vec<u32> = match p.get("ids") {
        None | Some(Value::Null) => Vec::new(),
        Some(_) => required_ids(p, "ids", ID)?,
    };
    let connect = optional_bool(p, "connect", ID)? == Some(true);
    let using = if connect { Use::Connect } else { Use::Place };
    let zoom = optional_number(p, "zoom", ID)?.unwrap_or(DEFAULT_ZOOM);
    if !crate::snap::takes_zoom(zoom) {
        return Err(bad(ID, format!("`zoom` must be a number above 0, {}", snap_params::ZOOM_WORDS)));
    }
    let scaling = snap_params::scaling_word(p.get("scaling"), ID, "scaling")?;
    let has_box = left.is_some() || bottom.is_some() || right.is_some() || top.is_some();
    // The end of a connector is a place: with a box, a resize, a press, a kept ratio or a turn it would be taken for something it does not do (a box asked as the end of a connector is
    // pulled by no place of the shapes it lines up with, and the words of a resize, a press and a turn have no end to glue), so it is refused in words.
    at_phases::refuse_connect(connect, has_box, &words, ID)?;
    if let Some((angle, radius)) = words.rotate {
        // A turn is a subject of its own: the one shape, and the pointer's angle and distance.
        if x.is_some()
            || y.is_some()
            || has_box
            || words.edges.is_some()
            || words.nudge.is_some()
            || words.lock.is_some()
            || words.keep
            || !words.hovered.is_empty()
            || words.view.is_some()
        {
            return Err(bad(
                ID,
                "`rotate` is a subject of its own: it takes `ids` and `zoom`, and no place, box, `edges`, `nudge`, `lock`, `keep`, `hovered` or `view`",
            ));
        }
        let [id] = moving.as_slice() else { return Err(bad(ID, "`rotate` turns one shape: name it in `ids`")) };
        let ask = Ask::at_zoom(zoom);
        let snapped = snap_params::run_turn(doc, read.as_deref(), page, *id, angle.to_radians(), radius, ask);
        return Ok(snapped_json(&snapped));
    }
    let subject = at_phases::subject_of((x, y), (left, bottom, right, top), words.edges, ID)?;
    at_phases::refuse_words_for_subject(subject, &words, ID)?;
    // The proportions a resize keeps are the shape's own, as it is now (`snap_resize` takes them from the shape's box the same way).
    let ratio = at_phases::kept_ratio(doc, page, &moving, words.keep, ID)?;
    let press = at_phases::press_of(&words, read.as_deref(), zoom, scaling);
    // The box the shapes align by is the box `shape.move` snaps (the box round a turned shape's paths), and the connection points of the shapes named in `ids` are pulled
    // with a box, where the box would put them.
    let bounds = at_phases::bounds_of_at(doc, page, subject, &moving);
    let own = at_phases::own_points_at(doc, page, subject, &moving, bounds.as_ref());
    // The one turned shape named in `ids` lines up by its own sides, its frame where the box is, as `shape.move` does it.
    let frame = at_phases::frame_at(doc, page, subject, &moving, bounds.as_ref());
    let ask = Ask {
        scaling,
        lock: words.lock,
        view: words.view,
        keep: words.keep,
        ratio,
        pressed: press,
        frame,
        hovered: words.hovered,
        line_end: !connect,
        ..Ask::at_zoom(zoom)
    };
    let mut snapped = snap_params::run_with(doc, read.as_deref(), subject, using, &moving, &own, ask);
    if let Some(b) = &bounds {
        snapped.corner_boxes = b.by_corners;
    }
    Ok(at_phases::at_answer(subject, &snapped, press))
}

fn axis_of(p: &Value, cmd: &str) -> Result<Axis> {
    match required_text(p, "orientation", cmd)? {
        "vertical" => Ok(Axis::X),
        "horizontal" => Ok(Axis::Y),
        _ => Err(bad(cmd, "`orientation` must be `vertical` or `horizontal`")),
    }
}

fn guide_json(page: u32, g: &crate::snap::guides::GuideInfo) -> Value {
    json!({ "page": page, "id": g.id, "orientation": if g.axis == Axis::X { "vertical" } else { "horizontal" }, "at": g.at })
}

/// The place of a guide point `p` gives: both `x` and `y`, or neither (`None`).
fn point_of(p: &Value, cmd: &str) -> Result<Option<(f64, f64)>> {
    match (optional_number(p, "x", cmd)?, optional_number(p, "y", cmd)?) {
        (None, None) => Ok(None),
        (Some(x), Some(y)) => Ok(Some((x, y))),
        _ => Err(bad(cmd, "a guide point needs both `x` and `y`")),
    }
}

fn given(p: &Value, key: &str) -> bool {
    p.get(key).is_some_and(|v| !v.is_null())
}

/// Adds a guide: a line → `{page, id, orientation, at}`, or a point → `{page, id, x, y}`.
fn guide_add(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "guide.add";
    let page = required_u32(p, "page", ID)?;
    if let Some((x, y)) = point_of(p, ID)? {
        if given(p, "orientation") || given(p, "at") {
            return Err(bad(ID, "give `x` and `y` for a guide point, or `orientation` and `at` for a line guide, not both"));
        }
        let above = s.id_floor(page);
        let point = s.edit(undo_label::ADD_GUIDE, |doc| add_guide_point(doc, page, x, y, above).map_err(|e| e.into_engine(ID)))?;
        s.note_id(page, point.id);
        return Ok(json!({ "page": page, "id": point.id, "x": point.x, "y": point.y }));
    }
    let axis = axis_of(p, ID)?;
    let at = required_number(p, "at", ID)?;
    let above = s.id_floor(page);
    let info = s.edit(undo_label::ADD_GUIDE, |doc| add_guide(doc, page, axis, at, above).map_err(|e| e.into_engine(ID)))?;
    s.note_id(page, info.id);
    Ok(guide_json(page, &info))
}

/// Moves a guide: a line → `{page, id, at, moved, locked?, says?}`, or a point or the pin of a slanted line → `{page, id, x, y, moved, locked?, says?}` (the shapes held go with it, in the
/// same step);
/// or the guides of `ids` by one offset → `{page, ids, dx, dy, moved, locked?, says?}`. A move that the guides' locks hold to nothing fails in the words of `shape.move`.
fn guide_move(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "guide.move";
    let keys = optional_bool(p, "keys", ID)?.unwrap_or(false);
    if given(p, "ids") {
        if ["id", "at", "x", "y", "pin", "orientation", "angle"].iter().any(|key| given(p, key)) {
            return Err(bad(ID, "give `ids` with `dx` and `dy`, and none of `id`, `at`, `x`, `y`, `pin`, `orientation` and `angle`"));
        }
        let mut ids = required_ids(p, "ids", ID)?;
        let mut seen = std::collections::HashSet::new();
        ids.retain(|id| seen.insert(*id));
        let (dx, dy) = (optional_number(p, "dx", ID)?, optional_number(p, "dy", ID)?);
        if dx.is_none() && dy.is_none() {
            return Err(bad(ID, "give `dx`, `dy` or both with `ids`"));
        }
        let (dx, dy) = (dx.unwrap_or(0.0), dy.unwrap_or(0.0));
        let named = optional_whole(p, "page", ID)?;
        let doc = s.document_or(ID)?;
        let page = page_for(doc, named, &ids, ID)?;
        let shapes = if given(p, "shapes") { required_ids(p, "shapes", ID)? } else { Vec::new() };
        return s.edit_if(undo_label::MOVE_OBJECTS, |doc| {
            if !shapes.is_empty() {
                return with_shapes::guides_and_shapes(doc, page, &ids, &shapes, (dx, dy));
            }
            let done = move_guides(doc, page, &ids, dx, dy).map_err(|e| e.into_engine(ID))?;
            guide_answer(json!({ "page": page, "ids": ids, "dx": dx, "dy": dy, "moved": done.moved }), &done)
        });
    }
    if ["pin", "orientation", "angle"].iter().any(|key| given(p, key)) {
        return size_position::pin_or_turn(s, p);
    }
    let id = required_u32(p, "id", ID)?;
    if let Some((x, y)) = point_of(p, ID)? {
        if given(p, "at") {
            return Err(bad(ID, "give `x` and `y` for a guide point or a slanted guide, or `at` for a level or upright one, not both"));
        }
        let page = target_page(s, p, &[id], ID)?;
        let units = size_position::units_given(p)?;
        return s.edit_if(undo_label::MOVE_OBJECTS, |doc| {
            let done = move_guide_point(doc, page, id, x, y).map_err(|e| e.into_engine(ID))?;
            let (out, moved) = guide_answer(json!({ "page": page, "id": id, "x": x, "y": y, "moved": done.moved }), &done)?;
            let named = size_position::give_units(doc, page, id, (Some(x), Some(y)), units)?;
            Ok((out, moved || named))
        });
    }
    let at = required_number(p, "at", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    s.edit_if(if keys { undo_label::MOVE_OBJECTS } else { undo_label::SET_PIN }, |doc| {
        let done = move_guide(doc, page, id, at).map_err(|e| e.into_engine(ID))?;
        guide_answer(json!({ "page": page, "id": id, "at": at, "moved": done.moved }), &done)
    })
}

/// The answer `out` of a guide's move with what the move locks held of it: refused in their words when nothing was written for them.
fn guide_answer(mut out: Value, done: &GuideMoved) -> Result<(Value, bool)> {
    crate::cmd::protect::held_whole("guide.move", done.moved, &done.locked)?;
    crate::cmd::shape::note_move_locks(&done.locked, &mut out);
    crate::cmd::protect::note_guarded(&done.guarded, &mut out);
    Ok((out, done.moved))
}

/// Deletes a guide → `{page, id}`, or the guides of `ids` together → `{page, ids}`: one step named Delete, a line or a point. The shapes held to a guide stay where they are, released.
fn guide_delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "guide.delete";
    if given(p, "ids") {
        if given(p, "id") {
            return Err(bad(ID, "give `id` for one guide or `ids` for several, not both"));
        }
        let mut ids = required_ids(p, "ids", ID)?;
        let mut seen = std::collections::HashSet::new();
        ids.retain(|id| seen.insert(*id));
        let named = optional_whole(p, "page", ID)?;
        let doc = s.document_or(ID)?;
        let page = page_for(doc, named, &ids, ID)?;
        s.edit(undo_label::DELETE, |doc| delete_guides(doc, page, &ids).map_err(|e| e.into_engine(ID)))?;
        return Ok(json!({ "page": page, "ids": ids }));
    }
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    s.edit(undo_label::DELETE, |doc| delete_guide(doc, page, id).map_err(|e| e.into_engine(ID)))?;
    Ok(json!({ "page": page, "id": id }))
}

/// → `{page, guides: [{id, orientation, at, angle, pin}], points: [{id, x, y}], left_out}`: the page's line guides, its guide points, and how many guides could not be read. A guide that is
/// neither level nor upright has the orientation `rotated` and no `at`.
fn guide_list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "guide.list";
    let doc = s.document_or(ID)?;
    let page = match optional_whole(p, "page", ID)? {
        Some(page) => page,
        None => doc.first_foreground_page().map(|pg| pg.id).ok_or_else(|| bad(ID, "the document has no pages"))?,
    };
    let guides = read_guides(doc, page).ok_or_else(|| bad(ID, format!("there is no page {page}")))?;
    let pin = |(x, y): (f64, f64)| json!({ "x": x, "y": y });
    let along = guides.lines.iter().map(|g| {
        let (orientation, angle) = if g.axis == Axis::X { ("vertical", 90.0) } else { ("horizontal", 0.0) };
        json!({ "id": g.id, "orientation": orientation, "at": g.at, "angle": angle, "pin": pin(g.pin) })
    });
    let slanted =
        guides.slanted.iter().map(|g| json!({ "id": g.id, "orientation": "rotated", "angle": (g.angle * 1.0e9).round() / 1.0e9, "pin": pin(g.pin) }));
    let listed: Vec<Value> = along.chain(slanted).collect();
    let points: Vec<Value> = guides.points.iter().map(|g| json!({ "id": g.id, "x": g.x, "y": g.y })).collect();
    Ok(json!({ "page": page, "guides": listed, "points": points, "left_out": guides.left_out }))
}
