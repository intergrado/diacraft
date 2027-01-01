//! A flip of a shape of the file, in a save into the file (the bullet on flips), written by the kind of element:
//!
//! * a custom shape is edited in place: its `draw:enhanced-geometry` takes the mirrors and the text's turn ([`super::mirrors::changes`]), and its
//!   frame is written whole without the flipping term;
//! * a plain element is rewritten in place as a `draw:custom-shape` of its rows' path and the mirrors ([`Form::Rewrite`], chosen by
//!   [`Editor::flip_form`]);
//! * a picture keeps its element and gets `style:mirror` on its own style ([`super::super::super::elements::picture::mirror_op`]);
//! * a line or a connector is written by its ends, and a group's members by their own kinds.
//!
//! What the new markup does not say of the shape goes in DiaCraft's data on its style ([`rewritten_data`], [`picture_data`]).

use diacraft_doc::{Cell, CellName, Cells, SectionKey, Sheet};

use super::super::super::WriteError;
use super::super::super::changes::compare::{Flip, FrameChange, ShapeDiff};
use super::super::super::elements::frame::Editor;
use super::super::super::elements::geometry::{NewOutline, PageWindow, outline_on};
use super::super::super::elements::own::{OutlineWrite, PageTurn, Tier2Delta, Tier2Edit, carry, cell_number, wrap_turn};
use super::super::super::elements::transform::{flips_the_frame, parse_terms};
use super::super::super::markup::emit::Pfx;
use super::super::super::markup::scan::{ChildKind, Kid, Kind, ScanShape};
use super::super::super::styling::stylemap::{GRAPHIC, Op, Val};
use super::glue::element_text;
use crate::ext::fingerprint::new_custom_outline_fp;
use crate::read::values::names::Ns;
use crate::read::{Placed, quarter_turns, says_a_turn, transform_map, transform_shears};
use crate::write::elements;

/// The words of a refusal of a flip of a shape that no program draws mirrored (the bullet on flips, item 6).
pub(crate) const WORDS_KEPT_FLIP: &str = "a flip of a form control (LibreOffice cannot draw its mirror image: undo the flip, or save as .diacraft)";

/// The words of a refusal of a flip of a shape whose outline no path can say.
const WORDS_NO_PATH: &str = "a flip of a shape whose outline cannot be written as a path";

/// The attributes of a plain element that a custom shape does not have: the rows say what they said (the bullet on flips, item 2).
const PLAIN_ONLY: [(Ns, &str); 15] = [
    (Ns::Draw, "points"),
    (Ns::Svg, "viewBox"),
    (Ns::Svg, "d"),
    (Ns::Draw, "kind"),
    (Ns::Draw, "start-angle"),
    (Ns::Draw, "end-angle"),
    (Ns::Svg, "cx"),
    (Ns::Svg, "cy"),
    (Ns::Svg, "r"),
    (Ns::Svg, "rx"),
    (Ns::Svg, "ry"),
    (Ns::Draw, "corner-radius"),
    (Ns::Draw, "corners"),
    (Ns::Draw, "concave"),
    (Ns::Draw, "sharpness"),
];

/// How the element of a shape of the file says its flips.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Form {
    /// Nothing of it but its frame, as for any shape that has no flip to say.
    Frame,
    /// A custom shape's `draw:enhanced-geometry` takes the mirrors (item 1).
    Mirrors,
    /// The element is written as a custom shape (item 2): `rename` for a plain element, not for a custom shape that holds no geometry.
    Rewrite { rename: bool },
    /// A picture frame's own style takes `style:mirror` (item 3).
    Picture,
    /// A frame that shows more than a custom shape can take (an embedded object, a table, a text box beside an image, an image map or a contour, or nothing the reader shows): the element stays, and its
    /// flips are DiaCraft's data alone (item 6).
    Kept,
    /// A caption: its own point is mirrored in its frame, and the flips are DiaCraft's data (item 6).
    Caption,
    /// A 3-D scene: its `dr3d:transform` takes the mirrors, and the flips are DiaCraft's data (item 6).
    Scene,
}

/// The outline a plain element is written with when it is rewritten, and the `draw:enhanced-geometry` that holds it.
pub(crate) struct Rewritten {
    outline: NewOutline,
}

impl Form {
    /// Whether the element says no flips of its own, which then are DiaCraft's data: its frame is that of the shape without them ([`Flip::bare`]), and its glue points are named by place.
    pub(crate) fn is_data(self) -> bool {
        matches!(self, Form::Kept | Form::Caption | Form::Scene)
    }
}

impl Editor<'_, '_> {
    /// The form the element `shape` says its flips in, for the change `change`: [`Form::Frame`] for a shape with nothing to say.
    pub(crate) fn flip_form(&mut self, shape: &ScanShape, change: &ShapeDiff) -> Result<Form, WriteError> {
        let Some(flip) = &change.flip else { return Ok(Form::Frame) };
        let changed = flip.changed();
        Ok(match shape.kind {
            Kind::Custom => {
                if changed || self.transform_flips(shape)? {
                    if self.has_geometry(shape) {
                        Form::Mirrors
                    } else if changed {
                        Form::Rewrite { rename: false }
                    } else {
                        Form::Frame
                    }
                } else {
                    Form::Frame
                }
            }
            kind if changed && is_plain_outline(kind) => Form::Rewrite { rename: true },
            // A sheared outline whose frame is written anew takes the shear into its path, which the frame's transform then says no more.
            Kind::Polygon | Kind::Polyline | Kind::Path if self.transform_shears(shape)? => Form::Rewrite { rename: true },
            Kind::Frame => match self.frame_shows(shape) {
                Some(ChildKind::Image) if changed || flip.now != (false, false) => Form::Picture,
                Some(ChildKind::TextBox) if !self.holds_more_than_text(shape) => {
                    if changed {
                        Form::Rewrite { rename: true }
                    } else {
                        Form::Frame
                    }
                }
                Some(ChildKind::TextBox | ChildKind::Object) | None => self.data_form(shape, flip, Form::Kept, false)?,
                _ => Form::Frame,
            },
            Kind::Caption => self.data_form(shape, flip, Form::Caption, true)?,
            Kind::Scene => self.data_form(shape, flip, Form::Scene, true)?,
            Kind::Control if changed => return Err(WriteError::Unsupported(WORDS_KEPT_FLIP)),
            _ => Form::Frame,
        })
    }

    /// `form` for a shape whose flips are DiaCraft's data: when they change, or its flips are not those the element's own transform says (a `FlipY` for a flipping term, none else); else only its
    /// frame is written. **A callout or a 3-D scene whose turn is DiaCraft's data too** (`turn`; items 5 and 6 of the bullet on objects written again) has the form whenever it is
    /// turned now or was: its frame is written upright, and its turn rides in the data.
    fn data_form(&mut self, shape: &ScanShape, flip: &Flip, form: Form, turn: bool) -> Result<Form, WriteError> {
        let data = flip.changed() || flip.now != (false, self.transform_flips(shape)?) || (turn && flip.turned());
        Ok(if data { form } else { Form::Frame })
    }

    /// **How the standard points of a shape of the file are named when its element says no flips or no turn of its own** (the bullet on flips, item 6, and its bullet on objects written again, item
    /// 7; R38 under them), `pose` being its pose on the page: a caption, a 3-D scene, and a frame of an object or one that shows no picture and holds more than a text box a custom shape takes the place of. `None` for
    /// a shape whose points are named by its markup. `written` is the change of its flips and its turn that the save writes, if any: [`is_written_upright`] says whether its frame stands upright then.
    pub(crate) fn placed_glue(&mut self, shape: &ScanShape, pose: PageTurn, written: Option<&Flip>) -> Result<Option<Placed>, WriteError> {
        let frame = match shape.kind {
            Kind::Caption | Kind::Scene => false,
            Kind::Frame => match self.frame_shows(shape) {
                None | Some(ChildKind::Object) => true,
                Some(ChildKind::TextBox) if self.holds_more_than_text(shape) => true,
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        let mirrored = self.transform_flips(shape)?;
        let (x, y) = pose.mirrors();
        let upright = written.is_some_and(|flip| is_written_upright(shape.kind, flip));
        let says_its_turn = frame || (!upright && self.transform_turns(shape)?);
        let quarters = if says_its_turn { 0 } else { quarter_turns(pose.angle) };
        Ok(Some(Placed { beside: frame && mirrored, across: (x, y != mirrored), quarters }))
    }

    /// Whether a text frame holds more than a custom shape can take the place of: anything of ODF's but one text box, the listeners, the title, the description and the glue points.
    fn holds_more_than_text(&self, shape: &ScanShape) -> bool {
        let mut boxed = false;
        self.kids_of(shape).iter().any(|kid| match kid {
            Kid::Child { what: ChildKind::TextBox, .. } => std::mem::replace(&mut boxed, true),
            Kid::Child { what: ChildKind::Listeners | ChildKind::Foreign, .. } => false,
            Kid::Child { .. } => true,
            _ => false,
        })
    }

    pub(in crate::write) fn kids_of(&self, shape: &ScanShape) -> &[Kid] {
        self.kids.get(shape.kids.0 as usize..shape.kids.1 as usize).unwrap_or_default()
    }

    fn has_geometry(&self, shape: &ScanShape) -> bool {
        self.kids_of(shape).iter().any(|k| matches!(k, Kid::Geometry { .. }))
    }

    /// What a frame shows: an object when it holds one, else the first of a text box and an image, as the reader judges.
    fn frame_shows(&self, shape: &ScanShape) -> Option<ChildKind> {
        let children = self.kids_of(shape).iter().filter_map(|k| if let Kid::Child { what, .. } = k { Some(*what) } else { None });
        let mut first = None;
        for what in children {
            match what {
                ChildKind::Object => return Some(ChildKind::Object),
                ChildKind::TextBox | ChildKind::Image => first = first.or(Some(what)),
                _ => {}
            }
        }
        first
    }

    /// Whether the shape's `draw:transform` flips the frame (a negative determinant).
    pub(in crate::write) fn transform_flips(&mut self, shape: &ScanShape) -> Result<bool, WriteError> {
        let tag = super::super::attrs::TagEdit::untracked(self.bytes, shape.open, shape.scope, self.work)?;
        Ok(tag
            .find(&mut self.scopes, Ns::Draw, "transform", self.work)
            .is_some_and(|at| parse_terms(&tag.text(at)).is_some_and(|terms| flips_the_frame(&tag.text(at), &terms))))
    }

    /// Whether the shape's `draw:transform` shears the outline it stands on.
    fn transform_shears(&mut self, shape: &ScanShape) -> Result<bool, WriteError> {
        let tag = super::super::attrs::TagEdit::untracked(self.bytes, shape.open, shape.scope, self.work)?;
        Ok(tag.find(&mut self.scopes, Ns::Draw, "transform", self.work).is_some_and(|at| transform_shears(&tag.text(at))))
    }

    /// Whether the shape's `draw:transform` turns the frame, as the reader reads it.
    fn transform_turns(&mut self, shape: &ScanShape) -> Result<bool, WriteError> {
        let tag = super::super::attrs::TagEdit::untracked(self.bytes, shape.open, shape.scope, self.work)?;
        let at = tag.find(&mut self.scopes, Ns::Draw, "transform", self.work);
        Ok(at.and_then(|at| transform_map(Some(&*tag.text(at)))).is_some_and(says_a_turn))
    }

    /// Item 1: the mirrors, and the turn of the text, on the geometry of the custom shape `shape`; gives the attributes written, for the check of the bytes made.
    pub(crate) fn mirror_geometry(&mut self, shape: &ScanShape, flip: &Flip) -> Result<Vec<(Ns, &'static str)>, WriteError> {
        let found = self.kids_of(shape).iter().find_map(|k| if let Kid::Geometry { open, scope, .. } = k { Some((*open, *scope)) } else { None });
        let Some((open, scope)) = found else { return Ok(Vec::new()) };
        let mut tag = super::super::attrs::TagEdit::untracked(self.bytes, open, scope, self.work)?;
        let mut held: Vec<(&'static str, Option<(usize, String)>)> = Vec::new();
        for local in ["mirror-horizontal", "mirror-vertical", "text-rotate-angle", "text-path"] {
            let found = tag.find(&mut self.scopes, Ns::Draw, local, self.work).map(|at| (at, tag.text(at)));
            held.push((local, found));
        }
        let of = |local: &str| held.iter().find(|(l, _)| *l == local).and_then(|(_, f)| f.as_ref());
        // A fontwork is the one object the reader reads no text from: an extrusion's text turn is written as any custom shape's.
        let object = of("text-path").and_then(|(_, v)| crate::read::values::units::boolean(v)).unwrap_or(false);
        // A turn of the text is written only for a change of the flips (the bullet on flips): a change of the text's own turn rides in DiaCraft's data.
        let text_turn = match (object, flip.changed()) {
            (false, true) => Some(flip.text_turn.ok_or(WriteError::Unsupported("a position, size or turn cell that is not a number"))?),
            _ => None,
        };
        let made = super::mirrors::changes(|local| of(local).map(|(_, v)| v.clone()), flip.now, text_turn);
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        for (local, value) in &made {
            self.work.charge_attribute(self.limits)?;
            match of(local) {
                Some((at, _)) => tag.set(&mut self.splicer, *at, value)?,
                None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, local, value)?,
            }
            wrote.push((Ns::Draw, local));
        }
        Ok(wrote)
    }

    /// The outline of the shape of the model for a plain element rewritten as a custom shape: the path of its `Geometry` rows by value.
    pub(crate) fn rewritten_outline(&mut self, sheet: &Sheet, window: Option<PageWindow>) -> Result<Rewritten, WriteError> {
        let outline = outline_on(sheet, window).map_err(|_| WriteError::Unsupported(WORDS_NO_PATH))?;
        self.work.charge_steps(outline.rows)?;
        self.work.charge_copy(outline.path.len(), self.limits)?;
        Ok(Rewritten { outline })
    }

    /// Item 2, but for the frame, the style and the geometry: the tags renamed, the attributes of the plain kind taken out, a text box's paragraphs moved up with the elements a custom shape has
    /// before its text, and the glue points written for the frame the shape has now.
    pub(crate) fn rewrite_element(&mut self, shape: &ScanShape, change: &ShapeDiff, rename: bool) -> Result<(), WriteError> {
        let Some(flip) = &change.flip else { return Ok(()) };
        let empty = is_empty_element(shape);
        if rename {
            self.rename(shape, "custom-shape");
        }
        let tag = super::super::attrs::TagEdit::new(self.bytes, shape.open, shape.scope, self.work)?;
        for (ns, local) in PLAIN_ONLY {
            if let Some(at) = tag.find(&mut self.scopes, ns, local, self.work) {
                self.work.charge_attribute(self.limits)?;
                tag.remove(&mut self.splicer, at)?;
            }
        }
        let boxed = if shape.kind == Kind::Frame { Some(self.unwrap_text_box(shape, change)?) } else { None };
        if !empty {
            self.glue_of_rewritten(shape, flip, boxed)?;
        }
        Ok(())
    }

    /// Takes the tags of a text frame's `draw:text-box` out, so that its paragraphs are the custom shape's own, and moves the title, the description and the listeners before them, where a
    /// custom shape has them. Gives where the box's unit started.
    fn unwrap_text_box(&mut self, shape: &ScanShape, change: &ShapeDiff) -> Result<usize, WriteError> {
        let kids: Vec<Kid> = self.kids_of(shape).to_vec();
        let mut text_box = None;
        let mut listeners = Vec::new();
        for kid in &kids {
            if let Kid::Child { what, open, lead, close_start, end } = *kid {
                match what {
                    ChildKind::TextBox if text_box.is_none() => text_box = Some((open, lead, close_start, end)),
                    ChildKind::Listeners => listeners.push((lead, end)),
                    ChildKind::Foreign => {}
                    // (A frame that holds more is kept as it is: [`Form::Kept`].)
                    _ => return Err(WriteError::Mismatch("a text box beside more than a custom shape can take the place of")),
                }
            }
        }
        let Some((open, lead, close_start, end)) = text_box else {
            return Err(WriteError::Mismatch("a text frame written anew that holds no text box"));
        };
        // A title, then a description, then the listeners: the order of a custom shape. One the save takes out is not moved.
        let removed = |desc: bool| {
            change.alt.as_ref().is_some_and(|a| if desc { a.description.as_deref() == Some("") } else { a.title.as_deref() == Some("") })
        };
        for wanted in [false, true] {
            for kid in &kids {
                if let Kid::Alt { desc, lead: from, end: to, .. } = *kid
                    && desc == wanted
                    && !removed(desc)
                {
                    self.splicer.move_unit((from, to), lead);
                }
            }
        }
        for unit in listeners {
            self.splicer.move_unit(unit, lead);
        }
        if close_start == end {
            // `<draw:text-box/>`: nothing is inside it.
            self.splicer.remove(lead, end);
        } else {
            self.splicer.remove(open.0, open.1);
            self.splicer.remove(close_start, end);
        }
        Ok(lead)
    }

    /// The glue point elements of a rewritten element: the ones it had go, and the rows past the four standard ones get theirs for the frame the shape has now, before its text.
    fn glue_of_rewritten(&mut self, shape: &ScanShape, flip: &Flip, boxed: Option<usize>) -> Result<(), WriteError> {
        let Some(points) = &flip.points else { return Ok(()) };
        let kids: Vec<Kid> = self.kids_of(shape).to_vec();
        for kid in &kids {
            if let Kid::Glue { lead, end, .. } = *kid {
                self.splicer.remove(lead, end);
            }
        }
        let made = self.glue_text(shape, points)?;
        if made.is_empty() {
            return Ok(());
        }
        let first_text = kids.iter().filter_map(|k| match *k {
            Kid::Para { lead, .. } | Kid::List { lead, .. } => Some(lead),
            _ => None,
        });
        let at = boxed.or_else(|| first_text.min()).unwrap_or(shape.close_start);
        self.splicer.insert(at, made);
        Ok(())
    }

    /// The `draw:glue-point` elements for the rows past the four standard ones of `points`.
    fn glue_text(&mut self, shape: &ScanShape, points: &super::super::super::changes::compare::PointsEdit) -> Result<String, WriteError> {
        let Some(frame) = points.frame else { return Ok(String::new()) };
        let pfx = Pfx::of(&mut self.scopes, shape.scope, self.work);
        let mut made = String::new();
        for row in points.now.iter().filter(|r| r.row >= 4) {
            let Some(element) = element_text(&pfx, true, row.row, &row.point, &frame) else {
                return Err(WriteError::Unsupported(super::super::super::changes::compare::WORDS_TURNED_GLUE));
            };
            self.work.charge_attribute(self.limits)?;
            made.push_str(&element);
        }
        self.work.charge_copy(made.len(), self.limits)?;
        Ok(made)
    }

    /// The `draw:enhanced-geometry` of a rewritten element, put last in it. Called after every other edit of the element, so that nothing put at its end comes after it. An element written empty is
    /// opened here, once, with what `opening` holds for it round its glue points: what stands before them (its title and description) and after them (its text).
    pub(crate) fn put_geometry(
        &mut self,
        shape: &ScanShape,
        change: &ShapeDiff,
        rewritten: &Rewritten,
        (before, after): (&str, &str),
    ) -> Result<Vec<(Ns, &'static str)>, WriteError> {
        let Some(flip) = &change.flip else { return Ok(Vec::new()) };
        let pfx = Pfx::of(&mut self.scopes, shape.scope, self.work);
        let mut text = format!("<{}:enhanced-geometry{}", pfx.draw, pfx.declare);
        text.push_str(&pfx.attr(Ns::Svg, "viewBox", "0 0 21600 21600"));
        text.push_str(&pfx.attr(Ns::Draw, "type", "non-primitive"));
        text.push_str(&pfx.attr(Ns::Draw, "enhanced-path", &rewritten.outline.path));
        let mut wrote = vec![(Ns::Draw, "enhanced-path")];
        for (on, local) in [(flip.now.0, "mirror-horizontal"), (flip.now.1, "mirror-vertical")] {
            if on {
                text.push_str(&pfx.attr(Ns::Draw, local, "true"));
                wrote.push((Ns::Draw, local));
            }
        }
        // The half turn of the text with `FlipY`, and the text's own turn (the inverse).
        let turn = flip.text_turn.ok_or(WriteError::Unsupported("a position, size or turn cell that is not a number"))?;
        let file_turn = super::mirrors::file_text_turn(turn, flip.now.0, flip.now.1);
        if file_turn != 0.0 {
            text.push_str(&pfx.attr(Ns::Draw, "text-rotate-angle", &file_turn.to_string()));
            wrote.push((Ns::Draw, "text-rotate-angle"));
        }
        // The extrusion its effect cells make.
        if let Some(made) = crate::extrusion::Extrusion::of(&change.shown, None) {
            super::super::shapes::extrude::new_attributes(&made, &pfx, &mut text, &mut wrote);
        }
        text.push_str("/>");
        self.work.charge_copy(text.len(), self.limits)?;
        if is_empty_element(shape) {
            let made = match &flip.points {
                Some(points) => self.glue_text(shape, points)?,
                None => String::new(),
            };
            self.open_with(shape, &[before, &made, after, &text].concat());
        } else {
            self.splicer.insert(shape.close_start, text);
        }
        Ok(wrote)
    }

    /// The length of the element's qualified name.
    fn name_len(&self, shape: &ScanShape) -> usize {
        self.name_at(shape.open).len()
    }

    /// The qualified name of the shape's element, as written.
    fn name_of(&self, shape: &ScanShape) -> String {
        self.name_at(shape.open).into_owned()
    }

    /// The qualified name of the element whose start tag is `open`, as written.
    pub(crate) fn name_at(&self, open: (usize, usize)) -> std::borrow::Cow<'_, str> {
        let head = self.bytes.get(open.0.saturating_add(1)..open.1).unwrap_or_default();
        let len = head.iter().position(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>')).unwrap_or(head.len());
        String::from_utf8_lossy(head.get(..len).unwrap_or_default())
    }

    /// The qualified name of the element called `local`, under the prefix the element's own name has.
    fn name_as(&self, shape: &ScanShape, local: &str) -> String {
        match self.name_of(shape).split_once(':') {
            Some((prefix, _)) => format!("{prefix}:{local}"),
            None => local.to_owned(),
        }
    }

    /// The name of the element's end tag after this save: that of its start tag, renamed by the save or as the file has it.
    pub(crate) fn end_name(&self, shape: &ScanShape) -> String {
        self.renamed.get(&shape.open.0).cloned().unwrap_or_else(|| self.name_of(shape))
    }

    /// Renames the element `local` of the same namespace, in its start tag and in its end tag; its attributes and children stay. An element written empty has no end tag yet: the name is kept
    /// for the one that opens it ([`Editor::end_name`]).
    pub(crate) fn rename(&mut self, shape: &ScanShape, local: &str) {
        let name_len = self.name_len(shape);
        let new = self.name_as(shape, local);
        if !is_empty_element(shape) {
            self.splicer.replace(shape.close_start + 2, shape.close_start + 2 + name_len, new.clone());
        }
        self.splicer.replace(shape.open.0 + 1, shape.open.0 + 1 + name_len, new.clone());
        self.renamed.insert(shape.open.0, new);
    }
}

/// Whether an element of the kind `kind` is plain and has an outline of its own: a change of its flips writes it as a custom shape ([`Form::Rewrite`]).
pub(in crate::write) fn is_plain_outline(kind: Kind) -> bool {
    matches!(kind, Kind::Rect | Kind::Ellipse | Kind::Circle | Kind::RegularPolygon | Kind::Polygon | Kind::Polyline | Kind::Path)
}

/// Whether the save writes the frame of a turned caption or 3-D scene, which stands upright then (items 5 and 6 of the bullet on objects written again): a scene's always, and a caption's when more
/// changes of it than its place. **Flips alone, or with a move, leave a caption's frame as the file has it**, and its `draw:transform` may say the turn.
fn is_written_upright(kind: Kind, flip: &Flip) -> bool {
    flip.turned() && (kind != Kind::Caption || matches!(flip.bare, FrameChange::Reshape { .. }))
}

/// Whether the element is written empty (`<draw:rect .../>`).
pub(crate) fn is_empty_element(shape: &ScanShape) -> bool {
    shape.end == shape.open.1
}

/// **What DiaCraft's data says of the frame of a turned 3-D scene** beside its turn ([`kept_data`]): its size and its pin as the model has them, a cell the model lacks said gone. The element says none
/// of them: its box is the one of the turned frame.
pub(crate) fn scene_frame_data(t: &mut Tier2Edit, sheet: &Sheet) {
    for name in ["Width", "Height", "PinX", "PinY", "LocPinX", "LocPinY"] {
        let key = CellName::new(name);
        t.delta.removed_cells.retain(|gone| gone != name);
        match sheet.cells.get(&key) {
            Some(cell) => carry(&mut t.delta, &key, Some(cell)),
            None => t.delta.removed_cells.push(name.to_owned()),
        }
    }
}

/// **What DiaCraft's data says of a shape whose element says no flips of its own** (the bullet on flips, item 6): its `FlipX` and `FlipY`, which nothing else of the file says, and with `turn` its
/// `Angle`, for a callout or a 3-D scene, whose element is upright (the bullet on objects written again, items 5 and 6).
pub(crate) fn kept_data(t: &mut Tier2Edit, sheet: &Sheet, flip: &Flip, turn: bool) {
    let said: &[&str] = if turn { &["Angle", "FlipX", "FlipY"] } else { &["FlipX", "FlipY"] };
    let mut carried = Cells::new();
    // A member of a turned or flipped group: a cell the model lacks is carried at 0, where "gone" would say the page's 0.
    if flip.outer != PageTurn::NONE {
        let unsaid = elements::picture::unsaid_by_the_model(sheet, (f64::from(u8::from(turn)), (true, true)));
        carried.extend(unsaid.into_iter().map(|(name, zero)| (CellName::new(name), zero)));
    }
    for &name in said {
        let key = CellName::new(name);
        t.delta.removed_cells.retain(|gone| gone != name);
        match sheet.cells.get(&key) {
            Some(cell) => {
                carried.insert(key, Cell::clone(cell));
            }
            None if carried.contains_key(&key) => {}
            None => t.delta.removed_cells.push(name.to_owned()),
        }
    }
    // A member's data says its turn and flips as the page shows them; a read gives them in the group's frame, as they are here.
    if flip.outer != PageTurn::NONE {
        t.delta.read_as.extend(carried.clone());
    }
    crate::ext::native::turn_cells_on_page(&mut carried, flip.outer);
    for (name, cell) in &carried {
        carry(&mut t.delta, name, Some(cell));
    }
}

/// The style op for a picture whose flips are written: `None` when its style keeps what it holds. `own` says whether the shape's own style states `style:mirror`; a mirror no style of its own
/// states and the reader read all the same came from a parent style, which `none` of its own overrides.
pub(crate) fn picture_op(flip: &Flip, own: bool, transform_flips: bool) -> Option<Op> {
    if !flip.changed() && flip.now == (false, false) {
        return None;
    }
    let op = super::super::super::elements::picture::mirror_op(flip.now, true)?;
    let inherited = !own && (flip.was.0 || (flip.was.1 && !transform_flips));
    match op.val {
        // Nothing of the shape's own to take out: nothing, or `none` over what the parent states.
        Val::Remove if !own => inherited.then(|| Op { prop: GRAPHIC, ns: Ns::Style, local: "mirror", val: Val::Text("none".to_owned()) }),
        _ => Some(op),
    }
}

/// **The `Geometry` sections of a shape whose path a read gives other sections of**: all of the model's are carried, formulas and all, and of the sections the read makes (one for each of the
/// path's `made` subpaths, numbered from 0) those the model has none of are taken out.
pub(crate) fn carry_outline(delta: &mut Tier2Delta, sheet: &Sheet, made: usize) {
    let mine: Vec<_> = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").collect();
    let numbers: std::collections::HashSet<Option<u32>> = mine.iter().map(|s| s.ix).collect();
    delta.sections.retain(|s| !(s.name.as_str() == "Geometry" && numbers.contains(&s.ix)));
    delta.sections.extend(mine.into_iter().map(std::sync::Arc::clone));
    for ix in 0..u32::try_from(made).unwrap_or(u32::MAX) {
        if !numbers.contains(&Some(ix)) {
            delta.removed_sections.push(SectionKey::new("Geometry", Some(ix)));
        }
    }
}

/// What DiaCraft's data has to say of a shape rewritten as a custom shape: the `Geometry` sections when the path does not give them back, the rounding a custom shape does not say, and the
/// fingerprint of the outline written.
pub(crate) fn rewritten_data(t: &mut Tier2Edit, sheet: &Sheet, rewritten: &Rewritten) {
    if !rewritten.outline.reader_form {
        carry_outline(&mut t.delta, sheet, rewritten.outline.subpaths);
    }
    let rounding = CellName::new("Rounding");
    if let Some(cell) = sheet.cells.get(&rounding) {
        carry(&mut t.delta, &rounding, Some(cell));
    }
    if let Some((given, _)) = t.block.as_custom.clone() {
        t.settle_block(given.as_ref(), sheet);
    }
    t.outline = OutlineWrite::Whole(new_custom_outline_fp(&rewritten.outline.path));
}

/// What DiaCraft's data has to say of a picture written with `style:mirror` (the bullet on flips, item 3): its turn and flips when a read of the markup gives others.
pub(crate) fn picture_data(t: &mut Tier2Edit, sheet: &Sheet, flip: &Flip) {
    let (turn, flips) = super::super::super::elements::picture::reading(flip.turn, flip.now, flip.outer);
    let mut carried = Cells::new();
    // A member of a turned or flipped group: a cell the model lacks is carried at 0, where "gone" would say the page's 0.
    if flip.outer != PageTurn::NONE {
        carried.extend(elements::picture::unsaid_by_the_model(sheet, (turn, flips)).into_iter().map(|(name, zero)| (CellName::new(name), zero)));
    }
    for (name, read) in [("Angle", turn), ("FlipX", f64::from(u8::from(flips.0))), ("FlipY", f64::from(u8::from(flips.1)))] {
        let key = CellName::new(name);
        let model = cell_number(sheet, name).unwrap_or(f64::NAN);
        let same = if name == "Angle" { wrap_turn(model - read).abs() <= 1e-9 } else { model == read };
        match sheet.cells.get(&key) {
            Some(cell) if !same => {
                carried.insert(key, Cell::clone(cell));
            }
            None if carried.contains_key(&key) => {}
            None if read != 0.0 => t.delta.removed_cells.push(name.to_owned()),
            _ => t.rebuilt.push(name),
        }
    }
    // A member of a turned or flipped group carries its turn and flips as the page shows them; a read gives them in the group's frame, as they are here.
    if flip.outer != PageTurn::NONE {
        t.delta.read_as = carried.clone();
    }
    crate::ext::native::turn_cells_on_page(&mut carried, flip.outer);
    for (name, cell) in &carried {
        carry(&mut t.delta, name, Some(cell));
    }
}
