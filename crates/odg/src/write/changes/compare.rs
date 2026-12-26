//! What the model changed since it was read: the model as it is against the model the file reads as (the baseline), page by page and shape by shape,
//! without a byte of the file ([`compare`]; the design's "Source trees and baseline").
//!
//! **The two models are matched by the element each shape came from, not by `ID`** ([`compare`]). A shape the index does not know is new, and a shape
//! of the baseline that no shape of the model matches is deleted. For each pair the cells but the pose are compared
//! ([`crate::write::elements::own::shape_change`]), then the pose, worked out on the page through every group around the shape, then a connector's
//! route (`Geometry` section 0); the page's fields and connections and the document's other parts too. A shape no cell around it changed costs one
//! comparison and no arithmetic. The shapes of a level are compared in the model's order, which is drawing order: the same shapes in another order is a reorder.
mod args;
mod classify_shape;
mod connects_from;
mod diff;
mod document;
mod document_fields;
mod face_edit;
mod file_shapes;
mod fills;
mod flip;
mod glue;
mod group_element;
mod hidden_texts;
mod masters_changed;
mod page_compare;
mod page_diff;
mod page_shadows;
mod renumber;
mod replaced;
mod shadow_defaults;
mod standins;
mod turned_glue;
mod unkept;
mod words_look;

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Connect, Document, Page, Shape, ShapeList, Sheet};
use diacraft_sort::SharedSort as _;

use crate::ext::payload::Glue;
use crate::index::{PageShapes, PageSource, ShapeIndex};
use crate::limits::Limits;
use crate::read::values::units::LenUnit;
use crate::write::bookkeeping::came_back::WholeObject;
use crate::write::elements::groups::GroupGlue;
use crate::write::elements::own::{self, Frame, PageTurn, Pose};
use crate::write::splice::shapes::route::Route;
use crate::write::styling::stylemap::{CellVal, PAGE_CELLS, PageEdit, StyleEdit};
use crate::write::{WriteError, WriteWork, elements, paragraphs, splice, styling};
use crate::{read::Affine, write::elements::geometry};
use args::ComparePage;
pub(crate) use diff::Diff;
use document_fields::{document_difference, document_same, metadata_differs};
pub(crate) use fills::Fills;
pub(crate) use flip::Flip;
pub(crate) use page_diff::PageDiff;
pub(crate) use renumber::Renumber;
pub(in crate::write) use turned_glue::{is_outline, off_the_quarter_turns, rows_ride, standard_point_moves, turn_or_flips_changed};
pub(crate) use turned_glue::{read_unflipped, turned_glue_refused};

/// The words of the refusal of such a turn.
pub(crate) const WORDS_TURNED_GLUE: &str = "a turn of a shape of the file whose connectors are glued to a glue point that LibreOffice places on the box the shape takes up on the page (a glue point the file gives as a draw:glue-point, or a standard one of a polygon, a polyline or a path): it would put the point elsewhere once the shape is turned";

/// The words of the refusal of a flat drawing's group that something names when the save cannot leave its number as it is: a flat document has no document file, which is where a group's `ID` is kept.
const WORDS_FLAT_GROUP_ID: &str = "a formula, a connection, a data link or an issue names a group of a flat drawing whose number the save would move (a flat document has no document file to keep a group's ID in; a package keeps it)";

/// The cells of a connector's two ends, the begin's first: the cells the glue of an end feeds (`own::END_CELLS`, by end).
const END_PAIRS: [[&str; 2]; 2] = [["BeginX", "BeginY"], ["EndX", "EndY"]];

/// The words of the refusal of a change of a group's frame cells that is neither a move nor a resize.
pub(crate) const WORDS_GROUP_PIN: &str = "a change of a group's pin that is neither a move nor a resize (the place of its pin in its box set as a number, or a formula on one of its frame cells): a group's frame is the box of its members, which the file holds in the members' places and has no place for a pin of another place";

/// The words of the refusal of a change to a group's link to a master, or to its `Name` alone.
pub(crate) const WORDS_GROUP_LINK: &str = "a change to a group's link to a master, or to its name in one language alone (a group's element says one name, and has no style to carry the rest)";

/// The words of the refusal of a formula set on the end of a connector that is glued as it was.
pub(crate) const WORDS_END_FORMULA: &str = "a formula or another attribute set on the end of a connector whose glue is as it was (the ends of a connector are rebuilt from its glue; a formula of their own is not written yet)";

/// What changed of a shape's frame.
#[derive(Clone, Debug)]
pub(crate) enum FrameChange {
    None,
    /// The frame moved by this much (inches, y up), the same size and turn.
    Translate {
        dx: f64,
        dy: f64,
    },
    /// The size, the turn or the flips changed: the pose now, and the turn the file's `rotate` holds (the model's, and minus it beside one mirror of the geometry).
    Reshape {
        pose: Pose,
        angle: f64,
    },
    /// The ends of a segment, on the page, inches, y up.
    Ends([(f64, f64); 2]),
}

/// A change of a shape that remains.
#[derive(Debug)]
pub(crate) struct ShapeDiff {
    pub ord: u32,
    /// The `ID` the shape has in the model as it is.
    pub id: u32,
    /// The shape is a segment (the baseline has its ends).
    pub one_d: bool,
    /// The shape is a connector (the baseline has its route cells).
    pub connector: bool,
    pub group: bool,
    pub frame: FrameChange,
    pub route: Option<Route>,
    /// The route the file holds, when `route` is a route the save does not write (a hop: `Route::Unreadable`): the index the save gives keeps it, so
    /// that the next save compares the model's route with the file's.
    pub file_route: Option<crate::index::FileRoute>,
    /// The style cells that changed, when the shape was restyled.
    pub style: Option<StyleEdit>,
    /// The paragraphs that changed, when the shape's text was edited.
    pub text: Option<paragraphs::text::TextEdit>,
    /// The outline, when it was edited: the sheet it is written from, and the modifiers a handle changed.
    pub geo: Option<own::GeoEdit>,
    /// The title and the description, when one changed: the elements `svg:title` and `svg:desc` to write.
    pub alt: Option<splice::shapes::alt::AltEdit>,
    /// The `draw:name` to write on a group of the file whose name changed (`Some(None)` takes the attribute out): the name of any other shape is a change of its data.
    pub group_name: Option<Option<std::sync::Arc<str>>>,
    /// What DiaCraft's extension carries of the shape and what this change does to it: present for every changed shape, since a change of the pose,
    /// the text or the names is also a change of the tier 2 that holds the old one.
    pub tier2: Option<own::Tier2Edit>,
    /// A shape of the file the model turned, to whose glue points connectors of the model are glued: which kinds of point ([`TurnedGlue`]). `None` for a
    /// shape whose turn is the file's, or that nothing is glued to.
    pub turned_glue: Option<TurnedGlue>,
    /// The `draw:layer` to write on the shape of the file: the layer the save declares that the model put the shape on. `None` keeps the
    /// layer the file named, its list riding in DiaCraft's data.
    pub layer: Option<String>,
    /// The shape's own sheet in the model, and the map of the groups around it to the page: a segment the file holds as a polyline or a path is written from them.
    pub sheet: std::sync::Arc<diacraft_doc::Sheet>,
    pub outer: Affine,
    /// The turn and the flips of the groups round the shape, on the page.
    pub outer_turn: PageTurn,
    /// The connection points the model now has, when they are other than the file's: the glue points the save writes into the shape's element so that another program has a point to
    /// attach a connector to.
    pub glue_rows: Option<PointsEdit>,
    /// What the save says of the shape's flips ([`Flip`]): `None` for a shape whose frame is not written again.
    pub flip: Option<Flip>,
    /// What the save does to the shape's ODF extrusion: its bevel and 3-D turn changed.
    pub extrusion: Option<splice::shapes::extrude::ExtrusionEdit>,
    /// The cells the shape shows an extrusion by, and showed when the file was read or saved: its own sheet, or what its theme, master or style sheet give it ([`crate::write::WriteOptions::shown_effects`]).
    pub shown: std::sync::Arc<Sheet>,
    pub shown_before: std::sync::Arc<Sheet>,
    /// The shape takes some of the extrusion it shows from its theme, master or style sheet, now: its data then holds a record of it.
    pub inherited: bool,
}

/// What the model did to the connection points of a shape of the file: the rows as glue points, as the model has them now, and as the file has them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct PointsEdit {
    pub now: Vec<geometry::GlueRow>,
    pub was: Vec<geometry::GlueRow>,
    /// The shape's size, turn and mirrors in the model, with the box LibreOffice measures its element's points in: where its glue point elements are written, in the page's axes for a shape
    /// that is turned or mirrored ([`crate::write::elements::geometry::GlueFrame`]). `None` for a shape whose width or height is no length above 0: no element is written for it.
    pub frame: Option<geometry::GlueFrame>,
    /// The same as the file has the shape.
    pub was_frame: Option<geometry::GlueFrame>,
    /// **The box the points are measured in is another than the file's** ([`geometry::GlueFrame::moved_since`]): a `draw:glue-point` element of the file is in the page's axes, so it is the
    /// row it made only in the box the shape was read with, and a turn made since leaves it where it was, to be read back as another place than the row's. No element is then kept: each row past
    /// the geometry's own points is written its own, for the shape's frame as it is.
    pub moved: bool,
}

/// The glue points of a turned shape of the file that connectors are glued to: LibreOffice places a `draw:glue-point` in the page's axes, from the box the shape
/// takes up on the page (`read::connectors::Place`), and the standard points of a polygon, a polyline or a path on the box of its outline, so a turn the file does not
/// say moves them elsewhere than the model's rows, which turn with the shape. The save writes the elements again for the turn ([`crate::write::splice::shapes::glue`]), and refuses in words a
/// turn that leaves a glued point elsewhere: a standard point of an outline, which no attribute places, and an element that cannot be written ([`turned_glue_refused`]).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct TurnedGlue {
    /// A connector is glued to a row a `draw:glue-point` of the file made (a row with a held glue point).
    pub elements: bool,
    /// A connector is glued to one of the four standard rows.
    pub standard: bool,
    /// A connector is glued to a standard row of a polygon, a polyline or a path that the file turned off the page's axes: the row is on the box the turned outline took
    /// up on the page, not on the shape's frame, where LibreOffice puts the standard points of the custom shape a flip writes it as.
    pub outline_turned: bool,
}

/// How a save names a standard point of a polygon, a polyline or a path, once the shape's turn or flips are not those its file had.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::write) enum NamedPoint {
    /// On the outline's own element: LibreOffice puts the point on the box the turned outline takes up on the page.
    Outline,
    /// A standard point of the custom shape a flip writes: LibreOffice puts it at a side middle of the frame, where the row is not when the file turned the outline off the quarter turns.
    FrameSide { turned_outline: bool },
    /// A glue point of the custom shape's own: LibreOffice puts it where the row is while that is inside the box the turned frame takes up on the page, and moves it to that box otherwise
    /// (measured with LibreOffice 26.8.3.1: 24 connector ends, each within 0.002 cm of this).
    Listed { inside: bool },
}

/// What an end of a connector is glued to: the shape's `ID` in the model as it is, and the part of it, **as `ToPart` says it** (3 for the whole shape, 100 and the row for a connection point).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueTo {
    pub target: u32,
    pub part: u32,
    /// The element the shape is: the ordinal of its element in the file, or, for a shape the model made, its `ID`.
    pub at: Joined,
}

/// One end of a connector of the file that the model glues otherwise than the file does: glued to another shape or point, glued anew, or taken off its shape. The
/// glue of a connector the model made is not one: it is written with the connector ([`PageDiff::new_connects`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct GlueEdit {
    /// The ordinal of the connector's element.
    pub ord: u32,
    /// The begin of the connector (`true`) or its end.
    pub start: bool,
    /// What the end is glued to now: `None` for a free end.
    pub to: Option<GlueTo>,
}

/// A level whose shapes are in another order than they were: the parent's ordinal (0 for the page) and the shapes' ordinals, those the model
/// still has, in the order the baseline had them and in the order the model has.
#[derive(Debug)]
pub(crate) struct Level {
    pub parent: u32,
    pub was: Vec<u32>,
    pub now: Vec<u32>,
}

/// What a save does to the figure a group of the file draws itself: the element is written again from the model when the group, a group round it or the
/// page changed, written anew for a group of the file that has none (one that gains a figure, or whose figure's element is gone while its entry still carries the rows), and taken out when the group draws none now.
#[derive(Clone, Debug)]
pub(crate) struct FaceEdit {
    /// The ordinal of the group's element.
    pub group: u32,
    /// The ordinal of the figure's element in the file, when it has one.
    pub file: Option<u32>,
    /// The figure as the model has it; `None` takes the element out.
    pub now: Option<FaceNow>,
    /// The words of the file's element, when no edit reached them: they are written as the file has them.
    pub words: Option<FileWords>,
}

/// The words of a group's face that a save leaves as the file has them ([`FaceEdit::words`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileWords {
    /// The ordinal of the face's element in the file.
    pub face: u32,
    /// The fingerprints of the characters and of their formatting, as the file's markup says them, when DiaCraft's data of the words is on the element.
    pub data: Option<crate::ext::fingerprint::WordsFps>,
}

/// A face of a group as the model has it ([`FaceEdit::now`]).
#[derive(Clone, Debug)]
pub(crate) struct FaceNow {
    /// The group as the model has it (its layer, its own text and sheet), and the figure the caller resolved for it ([`crate::write::WriteOptions::group_figures`]), when it did.
    pub group: std::sync::Arc<diacraft_doc::Shape>,
    pub figure: Option<std::sync::Arc<diacraft_doc::Shape>>,
    /// The map of the groups round the group to the page, and the turn and flips of that frame on the page.
    pub outer: Affine,
    pub outer_turn: PageTurn,
    pub face: elements::groups::Face,
    /// Where the group is in the model, for the size that its words have from its master or a style.
    pub at: Option<diacraft_doc::ShapeRef>,
}

/// What a new shape follows in the model's top level: nothing, a shape of the file by its ordinal, or an earlier new shape.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Anchor {
    First,
    Ord(u32),
    New(usize),
}

/// A shape the model has and the file lacks, and what it follows.
#[derive(Clone, Debug)]
pub(crate) struct NewShape {
    pub shape: std::sync::Arc<Shape>,
    /// What it follows in the top level. A member of a new group follows nothing: it is written inside the group's element, in the group's order.
    pub after: Anchor,
    /// The new group this shape is a member of, by its place in the list of new shapes: the group is written with its members inside it.
    pub parent: Option<usize>,
    /// The group of the file this shape is put into, by the ordinal of its element: `None` for a shape of the page's top level or of a new group.
    pub in_group: Option<u32>,
    /// The map from the shape's own frame to the page's: the identity for a shape of the top level, and the groups' around it for a member of a new group.
    pub outer: Affine,
    /// The turn and flips of that frame on the page: what a member's markup is worked out from, which the map's determinant alone cannot say.
    pub outer_turn: PageTurn,
    /// Where the shape is in the model: its page and its place among the shapes of the page and the members of the groups around it (its master's alt text is read from there).
    pub at: diacraft_doc::ShapeRef,
    /// What the save knows of an embedded object or a table, a copy or one that an undo brought back, whose frame is written from its own markup; `None` for any other shape.
    pub object: Option<WholeObject>,
}

/// Where a shape still to put is.
#[derive(Clone, Copy)]
enum Place {
    /// On the page's top level, a shape the file lacks.
    Top,
    /// A member of the new group at this place in the list of new shapes.
    Member(usize),
    /// In the group of the file whose element is numbered so, a shape the file lacks.
    InFile(u32),
    /// A shape of the file, whose element is numbered so, looked through for new shapes it holds: it is no new shape.
    Held(u32),
}

/// A shape still to put: the shape, where it is, what it follows, the map of the groups around it (and its turn and flips on the page) and where it is in the model.
struct ToPut<'a> {
    shape: &'a std::sync::Arc<Shape>,
    place: Place,
    after: Anchor,
    /// `None` below a group of the file whose frame is not numbers: a new shape there cannot be placed.
    outer: Option<(Affine, PageTurn)>,
    at: diacraft_doc::ShapeRef,
}

/// The list a shape of the model is in: the page, the group of the file whose element has this ordinal, or a group the save writes anew.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(in crate::write) enum Home {
    Page,
    File(u32),
    New,
}

/// A shape of one of the two models, with where it is.
struct Node<'a> {
    shape: &'a Shape,
    ord: u32,
    id: u32,
    /// The index in the list of nodes of the shape's group, when it has one that is a node (a group the save writes anew is none).
    parent: Option<usize>,
    home: Home,
    /// The map to the page of the group that holds it (the identity for a top-level shape), with the turn and flips of that map and of the shape's own on the page.
    outer: Affine,
    outer_turn: PageTurn,
    own_turn: Option<PageTurn>,
    /// The outline of the shape of the master that the shape stands for is not the one that the file's data was written for ([`masters_changed`]).
    of_changed_master: bool,
}

/// The change of one shape that remains, or `None` when it is the same to a save.
struct Pair<'a> {
    base: &'a Node<'a>,
    doc: &'a Node<'a>,
    /// The shape that the element in the file reads as: `base`'s, or, on a page that a save of the session made or changed, its element, place and glue points alone, with no words (`save::bare_shape`).
    file: &'a Shape,
    /// Where a shape's fill pattern is looked for when its own sheet holds none.
    fills: &'a Fills<'a>,
    /// A cell of the pose of a group around the shape changed, or a cell of its own pose did: the pose must be worked out.
    pose_may_differ: bool,
    /// How much the page's height grew (inches): the y of every shape on it is written against another height.
    dh: f64,
    /// The baseline shape's own style carries tier 2 in the file: what the extension holds follows an edit of the shape.
    in_file: bool,
    /// The baseline shape was read as a copy of another (its style carries an `ID` an earlier shape carries): it holds none of the data its style carries.
    copy: bool,
    /// What the model did to the glue of this connector's two ends, the begin first: `None` for an end whose glue is as the file has it, `Some(None)` for one taken off its shape and
    /// `Some(Some(to))` for one glued to `to` now. The formulas of the end cells of such an end changed with it, and the connections say so.
    glue: [Option<Option<GlueTo>>; 2],
    /// Whether an element says what each end is glued to in the model, asked where a formula of an end is not the baseline's (`true` where it was not asked).
    glued: [bool; 2],
    /// What the model glues the ends of this shape to, for a 1-D shape with data in the file or with an end glued anew to a shape the model made or to one with two ends
    /// (`own::Tier2Edit::glue_now`).
    glue_now: Option<Vec<Glue>>,
    /// The shapes with two ends that the model glues a connector of the file to anew, as to a connector.
    one_d_targets: &'a HashSet<u32>,
    /// The tier-2 items of the baseline shape that tier 3 found stale when the file was read (`PageShapes::stale`).
    stale: &'a [crate::ext::fingerprint::Key],
    /// The native outputs of the baseline shape's markup that its tier-2 items rest on, as the file had them (`PageShapes::natives`).
    natives: Option<crate::ext::tier3::Natives>,
    /// What the file's markup says of the words of the shape.
    words: Option<&'a crate::read::styling::words::MarkupWords>,
    /// What the style sheets above the shape's own style say of its words, in the file and once it is saved, for a shape that names others than in the file.
    restyled: Option<[crate::read::styling::words::WordsSaid; 2]>,
    /// The index the caller holds for the page: which routes a save kept ([`PageShapes::kept_route`]).
    held: &'a PageShapes,
    /// The shape is given its `ID` by this save (`PageDiff::stamped`): its style carries it, whatever else the save does to it.
    stamp: bool,
    /// The shape, or a group around it, is moved into or out of a group by this save.
    moved: bool,
    /// The save may have measured the shape's cells again without moving it: it is `moved`, or the page is regrouped and a group around it was fitted again. A page pose within the rounding
    /// of that is the file's ([`pose_rounded`]).
    remeasured: bool,
    /// The page of the model the shape is on, and where its shapes are: what a changed shadow is worked out from.
    page: &'a Page,
    places: &'a styling::shadow::Places,
    resolver: &'a diacraft_doc::Resolver<'a>,
    shadows: &'a page_shadows::PageShadows<'a>,
}

/// The nodes of the model as it is and of the baseline, and the ordinals the baseline's modelled shapes have.
struct Nodes<'a> {
    doc: Vec<Node<'a>>,
    base: Vec<Node<'a>>,
    /// The baseline node of each ordinal.
    by_ord: HashMap<u32, usize>,
}

/// What the save changed under the groups of a page, for [`unkept_in_file`].
struct Changes<'a> {
    /// By node: the cells of its pose differ from the file's.
    own: &'a [bool],
    deleted: &'a [u32],
    new: &'a [NewShape],
    /// A shape moved into or out of a group, or a new shape was put into a group of the file.
    moved: bool,
}

/// A shape a connection joins to: the ordinal of its element in the file, or, for a shape the model made, its `ID`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Joined {
    Ord(u32),
    New(u32),
}

/// A shape the walk has still to look at: the shape, the node of its group when its group is one, the list it is in, and the map and turn to the page of the groups around it.
type ToWalk<'a> = (&'a Shape, Option<usize>, Home, Affine, PageTurn);

/// What the comparison of a page's connections gives: the ends of connectors of the file whose glue the model changed, and the new shapes' own connections.
type GlueChanges = (Vec<GlueEdit>, Vec<Connect>);

/// A connection told by the elements it joins and not by their `ID`s (an `ID` the file and the model number alike and a save may renumber): the connector's ordinal, the cell and part it
/// is from, the shape it joins to, and the cell and part it is to.
type Join = (u32, Option<std::sync::Arc<str>>, Option<u32>, Joined, Option<std::sync::Arc<str>>, Option<u32>);

/// The shapes of the model's page the file lacks, in order, each after the one before it in the model; a new group is followed by its members the file lacks, deepest last, in
/// the pre-order the reader numbers them in. **A shape of the file inside a new group is not one of them**: its element is moved into the group's, and so are
/// those inside the groups of the file, where new shapes are looked for too.
fn news_of(doc: &Page, held: &PageShapes, replaced: &HashSet<u32>) -> Result<Vec<NewShape>, WriteError> {
    let mut out: Vec<NewShape> = Vec::new();
    let mut previous = Anchor::First;
    for (index, s) in doc.shapes.iter().enumerate() {
        let at = diacraft_doc::ShapeRef::top(diacraft_doc::Owner::Page(doc.id), u32::try_from(index).unwrap_or(u32::MAX));
        match held.ordinal(s.id).filter(|_| !replaced.contains(&s.id)) {
            Some(o) => {
                previous = Anchor::Ord(o);
                if !s.children.is_empty() {
                    push_new(
                        &mut out,
                        ToPut { shape: s, place: Place::Held(o), after: Anchor::First, outer: Some((Affine::IDENTITY, PageTurn::NONE)), at },
                        (held, replaced),
                    )?;
                }
            }
            None => {
                let top = out.len();
                push_new(
                    &mut out,
                    ToPut { shape: s, place: Place::Top, after: previous, outer: Some((Affine::IDENTITY, PageTurn::NONE)), at },
                    (held, replaced),
                )?;
                previous = Anchor::New(top);
            }
        }
    }
    Ok(out)
}

/// Puts the new shapes of `first`'s subtree in `out`, each with the map of the groups around it: a stack of the members still to put, so no input makes the walk recurse.
fn push_new<'a>(out: &mut Vec<NewShape>, first: ToPut<'a>, (held, replaced): (&PageShapes, &HashSet<u32>)) -> Result<(), WriteError> {
    let starved = |held: usize| WriteError::Limit { what: "memory for the new shapes of a page", max: held as u64 };
    // The shapes to put, the last first.
    let mut stack: Vec<ToPut<'a>> = vec![first];
    while let Some(ToPut { shape, place, after, outer, at: here }) = stack.pop() {
        let at = out.len();
        let new = match place {
            Place::Held(_) => None,
            Place::Top => Some((None, None)),
            Place::Member(group) => Some((Some(group), None)),
            Place::InFile(group) => Some((None, Some(group))),
        };
        let words = WriteError::Unsupported("a new group whose frame is not numbers");
        if let Some((parent, in_group)) = new {
            let (outer, outer_turn) = outer.ok_or(words.clone())?;
            out.try_reserve(1).map_err(|_| starved(at))?;
            out.push(NewShape { shape: std::sync::Arc::clone(shape), after, parent, in_group, outer, outer_turn, at: here.clone(), object: None });
        }
        if shape.children.is_empty() {
            continue;
        }
        // The members are in the group's own frame: the map of the group takes them to the page.
        let inner = outer.and_then(|(map, turn)| Some((own::compose(&map, &own::local_to_parent(&shape.sheet)?), turn.then(&shape.sheet)?)));
        if new.is_some() && inner.is_none() {
            return Err(words);
        }
        stack.try_reserve(shape.children.len()).map_err(|_| starved(at))?;
        stack.extend(shape.children.iter().enumerate().rev().filter_map(|(i, member)| {
            let place = match (held.ordinal(member.id).filter(|_| !replaced.contains(&member.id)), place) {
                // A shape of the file is no new shape wherever it is: it is only looked through.
                (Some(o), _) if !member.children.is_empty() => Place::Held(o),
                (Some(_), _) => return None,
                (None, Place::Held(o)) => Place::InFile(o),
                (None, _) => Place::Member(at),
            };
            let mut path = here.path.clone();
            path.push(u32::try_from(i).unwrap_or(u32::MAX));
            Some(ToPut { shape: member, place, after: Anchor::First, outer: inner, at: diacraft_doc::ShapeRef { owner: here.owner, path } })
        }));
    }
    Ok(())
}

/// The page's unit: the unit its width cell was read in.
pub(in crate::write) fn page_unit(page: &Page) -> LenUnit {
    match page.sheet.cell("PageWidth").and_then(|c| c.unit.as_deref()) {
        Some("MM") => LenUnit::Mm,
        Some("IN") => LenUnit::In,
        Some("PT") => LenUnit::Pt,
        Some("P") => LenUnit::Pc,
        _ => LenUnit::Cm,
    }
}

/// Every shape of a level and below, in pre-order, each with its ordinal by `ordinal`. A shape the index does not know is `Err(id)`, but with `skip_unknown`, which looks through it:
/// a shape of the model's page the file lacks is a new shape (`news_of` takes it), whose members may be shapes of the file put into it.
fn walk<'a>(
    shapes: &'a ShapeList,
    ordinal: &dyn Fn(u32) -> Option<u32>,
    skip_unknown: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Result<Vec<Node<'a>>, u32>, WriteError> {
    // The lists of the walk are as long as the shapes of the level and below: grown by `try_reserve`, an error and not an abort.
    let starved = |held: usize| WriteError::Limit { what: "memory for the walk of a page", max: held as u64 };
    let mut out: Vec<Node<'a>> = Vec::new();
    // The pending shapes, last first.
    let mut stack: Vec<ToWalk<'a>> = Vec::new();
    stack.try_reserve_exact(shapes.len()).map_err(|_| starved(shapes.len()))?;
    stack.extend(shapes.iter().map(|s| (&**s, None, Home::Page, Affine::IDENTITY, PageTurn::NONE)));
    stack.reverse();
    while let Some((shape, parent, home, outer, outer_turn)) = stack.pop() {
        let found = ordinal(shape.id);
        // A member of a new group that is new itself is no node and no step.
        if found.is_some() || home != Home::New {
            work.charge_compared(limits)?;
        }
        let own = own::local_to_parent(&shape.sheet).map(|m| own::compose(&outer, &m));
        let own_turn = outer_turn.then(&shape.sheet);
        let (below, inside) = match found {
            Some(ord) => {
                let at = out.len();
                out.try_reserve(1).map_err(|_| starved(at))?;
                out.push(Node { shape, ord, id: shape.id, parent, home, outer, outer_turn, own_turn, of_changed_master: false });
                (Some(at), Home::File(ord))
            }
            None if skip_unknown => (None, Home::New),
            None => return Ok(Err(shape.id)),
        };
        let before = stack.len();
        stack.try_reserve(shape.children.len()).map_err(|_| starved(before))?;
        let (map, turn) = (own.unwrap_or(Affine::IDENTITY), own_turn.unwrap_or(PageTurn::NONE));
        stack.extend(shape.children.iter().map(|c| (&**c, below, inside, map, turn)));
        stack[before..].reverse();
    }
    Ok(Ok(out))
}

/// Whether a group stands where the file has it on the page, whatever frame its cells are measured in: the same size, turn, flips and centre.
fn same_page_pose(base: &Node<'_>, doc: &Node<'_>) -> bool {
    let pose = |n: &Node<'_>| own::pose_2d(&n.shape.sheet, &n.outer);
    let flips = |n: &Node<'_>| own::page_flips(&n.shape.sheet, n.outer_turn);
    matches!((pose(base), pose(doc)), (Some(a), Some(b)) if pose_rounded(&a, &b)) && flips(base) == flips(doc)
}

/// Whether two page poses differ by no more than the rounding of cells measured in another frame: the engine keeps the cells of a group's members to nine places, each in the frame of
/// the group around it, so a shape that was not moved is off the file's by that much once its frame is another. A length is held to [`crate::write::elements::groups::tolerance`], a turn to a hundred millionth.
fn pose_rounded(old: &Pose, new: &Pose) -> bool {
    let lengths = [(old.centre.0, new.centre.0), (old.centre.1, new.centre.1), (old.size.0, new.size.0), (old.size.1, new.size.1)];
    lengths.iter().all(|&(a, b)| rounded(a, b)) && old.lin.iter().zip(&new.lin).all(|(a, b)| (a - b).abs() <= 1e-8)
}

/// [`pose_rounded`] for the two ends of a line or a connector.
fn ends_rounded(old: &[(f64, f64); 2], new: &[(f64, f64); 2]) -> bool {
    old.iter().zip(new).all(|(p, q)| rounded(p.0, q.0) && rounded(p.1, q.1))
}

fn rounded(a: f64, b: f64) -> bool {
    let off = (a - b).abs();
    off.is_finite() && off <= elements::groups::tolerance(a.abs().max(b.abs()))
}

/// Whether the cells that make a shape's place are the same cells in both sheets: the same value, or number, of each.
fn pose_cells_same(a: &diacraft_doc::Sheet, b: &diacraft_doc::Sheet) -> bool {
    own::POSE_CELLS.iter().all(|name| match (a.cell(name), b.cell(name)) {
        (None, None) => true,
        (Some(x), Some(y)) => {
            x.formula == y.formula && (x.value == y.value || x.value.as_ref().and_then(|v| v.number()) == y.value.as_ref().and_then(|v| v.number()))
        }
        _ => false,
    })
}

fn classify(pair: &Pair<'_>, work: &mut WriteWork) -> Result<Option<ShapeDiff>, WriteError> {
    let b = pair.base.shape;
    let one_d = own::is_segment(b);
    let connector = pair.is_connector();
    let group = pair.is_group();
    let classify_shape::ShapeEdits { style, text, geo, mut delta, alt, rows_ride } = classify_shape::shape_edits(pair, connector, work)?;
    let style = classify_shape::decide_style(pair, style, &mut delta, work);
    let (shadow, style) = classify_shape::shown_shadow(pair, style, delta.as_ref(), work);
    classify_shape::check_end_formula(pair, connector)?;
    let (rebuilt, onto, delta) = classify_shape::rebuilt_ends(pair, connector, delta);
    classify_shape::check_group_turn(pair, group)?;
    classify_shape::check_group_frame(pair, group, &delta)?;
    let (group_name, delta) = classify_shape::group_key(pair, group, delta, work)?;
    let geo = classify_shape::group_outline(group, geo);
    let delta = classify_shape::carried_outline(pair, &geo, delta, work);
    let delta = classify_shape::frame_cells(pair, one_d, classify_shape::line_flips(pair, one_d, delta));
    let (frame, flip) = classify_shape::frame_and_flip(pair, one_d, group)?;
    let redrawn = connector && (rows_ride || classify_shape::is_reframed(pair.base, pair.doc));
    let (route, file_route, respelled) = classify_shape::route_change(pair, (connector, redrawn), &frame, work);
    let delta = classify_shape::route_rows(pair, (route.as_ref(), respelled), delta, work);
    let fixed_unglued = classify_shape::fixed_unglued(pair);
    let glue_rows = classify_shape::changed_glue_rows(pair, (one_d, connector, group), work);
    let delta = classify_shape::unit_edits(pair, (group, respelled), classify_shape::connection_rows(pair, (one_d, group), delta, work), work);
    let (delta, extrusion) = classify_shape::extrusion_edit(pair, (one_d, group), delta, work);
    let (delta, block) = classify_shape::word_block(pair, (text.as_ref(), flip.as_ref()), delta, work);
    let style = classify_shape::say_words(pair, (style, text.as_ref()), work)?;
    let parts = classify_shape::ShapeParts {
        one_d,
        connector,
        group,
        frame,
        route,
        file_route,
        style,
        text,
        geo,
        alt,
        group_name,
        tier2: None,
        glue_rows,
        flip,
        extrusion: extrusion.edit,
        shown: extrusion.shown,
        shown_before: extrusion.shown_before,
        inherited: extrusion.inherited,
        delta,
        onto,
        rebuilt,
        block,
        shadow,
        fixed_unglued,
    };
    if classify_shape::unchanged(pair, &parts, work) {
        return Ok(None);
    }
    Ok(Some(classify_shape::finish(pair, parts)))
}

/// The flips of a 2-D shape of the file whose frame is written again, `pose` being the pose it has now ([`Flip`]).
fn flip_of(pair: &Pair<'_>, pose: &Pose) -> Result<Flip, WriteError> {
    let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    let was = own::page_flips(b, pair.base.outer_turn).ok_or(words.clone())?;
    let now = own::page_flips(d, pair.doc.outer_turn).ok_or(words)?;
    let turn = own::turn_of(&own::unflipped(pose, now)).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
    let mirrors = |f: (f64, f64)| (f.0 == -1.0, f.1 == -1.0);
    let text_turn = own::cell_number(d, "TxtAngle").map(f64::to_degrees).filter(|t| t.is_finite());
    let points = (was != now)
        .then(|| {
            let frame = geometry::GlueFrame::on_page(d, pair.doc.own_turn.unwrap_or(PageTurn::NONE), crate::read::Boxed::Frame);
            Some(PointsEdit { now: geometry::glue_rows_of(d)?, was: Vec::new(), frame: Some(frame?), was_frame: None, moved: true })
        })
        .flatten();
    let old = own::pose_2d(b, &pair.base.outer).ok_or(WriteError::Unsupported("a position, size or turn cell that is not a number"))?;
    let was_turn = own::turn_of(&own::unflipped(&old, was)).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
    let bare = match own::frame(&own::unflipped(&old, was), &own::unflipped(pose, now)) {
        Frame::Same if pair.dh == 0.0 => FrameChange::None,
        Frame::Same => FrameChange::Translate { dx: 0.0, dy: -pair.dh },
        Frame::Translate { dx, dy } => FrameChange::Translate { dx, dy: dy - pair.dh },
        Frame::Reshape(bare) => {
            let angle = own::turn_of(&bare).ok_or(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame"))?;
            FrameChange::Reshape { pose: bare, angle }
        }
    };
    Ok(Flip {
        now: mirrors(now),
        was: mirrors(was),
        turn,
        was_turn,
        was_size: old.size,
        scene_children: pair.base.shape.ext.get().map(|data| data.odf.kept.kept.clone()).unwrap_or_default(),
        outer: pair.doc.outer_turn,
        upright: turned_glue::stands_upright(pair.base.shape),
        text_turn,
        points,
        bare,
    })
}

/// The change of a shape's frame between the two models.
fn frame_change(pair: &Pair<'_>, one_d: bool) -> Result<FrameChange, WriteError> {
    let words = WriteError::Unsupported("a position, size or turn cell that is not a number");
    let (b, d) = (&pair.base.shape.sheet, &pair.doc.shape.sheet);
    if one_d {
        let (old, new) = (own::ends(b, &pair.base.outer).ok_or(words.clone())?, own::ends(d, &pair.doc.outer).ok_or(words)?);
        let new = if pair.remeasured && ends_rounded(&old, &new) { old } else { new };
        // A dimension line says one flip on the page by the order of its points (the bullet on flips, item 6).
        let measure = crate::read::is_dimension_line(b);
        let one = |sheet: &diacraft_doc::Sheet, outer: PageTurn| measure && own::page_flips(sheet, outer).is_some_and(|(x, y)| x != y);
        let (was, now) = (one(b, pair.base.outer_turn), one(d, pair.doc.outer_turn));
        let ends = if now { [new[1], new[0]] } else { new };
        // An outline is measured by the frame of its shape and not by the ends alone: another frame between the same ends (a width that was typed over) draws another one.
        let still = own::same_ends(&old, &new) && pair.dh == 0.0 && was == now && !classify_shape::is_drawn_elsewhere(pair);
        return Ok(if still { FrameChange::None } else { FrameChange::Ends(ends) });
    }
    let (old, new) = (own::pose_2d(b, &pair.base.outer).ok_or(words.clone())?, own::pose_2d(d, &pair.doc.outer).ok_or(words)?);
    let new = if pair.remeasured && pose_rounded(&old, &new) { old } else { new };
    // The flips as the page shows them (a member of a flipped group has mirrors its own cells do not say). A change of them writes the frame whole, whatever else changed (the bullet on
    // flips): even a change that leaves the linear part as it was (both flips and a half turn more) changes the mirrors.
    let was = own::page_flips(b, pair.base.outer_turn).unwrap_or((1.0, 1.0));
    let flips = own::page_flips(d, pair.doc.outer_turn).unwrap_or((1.0, 1.0));
    let flipped = was != flips;
    // A page that grew by `dh` puts every shape that keeps its `PinY` lower by `dh`, down the page: the shift the model sees is `dh` less.
    let reshaped = match own::frame(&old, &new) {
        Frame::Same if !flipped => return Ok(if pair.dh == 0.0 { FrameChange::None } else { FrameChange::Translate { dx: 0.0, dy: -pair.dh } }),
        Frame::Translate { dx, dy } if !flipped => return Ok(FrameChange::Translate { dx, dy: dy - pair.dh }),
        Frame::Reshape(pose) => pose,
        Frame::Same | Frame::Translate { .. } => new,
    };
    // The turn written is the turn of the frame, **not counting the flips**: they are the mirrors of the shape's geometry (`draw:mirror-horizontal`, `draw:mirror-vertical`), which
    // mirror the shape inside its frame before the transform turns it. A shape flipped both ways has a linear part that is itself a turn of half a turn
    // more than its `Angle`, and writing that turn beside the mirrors turned the shape half a turn too far. The turn the file holds beside one mirror is
    // minus the model's (`read::turn_beside_mirrors`).
    match own::turn_of(&own::unflipped(&reshaped, flips)) {
        Some(angle) => Ok(FrameChange::Reshape { pose: reshaped, angle: crate::read::turn_beside_mirrors(angle, flips.0 == -1.0, flips.1 == -1.0) }),
        None => Err(WriteError::Unsupported("a flip, a scale or a shear of a shape's frame")),
    }
}

/// The page's fields a save does not write besides what DiaCraft's document file carries: its name, background, back page, relationship, attributes and
/// unknown nodes. In a package the page's `ID`, its `NameU` and its sheet are carried (the file holds what the markup does not say; a page's size, margins and
/// orientation are written into its layout by [`page_edit`]); a flat drawing has no such file, so they are compared too (`flat`).
fn page_fields_carried(doc: &Page, base: &Page, flat: bool, steps: &mut u64) -> bool {
    if flat {
        return page_fields_same(doc, base, &PAGE_CELLS, steps);
    }
    // The name is not compared: a page under another name is a rename, which the save writes (`structure`).
    same_page_markup(doc, base)
}

/// Whether the model's page has the page's own fields the file's page has but for its name, its `ID`, its cells and the page it names as its background: whether it is that page, as far as what the
/// file holds of a page's element says (its background, its relationship, the attributes of its element and the nodes it keeps). A change of the background page a page names is written
/// (the master page it names, and DiaCraft's document file).
pub(crate) fn same_page_markup(doc: &Page, base: &Page) -> bool {
    doc.background == base.background
        && doc.rel_id == base.rel_id
        && doc.raw == base.raw
        && own::passthrough_same(&doc.passthrough, &base.passthrough)
        && own::page_kept_same(doc, base)
}

/// The page's fields besides its shapes and connections, and but for the cells named in `skip` (a save of a package compares the page's fields by
/// [`page_fields_carried`] and its sheet by what the document file carries; a flat drawing's save compares them all).
fn page_fields_same(doc: &Page, base: &Page, skip: &[&str], steps: &mut u64) -> bool {
    doc.id == base.id
        && doc.name == base.name
        && doc.name_u == base.name_u
        && doc.background == base.background
        && doc.back_page == base.back_page
        && doc.rel_id == base.rel_id
        && (if skip.is_empty() { own::sheet_same(&doc.sheet, &base.sheet, steps) } else { own::sheet_same_but(&doc.sheet, &base.sheet, skip, steps) })
        && doc.raw == base.raw
        && own::passthrough_same(&doc.passthrough, &base.passthrough)
        && own::page_kept_same(doc, base)
}

/// The model's changes since it was read: `doc` against `base`, matched through `held` (the index the caller holds) and `fresh` (the index reading
/// the file again gives). The document's other fields, each page's, and the pages in the same order are compared first. `held` maps a shape of the
/// model to its element's ordinal, and `fresh` maps the baseline's shapes to the same ordinals: so a second save, whose model keeps the first's `ID`s
/// while a delete renumbered the elements, matches each shape to the shape of the file it is.
pub(crate) fn compare(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    compare_with(doc, base, held, fresh, false, limits, work)
}

/// [`compare`], where `flat` says the drawing is a flat one: its document's own DiaCraft data is the save's to write (the flat extension), a
/// change of it is no refusal and no part of the difference, and the caller compares it; and it has no document file, so what that file carries is compared and a
/// change of it is refused ([`document_same`], [`page_fields_carried`]).
pub(crate) fn compare_with(
    doc: &Document,
    base: &Document,
    held: &ShapeIndex,
    fresh: &ShapeIndex,
    flat: bool,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Diff, WriteError> {
    if !document_same(doc, base, flat, &work.file_styles, &mut work.cells_compared, work.model_path) {
        // A change of the style sheets that is not a sheet added last says what is wrong with it.
        if !flat && let Err(words) = splice::styles::newstyles::plan(doc, base, &work.file_styles, &mut work.cells_compared, work.model_path) {
            return Err(WriteError::Unsupported(words));
        }
        return Err(WriteError::Unsupported(document_difference(doc, base, flat)));
    }
    document::check_page_indexes(held, fresh, base)?;
    let structure = super::structure::of(doc, base, held, fresh, flat, limits, work)?;
    let mut diff = Diff { structure, metadata: metadata_differs(doc, base, flat), ..Diff::default() };
    document::declare_layers((doc, base), (held, fresh), flat, &mut diff, work)?;
    let fills = Fills::new(doc);
    let (doc_comments, base_comments) = document::comments_by_page(doc, base, work)?;
    diff.pages = {
        let pass =
            document::PagePass { doc, base, held, fresh, flat, fills: &fills, doc_comments: &doc_comments, base_comments: &base_comments, limits };
        document::compare_pages(&pass, &diff, work)?
    };
    Ok(diff)
}

/// The shapes of `page`, whose place in the model is `at`, as the new shapes of a page the file lacks (what a master page the save writes holds), each placed against the height the page's sheet gives.
pub(in crate::write) fn page_as_new(
    doc: &Document,
    at: usize,
    page: &Page,
    new_layers: &[elements::layers::NewLayer],
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<PageDiff, WriteError> {
    let fills = Fills::new(doc);
    let blank = Page { sheet: std::sync::Arc::clone(&page.sheet), ..Page::new(page.id, &page.name) };
    let none = PageShapes::new(PageSource::MasterPage(usize::MAX));
    let markup = work.new_page_layers.clone();
    let shadows = shadow_defaults::ShadowDefaults::new(doc, doc);
    let mut diff = compare_page(ComparePage::of_new((&fills, &shadows), (at, page, &blank), &none, (markup, new_layers), limits), work)?;
    diff.held_at = None;
    Ok(diff)
}

/// The `Layer` section the page `h` of the file had when the drawing was read, DiaCraft's data included: the model a save made or changed the page with, when one did, else the baseline's page.
fn read_layers<'b>(base: &'b Document, held: &'b ShapeIndex, h: usize) -> Option<&'b diacraft_doc::Section> {
    let page: &Page = match held.page(h).and_then(|p| p.saved()) {
        Some(saved) => saved,
        None => base.pages.get(h)?,
    };
    page.sheet.section(&diacraft_doc::SectionKey::new("Layer", None)).map(|s| &**s)
}

fn nodes_of<'a>(
    doc: &'a Page,
    base: &'a Page,
    indexes: (&PageShapes, &PageShapes),
    replaced: &HashSet<u32>,
    limits: &Limits,
    work: &mut WriteWork,
) -> Result<Nodes<'a>, WriteError> {
    let (held, fresh) = indexes;
    // A group written anew is walked as a new shape is: it is no node (`news_of` takes it).
    let doc_nodes = match walk(&doc.shapes, &|id| held.ordinal(id).filter(|_| !replaced.contains(&id)), true, limits, work)? {
        Ok(nodes) => nodes,
        Err(_) => return Err(WriteError::Mismatch("a shape of the drawing could not be walked")),
    };
    let base_nodes = match walk(&base.shapes, &|id| fresh.ordinal(id), false, limits, work)? {
        Ok(nodes) => nodes,
        Err(_) => return Err(WriteError::Mismatch("the file holds a shape its index does not")),
    };
    let by_ord: HashMap<u32, usize> = base_nodes.iter().enumerate().map(|(i, n)| (n.ord, i)).collect();
    if by_ord.len() != base_nodes.len() {
        return Err(WriteError::Mismatch("two shapes of the file have one element"));
    }
    let doc_ords: HashSet<u32> = doc_nodes.iter().map(|n| n.ord).collect();
    if doc_ords.len() != doc_nodes.len() {
        return Err(WriteError::Mismatch("two shapes of the drawing have one element"));
    }
    Ok(Nodes { doc: doc_nodes, base: base_nodes, by_ord })
}

/// The page cells that differ between the model's page and the file's, with their values: `None` when the page's size, margins and orientation are
/// as they were. A cell that holds a formula gives what it came to: DiaCraft's data carries the formula.
pub(crate) fn page_edit(doc: &Page, base: &Page, steps: &mut u64) -> Result<Option<PageEdit>, WriteError> {
    let mut changes: Vec<(&'static str, Option<CellVal>)> = Vec::new();
    for name in PAGE_CELLS {
        *steps = steps.saturating_add(1);
        if own::one_cell_same(&doc.sheet, &base.sheet, name) {
            continue;
        }
        let value = doc.sheet.cell(name).map(CellVal::of_page).transpose().map_err(WriteError::Unsupported)?;
        changes.push((name, value));
    }
    if changes.is_empty() {
        return Ok(None);
    }
    let number = |p: &Page| p.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number());
    let (height_was, height_now) = (number(base), number(doc));
    let words = WriteError::Unsupported("a page with no height");
    styling::stylemap::page_ops(&changes).map_err(WriteError::Unsupported)?;
    Ok(Some(PageEdit { changes, height_was: height_was.ok_or(words.clone())?, height_now: height_now.ok_or(words)? }))
}

fn compare_page(ctx: ComparePage<'_, '_>, work: &mut WriteWork) -> Result<PageDiff, WriteError> {
    let height_was =
        ctx.base.sheet.cell("PageHeight").and_then(|c| c.value.as_ref()?.number()).ok_or(WriteError::Unsupported("a page with no height"))?;
    let height = ctx.size.as_ref().map_or(height_was, |s| s.height_now);
    let mut page = PageDiff {
        page_at: ctx.at,
        held_at: None,
        source: ctx.indexes.1.source,
        height,
        width: ctx.doc.sheet.cell("PageWidth").and_then(|c| c.value.as_ref()?.number()).unwrap_or(0.0),
        height_was,
        size: ctx.size.clone(),
        unit: page_unit(if work.model_path { ctx.doc } else { ctx.base }),
        elements: ctx.indexes.1.elements(),
        shapes: Vec::new(),
        deleted: Vec::new(),
        levels: Vec::new(),
        glue: Vec::new(),
        survivors: Vec::new(),
        new: Vec::new(),
        new_connects: Vec::new(),
        line_groups: HashSet::new(),
        layers: elements::layers::PageLayers::default(),
        unkept: Vec::new(),
        kept_frames: HashMap::new(),
        glued_to_groups: Vec::new(),
        target_poses: HashMap::new(),
        renumber: Vec::new(),
        layer_flags: Vec::new(),
        comments: None,
        tied: Vec::new(),
        faces: Vec::new(),
        stamped: HashSet::new(),
        stamped_groups: Vec::new(),
        regroup: None,
    };
    let mut replaced = replaced::groups(ctx.doc, ctx.base, ctx.indexes.0, ctx.limits, work)?;
    let mut nodes = nodes_of(ctx.doc, ctx.base, ctx.indexes, &replaced, ctx.limits, work)?;
    if replaced::shapes((&nodes, height), (ctx.indexes.0, ctx.tier2_in_file), &mut replaced, work)? {
        nodes = nodes_of(ctx.doc, ctx.base, ctx.indexes, &replaced, ctx.limits, work)?;
    }
    masters_changed::mark(ctx.masters, &mut nodes.doc, work)?;
    page_compare::lost_and_gained(&ctx, &mut page, (&nodes, &replaced))?;
    page_compare::layers_for_new_shapes(&ctx, &mut page, work)?;
    let new_ids: HashSet<u32> = page.new.iter().map(|n| n.shape.id).collect();
    let line_groups = glue::LineGroups::of(ctx.doc, ctx.base, (&nodes, &page.new), work)?;
    (page.glue, page.new_connects) = glue::glue_edits((ctx.doc, ctx.base, &line_groups), ctx.indexes, &page.deleted, &new_ids, work)?;
    page.line_groups = line_groups.doc;
    let (moved, regrouped) = page_compare::named_ids(&ctx, &mut page, (&nodes, &replaced), work)?;
    page_compare::file_shapes_only(ctx.indexes.0, &mut page, &new_ids);
    page_compare::glued_target_poses(&mut page, &nodes, work);
    let glue_of = page_compare::connector_ends(&page);
    let mut run = page_compare::prepare_loop(&ctx, &page, &nodes, moved, regrouped, glue_of, work)?;
    let layers_made = page_compare::compare_shapes(&ctx, &mut page, &nodes, &mut run, work)?;
    page.renumber = renumbered(ctx.doc, ctx.indexes.0, &page.shapes, &page.glue, (&new_ids, &page.line_groups), work)?;
    page_compare::figures_on_layer(&ctx, &mut page, layers_made, work)?;
    page_compare::unkept_groups(&ctx, &mut page, &nodes, &run, work);
    Ok(page)
}

/// The ends of connectors of the file glued to a standard point of a shape of `changes` whose points the save may name anew ([`Flip::renames_points`]), but those the save glues anew anyway (`glue`) and those of new connectors:
/// one pass of the page's connections, when there is any such shape.
fn renumbered(
    doc: &Page,
    held: &PageShapes,
    changes: &[ShapeDiff],
    glue: &[GlueEdit],
    (new_ids, line_groups): (&HashSet<u32>, &HashSet<u32>),
    work: &mut WriteWork,
) -> Result<Vec<Renumber>, WriteError> {
    let flipped: HashMap<u32, u32> =
        changes.iter().filter(|c| !c.group && c.flip.as_ref().is_some_and(Flip::renames_points)).map(|c| (c.id, c.ord)).collect();
    if flipped.is_empty() && held.group_glue().is_empty() && work.group_glue.is_empty() {
        return Ok(Vec::new());
    }
    work.charge_steps(doc.connects.len().saturating_add(glue.len()))?;
    let anew: HashSet<(u32, bool)> = glue.iter().map(|g| (g.ord, g.start)).collect();
    let mut out = Vec::new();
    for c in doc.connects.iter().filter(|c| !new_ids.contains(&c.from_sheet) && !line_groups.contains(&c.from_sheet)) {
        let Some(row) = c.to_part.and_then(|part| part.checked_sub(100)) else { continue };
        let (Some(start), Some(ord)) = (end_named(c.from_cell.as_deref()), held.ordinal(c.from_sheet)) else { continue };
        if anew.contains(&(ord, start)) {
            continue;
        }
        // A group whose points the file names another way than the save does (by its sides, by its own elements or by the fixed map): the end is named by the id it has now.
        let id = group_id_changed(held, (&work.group_glue, doc.id), c.to_sheet, row);
        let target = if id.is_some() { held.ordinal(c.to_sheet) } else { flipped.get(&c.to_sheet).copied().filter(|_| row < 4) };
        let Some(target) = target else { continue };
        out.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the connections of a page", max: out.len() as u64 })?;
        out.push(Renumber { ord, start, target, row, id });
    }
    Ok(out)
}

/// The glue id the row `row` of the shape `group` is named by now (`now`: what the save names the points of the groups of the page `page` by, else the fixed map) when the file named it another way
/// (`held`: what its entry said, else the fixed map): `None` when the two agree, as they do for every shape that is no group with an entry that says it.
fn group_id_changed(held: &PageShapes, (now, page): (&crate::write::GroupGlues, u32), group: u32, row: u32) -> Option<u32> {
    let id = |glue: Option<&GroupGlue>| glue.and_then(|glue| glue.id(row)).unwrap_or_else(|| elements::shapes::glue_id(row, false));
    let (was, is) = (id(held.group_glue().get(&group)), id(now.get(&(page, group))));
    (was != is).then_some(is)
}

/// The `ID`s of the groups of the file whose frame is not the box of their members, **among the groups that this save changed something under**: a member (at any depth)
/// whose pose cells differ from the file's, a member the model took away, or the group's own pose cells. The file holds a group as its members and the reader gives the box
/// of them, so a group the model holds to a size (`LockCalcWH`, a margin) has a frame the file does not keep, which a member that moved or turned makes a different box from
/// the one the last save wrote (the frame is then off by what the member moved). A group that nothing under it changed is not looked at: a note said so when it was written,
/// and a page edited elsewhere says nothing of it. One pass over the page's nodes, last to first (a member comes after its group), each once, **counted in `steps`**; none
/// when nothing changed a pose or took a shape away. The boxes are the leaves' (a member group counts by its own members' box, carried by its own place, and not by its own
/// frame), as for a new group ([`crate::write::elements::groups::spans_inside`]); a group whose frame or whose members' are not numbers is no group to tell of (the comparison refuses what it cannot write).
fn unkept_in_file(
    nodes: &Nodes<'_>,
    changes: &Changes<'_>,
    (page, file): (usize, &PageShapes),
    (figures, page_id): (&crate::write::GroupFigures, u32),
    work: &mut WriteWork,
) -> Vec<u32> {
    if !unkept::has_change(nodes, changes) {
        return Vec::new();
    }
    let n = nodes.doc.len();
    let (changed_own, deleted) = (changes.own, changes.deleted);
    // Something at or under a node changed: its own pose, or a shape the model took away from it.
    let mut below = vec![false; n];
    unkept::deleted_changes(nodes, deleted, &mut below);
    let mut inside = vec![elements::groups::Span::Empty; n];
    if changes.moved {
        unkept::moved_changes(nodes, changes.new, (&mut below, &mut inside), work);
    }
    unkept::fold_to_parents(nodes, (changed_own, &mut below), &mut inside, work);
    unkept::collect(nodes, (page, file), (figures, page_id), (changed_own, &below, &inside), work)
}

/// The connectors glued to a group of the page, to the group itself, as `(group, connector)` sorted and with no pair twice (a connector glued by both ends is one): for the
/// groups of the file in `nodes` and the new groups in `new`. One pass over the page's connections.
fn glued_to_groups(doc: &Page, nodes: &Nodes<'_>, new: &[NewShape]) -> Vec<(u32, u32)> {
    let groups: HashSet<u32> = nodes
        .doc
        .iter()
        .filter(|n| own::is_drawn_group(n.shape))
        .map(|n| n.id)
        .chain(new.iter().filter(|n| own::is_drawn_group(&n.shape)).map(|n| n.shape.id))
        .collect();
    let mut out: Vec<(u32, u32)> = doc.connects.iter().filter(|c| groups.contains(&c.to_sheet)).map(|c| (c.to_sheet, c.from_sheet)).collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// The ordinals of the baseline's modelled shapes the model no longer has.
fn deleted(nodes: &Nodes<'_>) -> Vec<u32> {
    let doc: HashSet<u32> = nodes.doc.iter().map(|n| n.ord).collect();
    let mut out: Vec<u32> = nodes.base.iter().map(|n| n.ord).filter(|o| !doc.contains(o)).collect();
    out.sort_unstable();
    out
}

/// The levels whose shapes the model has in another order than the baseline had them.
fn levels(nodes: &Nodes<'_>) -> Vec<Level> {
    let group = |list: &[Node<'_>]| {
        let mut by_parent: HashMap<u32, Vec<u32>> = HashMap::new();
        for n in list {
            let parent = match n.home {
                Home::Page => 0,
                Home::File(ord) => ord,
                // A member of a new group is in no level of the file's.
                Home::New => continue,
            };
            by_parent.entry(parent).or_default().push(n.ord);
        }
        by_parent
    };
    let (was, now) = (group(&nodes.base), group(&nodes.doc));
    let mut out = Vec::new();
    for (parent, current) in &now {
        let Some(before) = was.get(parent) else { continue };
        let kept: HashSet<u32> = current.iter().copied().collect();
        let before: Vec<u32> = before.iter().copied().filter(|o| kept.contains(o)).collect();
        if before != *current {
            out.push(Level { parent: *parent, was: before, now: current.clone() });
        }
    }
    out.shared_sort_by_key(|l| l.parent);
    out
}

/// The end of a connector a connection is from: `Some(true)` for the begin (`BeginX`, `BeginY`), `Some(false)` for the end, `None` for any other cell.
pub(crate) fn end_named(from_cell: Option<&str>) -> Option<bool> {
    match from_cell {
        Some("BeginX" | "BeginY") => Some(true),
        Some("EndX" | "EndY") => Some(false),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/changes/compare/tests.rs"]
mod tests;
