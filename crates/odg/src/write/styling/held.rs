//! The held graphic values of a new shape, written into its automatic style while their stamps still match the cells.
//!
//! A shape the `.odg` reader made keeps, beside the stand-in cells, what the file said that the cells can only approximate (a fill's hatch, gradient
//! or picture and its opacity gradient's name, a line's dash and join, the markers and widths of its ends that DiaCraft did not write, its shadow,
//! and its text area's alignment, padding and writing mode), each as the file wrote it, with the stamp of the cells it stands beside
//! (`read/kept/held.rs`). **A value whose stamp still matches is written as held**, over what the cells would write for the same attribute; one whose
//! cells changed is not, and the style is written from the cells alone. An edit does not drop the value, so an undo that puts the cells back makes it
//! good again (§3.3). An attribute this module has no place for (a `loext:` one, or a prefix other than the ones ODF's own namespaces are given) is
//! left out, and the model keeps it.

mod no_fill_now;
mod of_copy;

pub use of_copy::held_of_copy;

use diacraft_doc::{Held, HeldGroup, Shape};

use super::dash::DashKey;
use super::stylemap::{GRAPHIC, Op, Val};
use crate::read::kept::no_path::says_no_path;
use crate::read::values::names::Ns;
use crate::read::{HeldEnd as End, HeldValue as Value, cells_give_dash, kind_of_held, value_of_fill, value_of_held_fill};

/// Whether the held value `held` is a path of an outline `sheet` no longer has (a connector's `svg:d` and `draw:line-skew`, or the record that it has no path, and a path's `svg:d`): its stamp is not
/// that of the `Geometry` sections now, so the writer writes the path from the cells, and the save check does not ask for this one.
pub fn is_stale_path(held: &Held, sheet: &diacraft_doc::Sheet) -> bool {
    held.group == HeldGroup::Geometry
        && (held.attrs.get("svg:d").is_some() || held.attrs.get("draw:line-skew").is_some() || says_no_path(held))
        // A connector's route and a path's data are stamped alike.
        && held.stamp != Value::Route.stamp(sheet)
}

/// Whether the held value `held` is the record of a custom shape's own geometry element that is the shape's outline no more: the `Geometry` sections of `sheet`, or the rows of its equations, are not
/// as they were read, so the writer writes the element from the cells, and the save check does not ask for the file's.
pub fn is_stale_outline(held: &Held, sheet: &diacraft_doc::Sheet) -> bool {
    is_outline_record(held) && held.stamp.is_some() && held.stamp != Value::EnhancedGeometry.stamp(sheet)
}

/// The namespace and the local name an attribute of a held value is written under, by the name the file wrote it with: only the attributes the reader holds.
fn attribute(name: &str) -> Option<(Ns, &'static str)> {
    Some(match name {
        "draw:fill" => (Ns::Draw, "fill"),
        "draw:fill-gradient-name" => (Ns::Draw, "fill-gradient-name"),
        "draw:fill-hatch-name" => (Ns::Draw, "fill-hatch-name"),
        "draw:fill-color" => (Ns::Draw, "fill-color"),
        "draw:fill-hatch-solid" => (Ns::Draw, "fill-hatch-solid"),
        "draw:fill-image-name" => (Ns::Draw, "fill-image-name"),
        "draw:fill-image-width" => (Ns::Draw, "fill-image-width"),
        "draw:fill-image-height" => (Ns::Draw, "fill-image-height"),
        "draw:fill-image-ref-point" => (Ns::Draw, "fill-image-ref-point"),
        "draw:fill-image-ref-point-x" => (Ns::Draw, "fill-image-ref-point-x"),
        "draw:fill-image-ref-point-y" => (Ns::Draw, "fill-image-ref-point-y"),
        "draw:opacity-name" => (Ns::Draw, "opacity-name"),
        "draw:stroke" => (Ns::Draw, "stroke"),
        "draw:stroke-dash" => (Ns::Draw, "stroke-dash"),
        "draw:stroke-dash-names" => (Ns::Draw, "stroke-dash-names"),
        "draw:stroke-linejoin" => (Ns::Draw, "stroke-linejoin"),
        "draw:marker-start" => (Ns::Draw, "marker-start"),
        "draw:marker-start-width" => (Ns::Draw, "marker-start-width"),
        "draw:marker-start-center" => (Ns::Draw, "marker-start-center"),
        "draw:marker-end" => (Ns::Draw, "marker-end"),
        "draw:marker-end-width" => (Ns::Draw, "marker-end-width"),
        "draw:marker-end-center" => (Ns::Draw, "marker-end-center"),
        "draw:shadow" => (Ns::Draw, "shadow"),
        "draw:shadow-color" => (Ns::Draw, "shadow-color"),
        "draw:shadow-opacity" => (Ns::Draw, "shadow-opacity"),
        "draw:shadow-offset-x" => (Ns::Draw, "shadow-offset-x"),
        "draw:shadow-offset-y" => (Ns::Draw, "shadow-offset-y"),
        "draw:textarea-vertical-align" => (Ns::Draw, "textarea-vertical-align"),
        "fo:padding" => (Ns::Fo, "padding"),
        "style:writing-mode" => (Ns::Style, "writing-mode"),
        _ => return None,
    })
}

/// Which value a held entry is, from its group and the attributes it holds (`read/kept/held.rs` makes each value of one group from its own attributes): `None` for a value that is no
/// graphic property of a style (the frame, the geometry, the layer and a glue point: they are the element's or the row's), and for the tab stops (an element of their own).
pub(super) fn value_of(held: &Held) -> Option<Value> {
    let has = |name: &str| held.attrs.get(name).is_some();
    match held.group {
        HeldGroup::Fill => {
            if has("draw:opacity-name") {
                Some(Value::FillOpacity)
            } else {
                Some(value_of_fill(held.attrs.get("draw:fill")))
            }
        }
        HeldGroup::Line => {
            if has("draw:stroke-dash") {
                Some(Value::Dash)
            } else if has("draw:stroke") {
                Some(Value::DashStroke)
            } else if has("draw:stroke-linejoin") || has("svg:stroke-linecap") {
                // Both are stamped by `LineCap`; a cap held empty says that the file named none (4).
                Some(Value::LineJoin)
            } else {
                None
            }
        }
        HeldGroup::LineEnds => {
            let begin = has("draw:marker-start") || has("draw:marker-start-width") || has("draw:marker-start-center");
            let end = has("draw:marker-end") || has("draw:marker-end-width") || has("draw:marker-end-center");
            let end_of = match (begin, end) {
                (true, false) => End::Begin,
                (false, true) => End::End,
                // A value is one end's: an entry that holds both is not one this reader made.
                _ => return None,
            };
            // A marker DiaCraft did not write is named; the width of a marker it wrote is held with no name.
            let foreign = has("draw:marker-start") || has("draw:marker-end");
            Some(if foreign { Value::ForeignMarker(end_of) } else { Value::OwnMarkerWidth(end_of) })
        }
        HeldGroup::Shadow => Some(Value::Shadow),
        HeldGroup::Text => {
            if has("draw:textarea-vertical-align") {
                Some(Value::TextJustify)
            } else if has("fo:padding") {
                Some(Value::TextPadding)
            } else if has("style:writing-mode") {
                Some(Value::TextWriting)
            } else {
                None
            }
        }
        HeldGroup::Frame | HeldGroup::Glue | HeldGroup::Geometry | HeldGroup::Link | HeldGroup::Table => None,
    }
}

/// Whether the line end of `shape` whose number is the cell `arrow` has another program's marker, which its style names again as the file did while the cells of the end are as they were read.
pub(crate) fn has_another_marker(shape: &Shape, arrow: &str) -> bool {
    let end = match arrow {
        "BeginArrow" => End::Begin,
        "EndArrow" => End::End,
        _ => return false,
    };
    let (value, held) = (Value::ForeignMarker(end), shape.ext.get().map(|slot| slot.odf.held.as_slice()).unwrap_or_default());
    held.iter().any(|held| value_of(held) == Some(value) && held.stamp == value.stamp(&shape.sheet))
}

/// The attributes a held value **says whole while its stamp holds**, so that the cells' stand-ins for any of them are not written beside it: **a fill** says its kind and the names of its gradient, hatch and picture as the style wrote them, and what it leaves unsaid the style's parent says
/// (a `draw:fill="solid"` written from the cells beside a name alone would take the parent's gradient away); **a line end of another program's marker** says its marker, width and centre, and a width it
/// leaves unsaid is the parent's (a width worked out from the cells would be added beside a marker named alone). The other values say only their own attributes.
fn says_whole(value: Value) -> &'static [(Ns, &'static str)] {
    const FILL: [(Ns, &str); 4] =
        [(Ns::Draw, "fill"), (Ns::Draw, "fill-gradient-name"), (Ns::Draw, "fill-hatch-name"), (Ns::Draw, "fill-image-name")];
    const BEGIN: [(Ns, &str); 3] = [(Ns::Draw, "marker-start"), (Ns::Draw, "marker-start-width"), (Ns::Draw, "marker-start-center")];
    const END: [(Ns, &str); 3] = [(Ns::Draw, "marker-end"), (Ns::Draw, "marker-end-width"), (Ns::Draw, "marker-end-center")];
    // (A hatch says its ground too: the cell of its lines' colour is no colour of a fill.)
    const HATCH: [(Ns, &str); 6] = [
        (Ns::Draw, "fill"),
        (Ns::Draw, "fill-gradient-name"),
        (Ns::Draw, "fill-hatch-name"),
        (Ns::Draw, "fill-image-name"),
        (Ns::Draw, "fill-color"),
        (Ns::Draw, "fill-hatch-solid"),
    ];
    match value {
        Value::FillStyle => &FILL,
        Value::HatchFill => &HATCH,
        Value::ForeignMarker(End::Begin) => &BEGIN,
        Value::ForeignMarker(End::End) => &END,
        _ => &[],
    }
}

/// Puts the attributes of the shape's held graphic values that are still good into `ops`, the attributes of the new automatic graphic style: **a held attribute replaces the op that
/// writes the same attribute** (the cells' stand-in for it), and is put after the others. Nothing changes for a shape that holds no value, or whose values are stale.
///
/// **A held value whose stamp holds says the cells it was stamped by**, as the reader made them from it, so those cells are no tier 2 (a dashed line's `LinePattern`, a shadow's
/// six cells): they are put in `said`. Only a shape an `.odg` reader made holds values.
///
/// `is_line`: the shape is written as a line or a dimension line, which a reader gives flat ends where nothing names a cap ([`leave_the_cap_unsaid`]).
pub(crate) fn graphic_ops_said(shape: &Shape, is_line: bool, ops: &mut Vec<Op>, said: &mut Vec<&'static str>) {
    let Some(slot) = shape.ext.get() else { return };
    graphic_ops_of(&shape.sheet, &slot.odf.held, ops, said);
    leave_the_cap_unsaid(shape, is_line, ops, said);
}

/// Writes no cap for a shape whose file named none, while its `LineCap` is the flat one that the reader gave it (4). **The reader gives it to a line and to a dash alone**, so
/// the cap is written for a shape that is neither any more: a dashed outline that a theme or another master draws whole. The cap of a theme is none of the reader's: DiaCraft's data says it.
fn leave_the_cap_unsaid(shape: &Shape, is_line: bool, ops: &mut Vec<Op>, said: &mut Vec<&'static str>) {
    if !(is_line || is_dashed(ops)) || !has_the_cap_of_a_read(shape) {
        return;
    }
    said.push("LineCap");
    // The corner form is the cell's, but where the file named one.
    let is_joined = names_a_corner(shape);
    let of_the_cap = |o: &Op| (o.ns, o.local) == (Ns::Svg, "stroke-linecap") || !is_joined && (o.ns, o.local) == (Ns::Draw, "stroke-linejoin");
    ops.retain(|o| o.prop != GRAPHIC || !of_the_cap(o));
}

/// Whether the file's own style of `shape` names the form of its corners, with the cap as it was read.
pub(crate) fn names_a_corner(shape: &Shape) -> bool {
    is_held_as_read(shape, |held| held.group == HeldGroup::Line && held.attrs.get("draw:stroke-linejoin").is_some())
}

/// Whether the shape holds a value of its cap or its corners that `is` tells, with the cap as it was read.
fn is_held_as_read(shape: &Shape, is: impl Fn(&Held) -> bool) -> bool {
    let (stamp, held) = (Value::LineJoin.stamp(&shape.sheet), shape.ext.get().map(|slot| slot.odf.held.as_slice()).unwrap_or_default());
    held.iter().any(|held| is(held) && held.stamp == stamp)
}

/// Whether the cap of `shape` is the flat one that the reader gave it, since its file named none.
pub(crate) fn has_the_cap_of_a_read(shape: &Shape) -> bool {
    has_a_constant_cap(&shape.sheet) && is_held_as_read(shape, names_no_cap)
}

/// Whether the cap of `sheet` can be the one that the reader gives where the file names none: a constant, and not a theme's or a master's.
pub(super) fn has_a_constant_cap(sheet: &diacraft_doc::Sheet) -> bool {
    sheet.cells.get("LineCap").is_some_and(|cap| cap.formula == diacraft_doc::FormulaSlot::Absent)
}

/// Whether the line was given a cap after a read whose file named none, as `values` say.
pub(super) fn has_another_cap(sheet: &diacraft_doc::Sheet, values: &[Held]) -> bool {
    let stamp = Value::LineJoin.stamp(sheet);
    values.iter().any(|held| names_no_cap(held) && held.stamp != stamp)
}

/// Whether the held value `held` says that the file named no cap for a shape that the reader gave a flat one.
pub(super) fn names_no_cap(held: &Held) -> bool {
    held.group == HeldGroup::Line && held.attrs.get("svg:stroke-linecap") == Some("")
}

/// Whether `ops` draw the line with a dash.
pub(crate) fn is_dashed(ops: &[Op]) -> bool {
    ops.iter().any(|o| o.ns == Ns::Draw && o.local == "stroke" && o.val == Val::Text("dash".to_owned()))
}

/// Whether the line has another pattern than the dash that `values` say: one that was set after the read, or one that it shows ([`shows_another_pattern`]).
pub(super) fn has_another_pattern(sheet: &diacraft_doc::Sheet, values: &[Held]) -> bool {
    let is_stale = |e: &Held| value_of(e) == Some(Value::DashStroke) && e.stamp != Value::DashStroke.stamp(sheet);
    values.iter().any(is_stale) || shows_another_pattern(sheet, values)
}

/// Whether the line shows another pattern than the dash that the values `held` say, with the stamp of the dash as it was. **A cell that a shape takes from its master is stamped without its value**, and
/// a theme or an edit of the master changes the value alone. A dash of DiaCraft's says its pattern by its name. Any other says that the line has one.
fn shows_another_pattern(sheet: &diacraft_doc::Sheet, held: &[Held]) -> bool {
    let Some(cell) = sheet.cells.get("LinePattern").filter(|cell| cell.formula == diacraft_doc::FormulaSlot::Inherit) else { return false };
    let Some(shown) = cell.value.as_ref().and_then(diacraft_doc::Value::number) else { return false };
    dash_of_its_own(held).map_or(shown < 2.0, |dash| shown != f64::from(dash.pattern))
}

/// The dash of DiaCraft's own that the values `held` name.
fn dash_of_its_own(held: &[Held]) -> Option<DashKey> {
    held.iter().filter(|e| e.group == HeldGroup::Line).find_map(|e| DashKey::of_name(e.attrs.get("draw:stroke-dash")?))
}

/// Whether the dash that `values` say is the one that the cells write for a line that shows the pattern `pattern` and the cap `cap`: a reader makes it again of them, and holds none.
pub(super) fn is_the_dash_shown(values: &[Held], pattern: Option<f64>, cap: Option<f64>) -> bool {
    dash_of_its_own(values).is_some_and(|dash| cells_give_dash((dash.pattern, dash.flat), pattern, cap))
}

/// [`graphic_ops_said`] for the held values `values` of a sheet's owner, a shape's or a style sheet's (a style sheet holds the same values, held in the same way, for a common
/// style, `diacraft_doc::OdfStyle::held`).
pub(crate) fn graphic_ops_of(sheet: &diacraft_doc::Sheet, values: &[Held], ops: &mut Vec<Op>, said: &mut Vec<&'static str>) {
    let mut held: Vec<Op> = Vec::new();
    // The attributes a held value says whole: the cells' ops of any of them go, whether the value holds that attribute or not.
    let mut whole: Vec<(Ns, &'static str)> = Vec::new();
    // Whether the line's stroke is held as `dash` (its stamp holds), and whether the style that held it named a dash of its own as well.
    let (mut stroke_held, mut dash_held) = (false, false);
    // A pattern that was set after the read (the stroke's stamp is stale) is the person's, and the dash the style named beside the stroke is not the line's any more: the cells write the new
    // pattern's dash, for any line. (A dash is held with no stamp of its own, and would be written over it.)
    let pattern_set = has_another_pattern(sheet, values);
    for entry in values {
        let Some(value) = value_of(entry) else { continue };
        // (A fill that says no `draw:fill` is a hatch where the styles above fill with one.)
        let value = if value == Value::FillStyle { value_of_held_fill(entry, sheet) } else { value };
        // (A cap held as none is said by [`leave_the_cap_unsaid`].)
        if names_no_cap(entry) || (pattern_set && matches!(value, Value::Dash | Value::DashStroke)) {
            continue;
        }
        // The stamp is the cells' now against the cells' when the reader held the value: equal while nothing it stands beside was edited. A value with no stamp (a foreign dash, a join
        // held beside no cell) is written as held on every save.
        if entry.stamp != value.stamp(sheet) || (value == Value::Shadow && !is_own_shadow(entry, sheet)) {
            continue;
        }
        if matches!(value, Value::DashStroke | Value::Shadow) {
            said.extend(value.cells());
        }
        stroke_held |= value == Value::DashStroke;
        dash_held |= value == Value::Dash;
        whole.extend(says_whole(value));
        // (A solid hatch that says no colour of its ground, as a copy makes one whose colour a style above said, has the ground that the cells say: the colour of its lines is none.)
        if value == Value::HatchFill
            && let Some(ground) = of_copy::ground_of_the_cells(&entry.attrs.iter().collect::<Vec<_>>(), sheet)
        {
            held.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "fill-color", val: Val::Text(ground) });
        }
        for (name, text) in entry.attrs.iter() {
            if let Some((ns, local)) = attribute(name) {
                held.push(Op { prop: GRAPHIC, ns, local, val: Val::Text(text.to_owned()) });
            }
        }
    }
    // **A line held as `draw:stroke="dash"` whose style named no dash of its own takes its dash from the style's parent, and the dash is the file's to name**.
    // The pattern the cells say beside it is a stand-in (2 for a dash whose lengths are none of the table's, or the table's row for lengths another make wrote) and
    // names a dash of DiaCraft's own in the style's place, over the parent's or over none. The style says `dash` and no name, as it was read. (A style that named a dash of DiaCraft's own
    // holds no such value: the reader regenerates that one from the cells, `read::held::from_style`. A pattern the person set after the read makes the stamp stale, and its dash is written.)
    if stroke_held && !dash_held {
        ops.retain(|o| !(o.prop == GRAPHIC && o.ns == Ns::Draw && o.local == "stroke-dash"));
    }
    if held.is_empty() && whole.is_empty() {
        return;
    }
    ops.retain(|o| !(o.prop == GRAPHIC && (held.iter().any(|h| h.ns == o.ns && h.local == o.local) || whole.contains(&(o.ns, o.local)))));
    // **A held bitmap fill is in force, so the attributes that go with a picture are its own**: the stand-in pattern's `draw:fill` takes them out (`stylemap`'s fill ops),
    // and that taking out would drop the ones the style kept beside the held value, its repeat mode (`style:repeat`) among them, which no cell and no held value writes.
    let bitmap = held.iter().any(|h| h.ns == Ns::Draw && h.local == "fill" && h.val == Val::Text("bitmap".to_owned()));
    if bitmap {
        ops.retain(|o| !(o.prop == GRAPHIC && o.val == Val::Remove && super::stylemap::goes_with_a_picture(o.ns, o.local)));
    }
    ops.extend(held);
}

/// Whether the cells an extrusion is made from are as they were when the reader read the `draw:extrusion` of the shape's geometry element: `None` for a shape whose element said none.
pub(crate) fn extrusion_as_read(shape: &Shape) -> Option<bool> {
    let slot = shape.ext.get()?;
    let entry = slot.odf.held.iter().find(|h| h.group == HeldGroup::Geometry && h.attrs.get(crate::read::EXTRUSION_HELD).is_some())?;
    Some(entry.stamp == Value::Extrusion.stamp(&shape.sheet))
}

/// Whether `shape`, whose cells are `sheet`'s, holds what its file said of its fill, with the cells as they were read.
pub(crate) fn holds_its_fill(shape: &Shape, sheet: &diacraft_doc::Sheet) -> bool {
    let is_fill = |held: &&Held| matches!(value_of(held), Some(Value::FillStyle | Value::HatchFill));
    let held = shape.ext.get().map(|slot| slot.odf.held.as_slice()).unwrap_or_default();
    held.iter().filter(is_fill).any(|held| value_of_held_fill(held, sheet).stamp(sheet) == held.stamp)
}

/// Whether the shadow of `shape`, whose cells are `sheet`'s, is written from what its file said of it: a held value of the shadow whose stamp the cells still match.
pub(crate) fn shadow_held(shape: &Shape, sheet: &diacraft_doc::Sheet) -> bool {
    let holds = |entry: &Held| value_of(entry) == Some(Value::Shadow) && entry.stamp == Value::Shadow.stamp(sheet) && is_own_shadow(entry, sheet);
    shape.ext.get().is_some_and(|slot| slot.odf.held.iter().any(holds))
}

/// Whether the held value `held` is a shadow that the cells of its shape, `sheet`, do not say: the shape takes the shadow from its page, its master or its style sheet, or it was given another since the
/// file was read. A save writes the one the shape shows, so the check after it asks for the cells and not for what the file said then.
pub fn is_followed_shadow(held: &Held, sheet: &diacraft_doc::Sheet) -> bool {
    value_of(held) == Some(Value::Shadow) && !is_own_shadow(held, sheet)
}

/// Whether the held shadow `entry` is what the cells of `sheet` say. **It is not for a shape that takes its shadow from its page, its master or its style sheet**: the file said what the shape
/// showed then, DiaCraft's data that the shape holds none of it, and what the shape shows can be another shadow since, with the cells and so the stamp as they were.
fn is_own_shadow(entry: &Held, sheet: &diacraft_doc::Sheet) -> bool {
    let read = entry.attrs.iter().filter_map(|(name, text)| {
        let (ns, local) = attribute(name)?;
        // (The reader makes no cell of a colour that is none.)
        let text = if local == "shadow-color" { crate::read::values::units::colour(text)? } else { text.to_owned() };
        Some(Op { prop: GRAPHIC, ns, local, val: Val::Text(text) })
    });
    !super::shadow::needs_data(sheet, &super::shadow::markup_cells(&read.collect::<Vec<_>>()))
}

/// Whether the held value is the record that the geometry element of a custom shape is its outline: a stamp and no more. **A shape whose outline DiaCraft's data carries has none**, and a save of the
/// model writes the path of its element from the cells whatever was changed.
pub fn is_outline_record(held: &Held) -> bool {
    held.group == HeldGroup::Geometry && held.attrs.is_empty() && held.kept.is_empty()
}

/// The `draw:enhanced-geometry` element a custom shape kept, **when it is still the shape's outline**: the value of the geometry group that holds nothing but a stamp
/// (`HeldValue::EnhancedGeometry`, whose element stays in the shape's kept markup), with the stamp of the `Geometry` sections and the equations' rows the reader set it with
/// still the cells' now, or were till a path of it got `NoFill` 1 ([`said_unfilled`]). `None` for a shape that holds none, and for one whose outline was edited (a save then writes the outline again from the rows, as for a new shape). **The
/// element is the first kept one that `is_geometry` says is in ODF's drawing namespace** (the caller knows the namespaces where the shape is written), never one
/// that has the local name alone. Nor is one that another size of the frame draws otherwise ([`counts_in_the_frame`], [`is_drawn_from_its_type`]): a copy may have another size than the shape that
/// was read.
pub(crate) fn enhanced_geometry(shape: &Shape, is_geometry: impl Fn(&diacraft_doc::RawElement) -> bool) -> Option<&diacraft_doc::RawElement> {
    let slot = shape.ext.get()?;
    let entry = slot.odf.held.iter().find(|h| is_outline_record(h))?;
    let as_read = entry.stamp == Value::EnhancedGeometry.stamp(&shape.sheet);
    slot.odf
        .kept
        .kept
        .iter()
        .find_map(|p| match &p.node {
            diacraft_doc::RawNode::Element(e) if is_geometry(e) => Some(e),
            _ => None,
        })
        .filter(|e| !counts_in_the_frame(e) && !is_drawn_from_its_type(e))
        .filter(|e| as_read || no_fill_now::with_no_fill(e, &shape.sheet, entry.stamp).is_some())
}

/// The geometry element `el` that `shape` kept ([`enhanced_geometry`]) with `F` in the sets that have no fill now, when the cells say that of a path of it and the file did not; `None` for one that is as it was read.
pub(crate) fn said_unfilled(el: &diacraft_doc::RawElement, shape: &Shape) -> Option<diacraft_doc::RawElement> {
    let entry = shape.ext.get()?.odf.held.iter().find(|h| is_outline_record(h))?;
    if entry.stamp == Value::EnhancedGeometry.stamp(&shape.sheet) { None } else { no_fill_now::with_no_fill(el, &shape.sheet, entry.stamp) }
}

/// Whether the outline of the kept geometry element `el` counts in hundredths of a millimetre of the frame ([`crate::read::has_box_of_the_frame`]), so that a frame of another size draws another
/// share of it.
pub fn counts_in_the_frame(el: &diacraft_doc::RawElement) -> bool {
    attribute_of(el, "viewBox").is_some_and(|text| crate::read::has_box_of_the_frame(text, attribute_of(el, "type")))
}

/// Whether the kept geometry element `el` has no path, and a type that the reader draws at the size of the frame ([`crate::read::is_a_preset`]): a frame of another size has another outline, as the
/// round corners of a rectangle, which are no share of its width.
pub(crate) fn is_drawn_from_its_type(el: &diacraft_doc::RawElement) -> bool {
    attribute_of(el, "enhanced-path").is_none() && attribute_of(el, "type").is_some_and(crate::read::is_a_preset)
}

/// The value of the first attribute of `el` with the local name `local`.
fn attribute_of<'e>(el: &'e diacraft_doc::RawElement, local: &str) -> Option<&'e str> {
    el.attrs.iter().find(|(name, _)| name.rsplit(':').next() == Some(local)).map(|(_, value)| value)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/held/tests.rs"]
mod tests;
