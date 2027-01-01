//! The Text tool's side of the engine: `text.box` makes a box of text, and `text.block`, `text.block_move`, `text.block_resize` and
//! `text.block_rotate` look at, move, resize and turn a shape's text block on its own, as the Text Block tool does. On a group whose words stand on a
//! member they act on that member's block. The rules are named in `draw/text/text_block.rs`, `stencil/text_box.rs` and
//! `docs/commands/text.md`, "Text boxes and the text block".
//!
//! Lengths are paper inches on the page, as the other editing commands have them, and angles are degrees counterclockwise; the cells hold the page's
//! drawing units and radians, and the command turns them at its edge.

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::Session;
use crate::cmd::arrange::degrees;
use crate::cmd::format::{box_formats_of, paragraph_formats_of, range_formats_of};
use crate::cmd::params::{optional_bool, optional_number, page_scale, required_number, step_label, target_page, units_per_inch};
use crate::cmd::{CommandSpec, has_document, optional_text, required_u32};
use crate::draw::{self, Turn};
use crate::error::{Result, bad};
use crate::formatting::{TextFormat, format_text};
use crate::stencil::text_box_size;
use crate::undo_label;

impl Session {
    /// A copy of the drawing holding the box `text.box` would make for the same words, and the box's `ID`: what the window's editor of a box not yet made draws while the words
    /// are typed. The place and the size are in paper inches, a size not given being `text.box`'s own, and `vertical`, `formats` and `box_formats` (the second of the pair
    /// `formats`) as `text.box` takes them. **Nothing in the session changes.** Refused in the words of `text.box`, as when a format cannot be taken.
    pub fn preview_text_box(
        &self,
        page: u32,
        (x, y): (f64, f64),
        (width, height): (Option<f64>, Option<f64>),
        text: &str,
        vertical: bool,
        (formats, box_formats): (&[draw::RangeFormat], &[serde_json::Value]),
    ) -> Result<(Document, u32)> {
        const ID: &str = "text.box";
        let params = json!({ "box_formats": box_formats });
        let box_formats = box_formats_of(&params, ID)?;
        let mut doc = self.document_or(ID)?.clone();
        let k = units_per_inch(&doc, page);
        let own = text_box_size(vertical);
        let size = (width.unwrap_or(own.0) * k, height.unwrap_or(own.1) * k);
        let info = draw::add_text_box_above(&mut doc, page, (x * k, y * k), size, text, self.id_floor(page), vertical)
            .map_err(|problem| problem.into_engine(ID))?;
        crate::theme::new_shapes(&mut doc, page, &[info.id], self.apply_theme_to_new_shapes()).map_err(|problem| problem.into_engine(ID))?;
        crate::draw::layers::join_active(&mut doc, page, info.id).map_err(|problem| problem.into_engine(ID))?;
        format_box(&mut doc, page, info.id, &box_formats).map_err(|problem| problem.into_engine(ID))?;
        draw::apply_text_edits(&mut doc, page, info.id, &[], formats).map_err(|problem| problem.into_engine(ID))?;
        Ok((doc, info.id))
    }
}

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "text.box",
            "Text Box",
            ["Insert", "Text"],
            None,
            "page: whole number, the id of the page; \
             x: number. Where the box's centre goes, in inches from the page's left edge; \
             y: number, where the box's centre goes, in inches from the page's bottom edge; \
             width: number, optional, more than 0. The box's width in inches (default 1, or 0.3194 for a vertical box); \
             height: number, optional, more than 0, the box's height in inches (default 0.25, or 2.1111 for a vertical box); \
             text: text, optional. What the box says (default nothing); \
             vertical: boolean, optional, true for a vertical text box, whose words run down it (`TextDirection` 1, default false); \
             formats: array, optional. Entries of {start, end} and the letter keys of text.format, as shape.set_text takes them, at most 256, \
             each formatting the characters from start up to end of the text; \
             paragraph_formats: array, optional. Entries of {start, end} and the paragraph keys of text.format, as shape.set_text takes them, at \
             most 256, each formatting the paragraphs those characters are in, after formats; \
             box_formats: array, optional. Entries of the keys of text.format but ids, page, start, end and label, at most 256, each given to all \
             the text of the box, one after the other, before formats",
            has_document,
            add_box
        ),
        cmd!(
            query "text.block",
            "Show Text Block",
            ["Home", "Tools"],
            None,
            "id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            show_block
        ),
        cmd!(
            "text.block_move",
            "Move Text Block",
            ["Home", "Tools"],
            None,
            "id: whole number, the shape; dx: number, inches to the right on the page; dy: number, inches up on the page; \
             page: whole number, optional, the id of the page (default: the first page with the shape)",
            has_document,
            move_block
        ),
        cmd!(
            "text.block_resize",
            "Resize Text Block",
            ["Home", "Tools"],
            None,
            "id: whole number, the shape; x: number, inches from the page's left edge to the corner of the block \
             that is at (0, 0) of the block's own frame. The corners are listed in that order by text.block, the \
             first being it; y: number, inches from the page's bottom edge to that same corner; width: number, \
             more than 0. The block's size along its own x axis in inches; height: number, more than 0, along its \
             own y axis; page: whole number, optional, the id of the page (default: the first page with the \
             shape)",
            has_document,
            resize_block
        ),
        cmd!(
            "text.block_rotate",
            "Rotate Text Block",
            ["Home", "Tools"],
            None,
            "id: whole number, the shape; \
             angle: number, optional, degrees counterclockwise, the angle TxtAngle is set to (give angle or by, not both); \
             by: number, optional, degrees counterclockwise on the page that the block turns about its pin. A shape that is mirrored on the page changes TxtAngle the other way, so the text turns as asked; \
             page: whole number, optional, the id of the page (default: the first page with the shape); label: text, optional. The name of the undo step (default Rotate text block)",
            has_document,
            rotate_block
        ),
    ]
}

/// Makes a text box → `{page, id, width, height}`, the size in inches.
fn add_box(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.box";
    let page = required_u32(p, "page", ID)?;
    let (x, y) = (required_number(p, "x", ID)?, required_number(p, "y", ID)?);
    let vertical = optional_bool(p, "vertical", ID)?.unwrap_or(false);
    let own = text_box_size(vertical);
    let width = optional_number(p, "width", ID)?.unwrap_or(own.0);
    let height = optional_number(p, "height", ID)?.unwrap_or(own.1);
    let text = optional_text(p, "text", ID)?.unwrap_or("");
    let formats = range_formats_of(p, ID)?;
    let box_formats = box_formats_of(p, ID)?;
    let paragraphs = paragraph_formats_of(p, ID)?;
    // The `ID` is above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    let k = page_scale(s, page);
    let follow = s.apply_theme_to_new_shapes();
    let (info, notes) = s.edit(undo_label::SET_TEXT, |doc| {
        let info = draw::add_text_box_above(doc, page, (x * k, y * k), (width * k, height * k), text, above, vertical)
            .map_err(|problem| problem.into_engine(ID))?;
        // A page that has a theme gives it to the box (`theme/apply.rs`) unless Apply Theme to New Shapes is off: the text takes the theme's colour and face, and the box keeps
        // the no fill and no line it is made with.
        crate::theme::new_shapes(doc, page, &[info.id], follow).map_err(|problem| problem.into_engine(ID))?;
        crate::draw::layers::join_active(doc, page, info.id).map_err(|problem| problem.into_engine(ID))?;
        // The formats go over what the theme gave, in the step of the box: those of all the text first, then those of ranges.
        format_box(doc, page, info.id, &box_formats).map_err(|problem| problem.into_engine(ID))?;
        draw::apply_text_edits(doc, page, info.id, &[], &formats).map_err(|problem| problem.into_engine(ID))?;
        draw::apply_text_edits(doc, page, info.id, &[], &paragraphs).map_err(|problem| problem.into_engine(ID))?;
        // A page with Auto Size on grows to take the box in (`draw/page/page_fit.rs`), in the same undo step, as a dropped shape's does.
        draw::fit_page(doc, page, &[info.id]).map_err(|problem| problem.into_engine(ID))?;
        // A text box made inside a container joins it, as a dropped shape does.
        let (_fitted, notes) =
            draw::container::arrive_made(doc, page, &[info.id], crate::snap::DEFAULT_ZOOM).map_err(|problem| problem.into_engine(ID))?;
        Ok((info, notes))
    })?;
    s.note_id(page, info.id);
    let mut answer = json!({ "page": page, "id": info.id, "width": info.width / k, "height": info.height / k });
    if !notes.is_empty()
        && let Some(map) = answer.as_object_mut()
    {
        map.insert("notes".to_owned(), json!(notes));
    }
    Ok(answer)
}

/// Gives all the text of the box `id` each format of `formats`, one after the other.
fn format_box(doc: &mut Document, page: u32, id: u32, formats: &[TextFormat]) -> std::result::Result<(), draw::Problem> {
    for format in formats {
        format_text(doc, page, &[id], None, format)?;
    }
    Ok(())
}

/// Where the text block of a shape is → `{page, id, corners, pin, width, height, angle, direction}`: the corners and the pin on the page in inches
/// (the corners in the order of the block's own frame, (0, 0) first), the size in inches, `angle` the cell `TxtAngle` and `direction` the way the text runs
/// on the page, both in degrees.
fn show_block(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.block";
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    let holder = crate::cmd::container::text_shape(s, page, id);
    let doc = s.document_or(ID)?;
    let k = units_per_inch(doc, page);
    let place = draw::text_block_place(doc, page, holder).ok_or_else(|| bad(ID, format!("page {page} has no shape {id}")))?;
    let inches = |(x, y): (f64, f64)| json!([x / k, y / k]);
    Ok(json!({
        "page": page,
        "id": id,
        "corners": place.corners.map(inches),
        "pin": inches(place.pin),
        "width": place.width / k,
        "height": place.height / k,
        "angle": place.angle.to_degrees(),
        "direction": place.direction.to_degrees(),
    }))
}

/// The shape whose text block the command `cmd` changes when it names the shape `id` of page `page`: the one that holds its words, as typing on it reaches
/// it (`draw::typing_target`), so that the block that moves is the one that is seen. A holder that is another shape is refused on a locked
/// layer, as the shape named is by the registry. A `GUARD` on the holder's cells refuses as on any shape.
fn block_of(s: &Session, page: u32, id: u32, cmd: &str) -> Result<u32> {
    let holder = crate::cmd::container::text_shape(s, page, id);
    if holder != id
        && let Some(doc) = s.document()
    {
        draw::layers::refuse_locked(doc, page, &[holder]).map_err(|problem| problem.into_engine(cmd))?;
    }
    Ok(holder)
}

/// Moves the text block of a shape by a distance on the page → `{page, id, changed}`.
fn move_block(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.block_move";
    let id = required_u32(p, "id", ID)?;
    let (dx, dy) = (required_number(p, "dx", ID)?, required_number(p, "dy", ID)?);
    let page = target_page(s, p, &[id], ID)?;
    let k = page_scale(s, page);
    let holder = block_of(s, page, id, ID)?;
    s.edit_if("Move text block", |doc| {
        let changed = draw::move_text_block(doc, page, holder, dx * k, dy * k).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "id": id, "changed": changed }), changed))
    })
}

/// Gives the text block of a shape a size and a place → `{page, id, changed}`.
fn resize_block(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.block_resize";
    let id = required_u32(p, "id", ID)?;
    let (x, y) = (required_number(p, "x", ID)?, required_number(p, "y", ID)?);
    let (width, height) = (required_number(p, "width", ID)?, required_number(p, "height", ID)?);
    let page = target_page(s, p, &[id], ID)?;
    let k = page_scale(s, page);
    let holder = block_of(s, page, id, ID)?;
    s.edit_if("Resize text block", |doc| {
        let changed = draw::resize_text_block(doc, page, holder, x * k, y * k, width * k, height * k).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "id": id, "changed": changed }), changed))
    })
}

/// Turns the text block of a shape about its pin → `{page, id, changed}`.
fn rotate_block(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "text.block_rotate";
    let id = required_u32(p, "id", ID)?;
    let turn = match (degrees(p, "angle", ID)?, degrees(p, "by", ID)?) {
        (Some(angle), None) => Turn::To(angle.to_radians()),
        (None, Some(by)) => Turn::By(by.to_radians()),
        (Some(_), Some(_)) => return Err(bad(ID, "give `angle` or `by`, not both")),
        (None, None) => {
            return Err(bad(ID, "give `angle` (degrees, the angle TxtAngle is set to) or `by` (degrees, the block turns by it on the page)"));
        }
    };
    let page = target_page(s, p, &[id], ID)?;
    let label = step_label(p, crate::step!("Rotate text block"), ID)?;
    let holder = block_of(s, page, id, ID)?;
    s.edit_if(label, |doc| {
        let changed = draw::rotate_text_block(doc, page, holder, turn).map_err(|problem| problem.into_engine(ID))?;
        Ok((json!({ "page": page, "id": id, "changed": changed }), changed))
    })
}
