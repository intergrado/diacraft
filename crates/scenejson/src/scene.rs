//! Temporary typed source records; retained only while constructing cells.
mod inner;
pub(crate) mod last_keys;
mod points;

pub(crate) use inner::{Corner, EllipseArc};

use crate::setting::Setting;
use crate::{
    ErrorKind, ImportError, json,
    model::price::{POINT, RECORD},
    work::Budget,
};
use inner::Inner;
use last_keys::LastKeys;
use serde::{Deserialize, Deserializer};
use std::collections::BTreeSet;

/// The element types the source editor keeps when it loads a file (`draw` is read as `line`, `selection` is an editor helper). Any other type is dropped.
const KNOWN_TYPES: [&str; 14] = [
    "rectangle",
    "diamond",
    "ellipse",
    "text",
    "line",
    "arrow",
    "freedraw",
    "image",
    "frame",
    "magicframe",
    "iframe",
    "embeddable",
    "stickynote",
    "selection",
];

const SIZED_KEYS: &str = "startArrowhead|endArrowhead|strokeColor|backgroundColor|strokeWidth|strokeStyle|fillStyle|opacity|roughness|fontSize|fontFamily|textAlign|verticalAlign|lineHeight|strokeSharpness|font";

#[derive(Debug, Deserialize)]
pub(crate) struct Binding {
    /// The id of the element held. A binding that names none has an empty one, which no element has: its end is left free.
    #[serde(default, rename = "elementId", deserialize_with = "or_default")]
    pub target: String,
    #[serde(default, rename = "focus")]
    pub focus: Option<f64>,
    #[serde(default, rename = "gap")]
    pub gap: Option<f64>,
    #[serde(default, rename = "fixedPoint")]
    pub fixed_point: Option<[Option<f64>; 2]>,
    #[serde(default, rename = "mode")]
    pub mode: Option<String>,
}

#[derive(Debug, Deserialize)]
pub(crate) struct BoundElement {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: String,
}

#[derive(Debug, Default, Deserialize)]
pub(crate) struct Element {
    #[serde(default, deserialize_with = "or_default")]
    pub id: String,
    #[serde(default, rename = "frameId")]
    pub frame: Option<String>,
    #[serde(default, rename = "name")]
    pub name: Option<String>,
    #[serde(default, rename = "fileId")]
    pub file: Option<String>,
    #[serde(default, deserialize_with = "or_default")]
    pub scale: Vec<Option<f64>>,
    #[serde(default)]
    pub crop: Setting,
    #[serde(default, rename = "containerId")]
    pub container: Option<String>,
    #[serde(default, rename = "boundElements")]
    pub bound: Option<Vec<BoundElement>>,
    #[serde(default, rename = "labelPosition")]
    pub label_position: Option<f64>,
    #[serde(default, rename = "type", deserialize_with = "or_default")]
    pub kind: String,
    #[serde(default, deserialize_with = "or_default")]
    pub x: f64,
    #[serde(default, deserialize_with = "or_default")]
    pub y: f64,
    #[serde(default, deserialize_with = "or_default")]
    pub width: f64,
    #[serde(default, deserialize_with = "or_default")]
    pub height: f64,
    #[serde(default, deserialize_with = "or_default")]
    pub angle: f64,
    #[serde(default, rename = "isDeleted", deserialize_with = "or_default")]
    pub deleted: bool,
    #[serde(default, rename = "groupIds", deserialize_with = "or_default")]
    pub groups: Vec<String>,
    #[serde(default, rename = "points", deserialize_with = "or_default")]
    pub saved_points: points::SavedPoints,
    /// The points of `saved_points` that are two numbers.
    #[serde(skip)]
    pub points: Vec<[f64; 2]>,
    #[serde(default, deserialize_with = "or_default")]
    pub pressures: Vec<Option<f64>>,
    #[serde(default, rename = "startBinding")]
    pub start_binding: Option<Binding>,
    #[serde(default, rename = "endBinding")]
    pub end_binding: Option<Binding>,
    #[serde(default, rename = "startArrowhead")]
    pub start_arrow: Setting,
    #[serde(default, rename = "endArrowhead")]
    pub end_arrow: Setting,
    #[serde(default)]
    pub roundness: Setting,
    /// Older files' spelling of rounded corners, `round` or `sharp`.
    #[serde(default, rename = "strokeSharpness")]
    pub sharpness: Setting,
    /// Older files' spelling of a text's size and family, such as "20px Virgil".
    #[serde(default)]
    pub font: Setting,
    #[serde(skip)]
    pub arc: EllipseArc,
    #[serde(skip)]
    pub corner: Corner,
    #[serde(skip)]
    pub constant_width: bool,
    #[serde(skip)]
    pub degenerate: bool,
    #[serde(skip)]
    pub point_centre: [f64; 2],
    #[serde(default, rename = "strokeColor")]
    pub stroke: Setting,
    #[serde(default, rename = "backgroundColor")]
    pub background: Setting,
    #[serde(default, rename = "strokeWidth")]
    pub stroke_width: Setting,
    #[serde(default, rename = "strokeStyle")]
    pub stroke_style: Setting,
    #[serde(default, rename = "fillStyle")]
    pub fill_style: Setting,
    #[serde(default, rename = "opacity")]
    pub opacity: Setting,
    #[serde(default, rename = "roughness")]
    pub roughness: Setting,
    #[serde(default, rename = "fontSize")]
    pub font_size: Setting,
    #[serde(default, rename = "fontFamily")]
    pub font_family: Setting,
    #[serde(default, rename = "textAlign")]
    pub text_align: Setting,
    #[serde(default, rename = "verticalAlign")]
    pub vertical_align: Setting,
    #[serde(default, rename = "lineHeight")]
    pub line_height: Setting,
    #[serde(default, deserialize_with = "or_default")]
    pub locked: bool,
    #[serde(default, rename = "text")]
    pub text: Option<String>,
    #[serde(default, rename = "originalText")]
    pub original_text: Option<String>,
    #[serde(default, rename = "link")]
    pub link: Option<String>,
    /// The seed of the hand-drawn look.
    #[serde(default)]
    pub seed: Setting,
    /// Whether the file gives the element no id, or one that an earlier element has, so that `id` is not its own.
    #[serde(skip)]
    pub renamed: bool,
}

pub(crate) struct Scene {
    pub elements: Vec<Element>,
    pub background: Setting,
    /// Whether a key of the root is written twice.
    pub repeated: bool,
}

/// What the walk of one element finds before it is read.
struct Walked {
    /// Which of x, y, width and height the file wrote (`null` counts as left out).
    written: [bool; 4],
    inner: Inner,
    /// The places of the last value of each key of the element that is read.
    last: LastKeys,
    /// How many items of its `boundElements` name no element.
    unnamed: u64,
    /// Whether a key is written twice, in the element or in what it holds.
    repeated: bool,
}

type Each = for<'a, 'b> fn(&'a mut Budget<'b>) -> Result<(), ImportError>;

fn sized(key: &str) -> bool {
    SIZED_KEYS.split('|').any(|k| k == key)
}

/// A value the file may leave out or write as `null`: both read as the type's default (a repair of a position or a size is counted by `repair`).
fn or_default<'de, D: Deserializer<'de>, T: Deserialize<'de> + Default>(d: D) -> Result<T, D::Error> {
    Ok(Option::<T>::deserialize(d)?.unwrap_or_default())
}

pub(crate) fn decode(bytes: &[u8], budget: &mut Budget<'_>) -> Result<Scene, ImportError> {
    let root = LastKeys::of(last_keys::ROOT, bytes)?;
    let mut repeated = root.repeated;
    let page_background = match root.value(bytes, "appState") {
        Some(raw) => background(raw, &mut repeated)?,
        None => Setting::Missing,
    };
    let mut elements = Vec::new();
    let mut ids = BTreeSet::new();
    // The places of the elements that have no id or repeat one: each is given a new id once every element's own id is known.
    let mut renamed = Vec::new();
    // Only the last `elements` is taken up, and only now that the root is walked: one that loses costs nothing and leaves nothing.
    match root.value(bytes, "elements") {
        // A scene with no elements, or `null`, is an empty drawing.
        None | Some(b"null") => budget.note("elements_missing", "elements")?,
        Some(list) => json::array(list, |raw| {
            if raw.first() != Some(&b'{') {
                budget.charge(1, 0)?;
                return budget.note("element_dropped", "no object");
            }
            if elements.len() >= budget.limits.max_elements.min(100_000) {
                return Err(ImportError::limit());
            }
            budget.charge(u64::try_from(raw.len()).map_err(|_| ImportError::limit())?, RECORD)?;
            let (e, repeated) = take(raw, &mut ids, budget)?;
            if repeated {
                renamed.try_reserve(1).map_err(|_| memory())?;
                renamed.push(elements.len());
            }
            elements.try_reserve(1).map_err(|_| memory())?;
            elements.push(e);
            budget.report.work.elements += 1;
            Ok(())
        })?,
    }
    renumber(&mut elements, &renamed, &mut ids, budget)?;
    Ok(Scene { elements, background: page_background, repeated })
}

/// The page colour that `appState` names last.
fn background(raw: &[u8], repeated: &mut bool) -> Result<Setting, ImportError> {
    if raw == b"null" {
        return Ok(Setting::Missing);
    }
    let mut last = LastKeys::new(&["viewBackgroundColor"]);
    json::object(raw, |key, span| {
        if key == "viewBackgroundColor" {
            json::capped_string(raw.get(span.clone()).ok_or_else(ImportError::malformed)?, 256)?;
            if span.len() > 1538 {
                return Err(ImportError::limit());
            }
        }
        last.see(key, span);
        Ok(())
    })?;
    *repeated |= last.repeated;
    match last.value(raw, "viewBackgroundColor") {
        Some(colour) => serde_json::from_slice(colour).map_err(|_| ImportError::malformed()),
        None => Ok(Setting::Missing),
    }
}

fn precheck(raw: &[u8], budget: &mut Budget<'_>) -> Result<Walked, ImportError> {
    let mut walked = Walked { written: [false; 4], inner: Inner::default(), last: LastKeys::new(last_keys::ELEMENT), unnamed: 0, repeated: false };
    json::object(raw, |key, span| {
        let value = raw.get(span.clone()).ok_or_else(ImportError::malformed)?;
        let present = value != b"null";
        walked.last.see(key, span.clone());
        if let Some(at) = ["x", "y", "width", "height"].iter().position(|k| *k == key) {
            walked.written[at] = present;
        }
        let string_cap = match key {
            "id" | "containerId" | "frameId" | "fileId" => Some(budget.limits.max_id_bytes.min(256)),
            "text" | "originalText" | "link" | "name" => Some(budget.limits.max_label_bytes.min(1 << 20)),
            "type" => Some(256),
            _ if sized(key) => Some(256),
            _ => None,
        };
        if let Some(cap) = string_cap {
            json::capped_string(value, cap)?;
        }
        if key == "boundElements" {
            let (unnamed, repeated) = capped_bound(value, budget)?;
            walked.unnamed = unnamed;
            walked.repeated |= repeated;
        }
        walked.repeated |= walked.inner.read(key, value)?;
        if matches!(key, "roundness" | "crop" | "seed") {
            // Read as an object or a number, and kept as it is when the file writes a text there.
            budget.charge(0, u64::try_from(span.len()).map_err(|_| ImportError::limit())?)?;
        }
        // A list written as `null` is a list left out.
        match key {
            "scale" if present => counted_array(value, 2, budget, |_| Ok(()))?,
            "pressures" if present => counted_array(value, budget.limits.max_points_each.min(20_000), budget, |b| b.charge(1, 32))?,
            "points" if present => counted_array(value, budget.limits.max_points_each.min(20_000), budget, |b| {
                b.report.work.points = b.report.work.points.checked_add(1).ok_or_else(ImportError::limit)?;
                if b.report.work.points > u64::try_from(b.limits.max_points_total.min(1_000_000)).map_err(|_| ImportError::limit())? {
                    return Err(ImportError::limit());
                }
                b.charge(1, POINT)
            })?,
            "groupIds" if present => capped_groups(value, budget)?,
            _ => {}
        }
        if matches!(key, "startBinding" | "endBinding") {
            walked.repeated |= capped_binding(value, budget)?;
        }
        let max = if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 };
        if matches!(key, "id" | "type" | "containerId" | "fileId" | "frameId") && span.len() > max.saturating_mul(6).saturating_add(2) {
            return Err(ImportError::limit());
        }
        let label = matches!(key, "text" | "originalText" | "link" | "name");
        if !label && !sized(key) {
            return Ok(());
        }
        let cap = if label { budget.limits.max_label_bytes.min(1 << 20) } else { 256 };
        if span.len() > cap.saturating_mul(6).saturating_add(2) {
            return Err(ImportError::limit());
        }
        Ok(())
    })?;
    walked.repeated |= walked.last.repeated;
    Ok(walked)
}

fn counted_array(list: &[u8], cap: usize, b: &mut Budget<'_>, each: Each) -> Result<(), ImportError> {
    let mut count = 0usize;
    json::array(list, |_| {
        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
        if count > cap {
            return Err(ImportError::limit());
        }
        each(b)
    })
}

/// Whether a key of the binding is written twice.
fn capped_binding(binding: &[u8], budget: &Budget<'_>) -> Result<bool, ImportError> {
    let mut last = LastKeys::new(last_keys::BINDING);
    if binding != b"null" {
        json::object(binding, |field, value| {
            last.see(field, value.clone());
            if matches!(field, "elementId" | "mode") {
                json::capped_string(
                    binding.get(value.clone()).ok_or_else(ImportError::malformed)?,
                    if field == "elementId" { budget.limits.max_id_bytes.min(256) } else { 256 },
                )?;
            }
            if field == "elementId" && value.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2) {
                return Err(ImportError::limit());
            }
            Ok(())
        })?;
    }
    Ok(last.repeated)
}

/// How many items of `boundElements` name no element, and whether a key of an item is written twice. An item that is no object names none.
fn capped_bound(list: &[u8], budget: &mut Budget<'_>) -> Result<(u64, bool), ImportError> {
    let (mut unnamed, mut repeated) = (0u64, false);
    if list != b"null" {
        let mut count = 0usize;
        json::array(list, |item| {
            count = count.checked_add(1).ok_or_else(ImportError::limit)?;
            if count > budget.limits.max_elements.min(100_000) {
                return Err(ImportError::limit());
            }
            budget.charge(1, 1024)?;
            let mut last = LastKeys::new(last_keys::BOUND);
            if item.first() == Some(&b'{') {
                json::object(item, |key, span| {
                    if matches!(key, "id" | "type") {
                        json::capped_string(
                            item.get(span.clone()).ok_or_else(ImportError::malformed)?,
                            if key == "id" { budget.limits.max_id_bytes.min(256) } else { 256 },
                        )?;
                    }
                    last.see(key, span);
                    Ok(())
                })?;
            }
            if item.len() > 4096 {
                return Err(ImportError::limit());
            }
            repeated |= last.repeated;
            if !last.names_an_element(item) {
                unnamed = unnamed.checked_add(1).ok_or_else(ImportError::limit)?;
            }
            Ok(())
        })?;
    }
    Ok((unnamed, repeated))
}

fn capped_groups(list: &[u8], budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let mut count = 0usize;
    json::array(list, |id| {
        count = count.checked_add(1).ok_or_else(ImportError::limit)?;
        if count > budget.limits.max_group_depth.min(64) || id.len() > budget.limits.max_id_bytes.min(256).saturating_mul(6).saturating_add(2) {
            return Err(ImportError::limit());
        }
        json::capped_string(id, budget.limits.max_id_bytes.min(256))?;
        budget.charge(u64::try_from(id.len()).map_err(|_| ImportError::limit())?, 512)
    })
}

fn take(raw: &[u8], ids: &mut BTreeSet<String>, budget: &mut Budget<'_>) -> Result<(Element, bool), ImportError> {
    let walked = precheck(raw, budget)?;
    // `serde` refuses a field written twice, and an item without an `id` or a `type`: it is given the element without them.
    let plain = if walked.repeated || walked.unnamed > 0 {
        let size = u64::try_from(raw.len()).map_err(|_| ImportError::limit())?;
        budget.charge(size, size)?;
        Some(walked.last.object(raw)?)
    } else {
        None
    };
    let mut e: Element = serde_json::from_slice(plain.as_deref().unwrap_or(raw)).map_err(|_| ImportError::malformed())?;
    e.points = std::mem::take(&mut e.saved_points.kept);
    (e.corner, e.constant_width, e.arc) = (walked.inner.corner, walked.inner.constant_width, walked.inner.arc);
    let repeated = admit(&mut e, ids, budget)?;
    crate::legacy::upgrade(&mut e, budget)?;
    repair(&mut e, walked.written, budget)?;
    // What is repaired of an element that is drawn is counted.
    if !e.deleted {
        if walked.repeated {
            budget.note("key_repeated", &e.id)?;
        }
        for _ in 0..walked.unnamed {
            budget.note("label_inconsistent", &e.id)?;
        }
    }
    Ok((e, repeated))
}

/// The new ids of the elements at `renamed`, which have none or repeat one: `~1`, `~2` and on, each one that no element of the file holds, so that what the file says
/// of an id is about the element that holds it first. The counter only rises, so a file of many repeats costs linear work. What is repaired of an element that is
/// drawn is counted.
fn renumber(elements: &mut [Element], renamed: &[usize], ids: &mut BTreeSet<String>, budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let mut fresh: u64 = 0;
    for &at in renamed {
        let candidate = loop {
            fresh = fresh.checked_add(1).ok_or_else(ImportError::limit)?;
            let candidate = format!("~{fresh}");
            budget.identity(candidate.len(), ids.len())?;
            if !ids.contains(&candidate) {
                break candidate;
            }
        };
        ids.insert(candidate.clone());
        let e = elements.get_mut(at).ok_or_else(ImportError::malformed)?;
        e.renamed = true;
        let old = std::mem::replace(&mut e.id, candidate);
        if !e.deleted {
            budget.note("id_repaired", &old)?;
        }
    }
    Ok(())
}

/// What a parsed element is: its type (`draw` is read as `line`, a helper or a type the editor does not know is not drawn), its identity, its references and its label
/// position. True for an element with no id, or with one an earlier element has: it is given a new id by [`renumber`], and what other elements say of the old id is about
/// the first holder.
fn admit(e: &mut Element, ids: &mut BTreeSet<String>, budget: &mut Budget<'_>) -> Result<bool, ImportError> {
    if e.id.len() > budget.limits.max_id_bytes.min(256) || e.kind.len() > 256 {
        return Err(ImportError::limit());
    }
    // Selection rectangles are editor helpers, not drawing content, and any other type the editor does not know is dropped as the editor drops it, and counted.
    // Identity and budgets still apply to them all.
    if e.kind == "draw" {
        e.kind = String::from("line");
    }
    e.deleted |= e.kind == "selection";
    if !e.deleted && !KNOWN_TYPES.contains(&e.kind.as_str()) {
        budget.note("element_dropped", &e.kind)?;
        e.deleted = true;
    }
    if !e.deleted && is_deleted_on_opening(e) {
        budget.note("empty_element_dropped", &e.id)?;
        e.deleted = true;
    }
    // What is repaired of an element that is drawn is counted; the same repair of one that is not drawn is made without a count.
    let live = !e.deleted;
    // A group of no name is no group.
    e.groups.retain(|g| !g.is_empty());
    budget.identity(e.id.len(), ids.len())?;
    let repeated = e.id.is_empty() || ids.contains(&e.id);
    if !repeated {
        ids.insert(e.id.clone());
    }
    let cap = budget.limits.max_id_bytes.min(256);
    if e.file.as_ref().is_some_and(|s| s.len() > cap)
        || e.container.as_ref().is_some_and(|s| s.len() > cap)
        || e.bound.iter().flatten().any(|v| v.id.len() > cap || v.kind.len() > 256)
    {
        return Err(ImportError::limit());
    }
    for binding in [&e.start_binding, &e.end_binding].into_iter().flatten() {
        if binding.target.len() > cap || binding.mode.as_ref().is_some_and(|s| s.len() > 256) {
            return Err(ImportError::limit());
        }
    }
    if let Some(v) = e.label_position {
        let (held, clamped) = held_on_path(v);
        e.label_position = held;
        if clamped && live {
            budget.note("label_position_clamped", &e.id)?;
        }
    }
    Ok(repeated)
}

/// Whether the source editor deletes the element when it opens a file: a text of no words, an arrow of two points that lie within 0.1 px of each other, and any other
/// element whose width and height are both 0, a line only where its points go nowhere too. A freehand stroke stays, for it is the editor's dot. A line or an arrow with fewer
/// than two points is judged as it is mended, its two points at the corners of its box.
fn is_deleted_on_opening(e: &Element) -> bool {
    const NEAR: f64 = 0.1;
    let sizeless = e.width == 0.0 && e.height == 0.0;
    match (e.kind.as_str(), e.points.as_slice()) {
        ("text", _) => e.text.as_deref().is_none_or(str::is_empty),
        ("freedraw", _) => false,
        ("arrow", [[ax, ay], [zx, zy]]) => (ax - zx).abs() <= NEAR && (ay - zy).abs() <= NEAR,
        ("arrow", [_, _, ..]) => false,
        ("arrow", _) => e.width.abs() <= NEAR && e.height.abs() <= NEAR,
        ("line", [first, rest @ ..]) if !rest.is_empty() => sizeless && rest.iter().all(|point| point == first),
        _ => sizeless,
    }
}

/// A label position held within 0 to 1, as the source editor holds it, and whether it had to be moved there; one that is no number is none.
fn held_on_path(v: f64) -> (Option<f64>, bool) {
    if !v.is_finite() {
        return (None, false);
    }
    if (0.0..=1.0).contains(&v) { (Some(v), false) } else { (Some(v.clamp(0.0, 1.0)), true) }
}

/// The numbers of a parsed element: their range, the position or size the file leaves out (0), a negative size (turned positive with the position moved, as the source
/// editor does, but for a path, whose points are measured from the position), the two points a line or arrow with fewer than two is given (a freehand stroke with none
/// has nothing to draw), and the centre of its points.
fn repair(e: &mut Element, written: [bool; 4], budget: &mut Budget<'_>) -> Result<(), ImportError> {
    let live = !e.deleted;
    let in_range = |n: f64| n.is_finite() && n.abs() <= budget.limits.max_coord.min(1_000_000.);
    if !e.points.iter().flatten().copied().all(in_range) || ![e.x, e.y, e.width, e.height].into_iter().all(in_range) || !e.angle.is_finite() {
        return Err(bad_number());
    }
    if live && !written.iter().all(|w| *w) {
        budget.note("geometry_defaulted", &e.id)?;
    }
    if e.width < 0.0 || e.height < 0.0 {
        // A path's saved points are measured from its position, and its size is only the spread of them: the sign is all that is wrong.
        if matches!(e.kind.as_str(), "line" | "arrow") && e.points.len() >= 2 || e.kind == "freedraw" && !e.points.is_empty() {
            (e.width, e.height) = (e.width.abs(), e.height.abs());
        } else {
            (e.x, e.width) = turned(e.x, e.width);
            (e.y, e.height) = turned(e.y, e.height);
        }
        if live {
            budget.note("size_repaired", &e.id)?;
        }
    }
    points::repair(e, live, budget)?;
    e.angle %= std::f64::consts::TAU;
    if !e.deleted && !matches!(e.kind.as_str(), "line" | "arrow" | "freedraw") && (e.width == 0.0 || e.height == 0.0) {
        e.degenerate = true;
        e.width = e.width.max(1.0);
        e.height = e.height.max(1.0);
        budget.note("degenerate_shape", &e.id)?;
    }
    Ok(())
}

/// A position and a size along one axis, a negative size turned positive with the position moved by it, so that the box keeps the place the file gives it.
fn turned(at: f64, size: f64) -> (f64, f64) {
    if size < 0.0 { (at + size, -size) } else { (at, size) }
}

/// The lowest and the highest corner of the box of `points`, or `None` when there are none.
fn points_box(points: &[[f64; 2]]) -> Option<([f64; 2], [f64; 2])> {
    let first = *points.first()?;
    Some(points.iter().fold((first, first), |(lo, hi), [x, y]| ([lo[0].min(*x), lo[1].min(*y)], [hi[0].max(*x), hi[1].max(*y)])))
}

pub(crate) fn bad_number() -> ImportError {
    ImportError::new(ErrorKind::InvalidNumber, "scenejson_bad_number", "the scene has a nonfinite or out-of-range coordinate")
}

pub(crate) fn memory() -> ImportError {
    ImportError::new(ErrorKind::OutOfMemory, "scenejson_out_of_memory", "there is not enough memory to import the scene")
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/scenejson/src/scene/kani_proofs.rs"]
mod kani_proofs;
