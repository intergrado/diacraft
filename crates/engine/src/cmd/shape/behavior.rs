//! The Behavior dialog's Placement and Behavior tabs: `shape.behavior` says how a shape is laid out, whether a route goes round it and what the Behavior tab's boxes read, and
//! `shape.set_behavior` sets the boxes of both tabs. The rules are in `draw/behavior.rs`, `draw/behavior/behavior_tab.rs` and
//! `draw/route/obstacle.rs`.

mod connector_params;
mod double_click_params;

use serde_json::{Value, json};

use self::connector_params::{connector_change, connector_json};
use self::double_click_params::{click_choice, click_json};
use crate::Session;
use crate::cmd::params::{optional_bool, required_ids, target_page};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::draw::interaction::{Blocked, Interaction};
use crate::draw::{self, Behavior, BehaviorChange, Content, PlacementBehavior, Plow, Resize, Select, TabChange};
use crate::error::{Result, bad, failed, shown};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.behavior",
            "Show Shape Behavior",
            ["Developer", "Shape Design"],
            None,
            "ids: array of whole numbers, the shapes to describe; \
             page: whole number, optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            behavior
        ),
        cmd!(
            "shape.set_behavior",
            "Behavior",
            ["Developer", "Shape Design"],
            None,
            "ids: array of whole numbers, the two-dimensional shapes to set (a connector, a line or a guide is refused); \
             placement: text, optional. It is auto (let the application decide: placeable once a connector is glued to the shape), \
             route_around (always placeable) or none (neither: a route does not go round it); route_through_x: true or false, optional. A \
             level leg of a route may go through the shape; route_through_y: true or false, optional, an upright leg of a route may go \
             through the shape; do_not_move: true or false, optional. A layout leaves the shape where it is; no_move_on_drop: true or \
             false, optional. A drop that shoves does not move the shape away and may not land on it; allow_on_top: true or false, \
             optional, a layout may put placeable shapes on top of the shape; plow: text, optional, as_page, never or always. It says \
             whether dropping the shape moves other shapes away; show_handles: true or false, optional, NoObjHandles. The sizing, turning \
             and end handles of the selected shape are shown (any shape but a guide); show_control_handles: true or false, optional, \
             NoCtlHandles: the control handles are shown (any shape but a guide); show_box: true or false, optional, NoAlignBox. The thin \
             line round the selected shape is drawn (any shape but a guide); in_group: text, optional, ResizeMode, for a two-dimensional \
             shape. It is group (use the group's setting), reposition (reposition only) or scale (scale with the group); can_be_split: \
             true or false, optional, ShapeSplittable. Shapes dropped on the connector may cut it, for a connector or a line; splits: true \
             or false, optional, ShapeSplit. The shape may cut a connector it is dropped on, for a two-dimensional shape; non_printing: \
             true or false, optional, NonPrinting: the shape is left out of a printout, a PDF and a picture of pixels (any shape but a guide); \
             joins_groups: true or \
             false, optional, IsDropSource. The shape becomes a member of a group that accepts drops when it is dropped on it (any shape \
             but a guide); select: text, optional, SelectMode, for a group. It is group_only, group_first or members_first: what a click \
             on a group picks; own_content: text, optional, DisplayMode, for a group. It is hide, behind or front: where the group's own \
             drawing stands among its members; edit_group_text: true or false, optional, IsTextEditTarget. Typing on the group goes to its \
             own text and not to a member, for a group; snap_to_members: true or false, optional, IsSnapTarget. The members of the group \
             are snap and glue targets, for a group; takes_drops: true or false, optional, IsDropTarget: the group accepts shapes dropped \
             on it, for a group; double_click: text, optional. It is default, nothing, text (edit the shape's text), group_window (a group only), \
             sheet (open its ShapeSheet), help or page: what a double click on the shape does, any shape but a guide. A formula DiaCraft does not write stays until \
             a choice is set; help_text: text, optional, with double_click help, the words of the help call; goto_page: text, optional, \
             with double_click page, the name of a page of the drawing; new_window: true or false, optional, with double_click page, the \
             page opens in a new window; route_style: text, optional, for a connector, ShapeRouteStyle. It is page_default, right_angle, \
             straight, org_chart, flowchart, tree, network, centre_to_centre, simple, simple_horizontal_vertical or \
             simple_vertical_horizontal; direction: text, optional, for a connector whose style takes one, top_to_bottom, bottom_to_top, \
             left_to_right or right_to_left; appearance: text, optional, ConLineRouteExt, for a connector. It is page_default, straight or \
             curved; reroute: text, optional, ConFixedCode, for a connector. It is freely, as_needed, never or on_crossover; jump_add: \
             text, optional, ConLineJumpCode, for a connector. It is as_page, never, always, other or neither; jump_style: text, optional, \
             ConLineJumpStyle, for a connector. It is page_default, arc, gap, square or sides2 to sides7; interaction: text, optional. It is \
             line or box: the shape is made a line with two ends, or a box, and is drawn where it stood. A connector and a guide keep the way they are handled, and a box \
             that a GUARD formula holds stays a box. A box that does not fit a shape \
             named is refused in words and nothing changes; page: whole number, \
             optional, the id of the page (default: the first page holding all the shapes)",
            has_document,
            set_behavior
        ),
    ]
}

/// The word of a list, read by `from_word`, or the words of what it takes.
fn choice<T>(p: &Value, key: &str, cmd: &str, from_word: fn(&str) -> Option<T>, takes: &str) -> Result<Option<T>> {
    match optional_text(p, key, cmd)? {
        None => Ok(None),
        Some(word) => from_word(word).map(Some).ok_or_else(|| bad(cmd, format!("`{key}` must be {takes}, not `{}`", shown(word)))),
    }
}

/// The Behavior tab's boxes a call asks for.
fn tab_change(p: &Value, cmd: &str) -> Result<TabChange> {
    Ok(TabChange {
        show_handles: optional_bool(p, "show_handles", cmd)?,
        show_control_handles: optional_bool(p, "show_control_handles", cmd)?,
        show_box: optional_bool(p, "show_box", cmd)?,
        in_group: choice(p, "in_group", cmd, Resize::from_word, "group, reposition or scale")?,
        can_be_split: optional_bool(p, "can_be_split", cmd)?,
        splits: optional_bool(p, "splits", cmd)?,
        non_printing: optional_bool(p, "non_printing", cmd)?,
        joins_groups: optional_bool(p, "joins_groups", cmd)?,
        select: choice(p, "select", cmd, Select::from_word, "group_only, group_first or members_first")?,
        own_content: choice(p, "own_content", cmd, Content::from_word, "hide, behind or front")?,
        edit_group_text: optional_bool(p, "edit_group_text", cmd)?,
        snap_to_members: optional_bool(p, "snap_to_members", cmd)?,
        takes_drops: optional_bool(p, "takes_drops", cmd)?,
    })
}

fn behavior_json(b: &Behavior) -> Value {
    let mut out = json!({
        "id": b.id,
        "placement": b.placement.word(),
        "obj_type": b.obj_type,
        "route_through_x": b.route_through_x,
        "route_through_y": b.route_through_y,
        "do_not_move": b.do_not_move,
        "no_move_on_drop": b.no_move_on_drop,
        "allow_on_top": b.allow_on_top,
        "plow": b.plow.word(),
        "obstacle": b.why_not.is_none(),
        "why_not": b.why_not,
    });
    let t = &b.tab;
    let tab = json!({
        "show_handles": t.show_handles,
        "show_control_handles": t.show_control_handles,
        "show_box": t.show_box,
        "in_group": t.in_group.word(),
        "can_be_split": t.can_be_split,
        "splits": t.splits,
        "non_printing": t.non_printing,
        "joins_groups": t.joins_groups,
        "select": t.select.word(),
        "own_content": t.own_content.word(),
        "edit_group_text": t.edit_group_text,
        "snap_to_members": t.snap_to_members,
        "takes_drops": t.takes_drops,
        "fits": b.fits.iter().map(|field| field.word()).collect::<Vec<_>>(),
    });
    let interaction = b.interaction.map(Interaction::word);
    let why = b.interaction_blocked.map(Blocked::words);
    let mut extra = json!({ "placement_fits": b.placement_fits, "is_group": b.is_group, "connector": connector_json(b.connector.as_ref()) });
    if let Some(map) = extra.as_object_mut() {
        map.insert("interaction".to_owned(), json!(interaction));
        map.insert("interaction_why".to_owned(), json!(why));
    }
    if let (Some(map), Value::Object(more)) = (extra.as_object_mut(), click_json(b.double_click.as_ref())) {
        map.extend(more);
    }
    for part in [tab, extra] {
        if let (Some(map), Value::Object(more)) = (out.as_object_mut(), part) {
            map.extend(more);
        }
    }
    out
}

/// Describes shapes → `{page, shapes: [{id, placement, obj_type, route_through_x, route_through_y, do_not_move, no_move_on_drop, allow_on_top, plow, obstacle, why_not, show_handles,
/// show_control_handles, show_box, in_group, can_be_split, splits, non_printing, joins_groups, select, own_content, edit_group_text, snap_to_members, takes_drops, fits,
/// placement_fits, is_group, double_click, help_text, goto_page, new_window, interaction, interaction_why}]}`: the Placement tab's values, whether a route goes round the shape now and, when it does not, why
/// (`why_not`, else null), the Behavior tab's values, with `fits`, the keys of the boxes that fit the shape (the others are greyed), whether the Placement tab is the
/// shape's (`placement_fits`), and the Double-Click tab's choice (`null` for a guide) with its words.
fn behavior(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.behavior";
    let ids = required_ids(p, "ids", ID)?;
    let page = target_page(s, p, &ids, ID)?;
    let doc = s.document_or(ID)?;
    let shapes = draw::shape_behavior(doc, page, &ids).map_err(|e| e.into_engine(ID))?;
    Ok(json!({ "page": page, "shapes": shapes.iter().map(behavior_json).collect::<Vec<_>>() }))
}

/// Sets the boxes of the dialog's tabs → `{page, changed}`: how many shapes were written. The Placement tab's boxes route nothing; a connector's
/// style or appearance routes it again, as `connector.style` does.
fn set_behavior(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.set_behavior";
    let ids = required_ids(p, "ids", ID)?;
    let placement = match optional_text(p, "placement", ID)? {
        None => None,
        Some(word) => Some(
            PlacementBehavior::from_word(word)
                .ok_or_else(|| bad(ID, format!("`placement` must be auto, route_around or none, not `{}`", shown(word))))?,
        ),
    };
    let plow = match optional_text(p, "plow", ID)? {
        None => None,
        Some(word) => Some(Plow::from_word(word).ok_or_else(|| bad(ID, format!("`plow` must be as_page, never or always, not `{}`", shown(word))))?),
    };
    let change = BehaviorChange {
        placement,
        route_through_x: optional_bool(p, "route_through_x", ID)?,
        route_through_y: optional_bool(p, "route_through_y", ID)?,
        do_not_move: optional_bool(p, "do_not_move", ID)?,
        no_move_on_drop: optional_bool(p, "no_move_on_drop", ID)?,
        allow_on_top: optional_bool(p, "allow_on_top", ID)?,
        plow,
        tab: tab_change(p, ID)?,
        double_click: click_choice(s, p, ID)?,
        connector: connector_change(p, ID)?,
        interaction: choice(p, "interaction", ID, Interaction::from_word, "line or box")?,
    };
    if change.is_empty() {
        return Err(bad(
            ID,
            "give at least one of placement, route_through_x, route_through_y, do_not_move, allow_on_top, plow, show_handles, show_control_handles, show_box, in_group, \
             can_be_split, splits, non_printing, joins_groups, select, own_content, edit_group_text, snap_to_members, takes_drops, no_move_on_drop, double_click, \
             route_style, direction, appearance, reroute, jump_add, jump_style and interaction",
        ));
    }
    let page = target_page(s, p, &ids, ID)?;
    if crate::draw::tables::any_table(s.document_or(ID)?, page, &ids) {
        return Err(failed(ID, crate::draw::tables::Refused::OwnBehavior.words()));
    }
    s.edit_if("Behavior Properties", |doc| {
        let changed = draw::set_behavior(doc, page, &ids, &change).map_err(|e| e.into_engine(ID))?;
        Ok((json!({ "page": page, "changed": changed }), changed > 0))
    })
}
