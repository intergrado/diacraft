//! Convert to Group: pictures and plain shapes become groups of editable shapes.
//!
//! The rules are in `docs/commands/shapes.md`, "Convert to Group". An SVG picture is read by the
//! reader a paste uses (`diacraft_svg::read`) and its shapes are brought in as a paste brings another drawing's; a metafile is
//! converted from the display list the page draws it from (`convert_group/metafile.rs`); what reached the picture by its `ID` reaches the group, as
//! for Change Shape (`change_ids.rs`); an instance of a master is converted only with `break_master` (`crate::draw::local::unlink_master`,
//! [`breaks_a_master`]). At most [`MAX_PICTURES`] pictures and [`MAX_BYTES`] of their files go in one call, their shapes and segments held to the
//! reader's budgets for one read, and nothing is written until every picture has been read.

mod for_ungroup;
mod member;
mod metafile;
mod object;
mod phases;
mod spent;

pub use for_ungroup::{ungroup_breaks_a_master, ungroup_takes_a_picture};
pub use member::member_shows_a_bitmap;

use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::cells_of;
use diacraft_doc::standin::Original;
use diacraft_doc::{
    Cell, CellAddr, Document, ForeignData, Links, Resolver, Row, RowKey, Section, SectionKey, Shape, ShapeList, ShapeRef, ShapeType, Sheet, SheetRef,
    Source, Value,
};
use diacraft_svg::read::{Limits, ReadError, Selection, Stretch, read as read_svg, read_stretched};

use crate::draw::change::kept_cell;
use crate::draw::layers::{self, Locks};
use crate::draw::local::unlink_master;
use crate::draw::pictures::shown_foreign;
use crate::draw::protect::{self, Lock, Passed, Why, passed_words};
use crate::draw::read::Reader;
use crate::draw::scan::Named;
use crate::draw::settle::commit;
use crate::draw::shapes::deleted_part::{leave_markers, parts_at};
use crate::draw::worked::Worked;
use crate::draw::{Problem, require_page, shape_mut};
pub(crate) use for_ungroup::{convert_for_ungroup, pictures_among};
use metafile::Notes;
use spent::Spent;

/// The most pictures one call converts.
pub const MAX_PICTURES: usize = 1_024;

/// The most bytes of SVG and metafiles one call reads, all its pictures together (the same picture shown twice counts twice, as it is read twice): four times the most one SVG may be.
pub const MAX_BYTES: u64 = 4 * Limits::CEILING.max_input_bytes as u64;

/// Cells of a picture's frame, which the group takes.
const FRAME: [&str; 10] = ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "ResizeMode"];

/// The other cells of a picture that the group takes: its layers, its tooltip, the block of its text and its protection cells.
const CARRIED: [&str; 38] = [
    "LayerMember",
    "Comment",
    "TxtPinX",
    "TxtPinY",
    "TxtLocPinX",
    "TxtLocPinY",
    "TxtWidth",
    "TxtHeight",
    "TxtAngle",
    "LeftMargin",
    "RightMargin",
    "TopMargin",
    "BottomMargin",
    "VerticalAlign",
    "TextBkgnd",
    "TextBkgndTrans",
    "TextDirection",
    "LockWidth",
    "LockHeight",
    "LockAspect",
    "LockMoveX",
    "LockMoveY",
    "LockRotate",
    "LockBegin",
    "LockEnd",
    "LockDelete",
    "LockSelect",
    "LockFormat",
    "LockCustProp",
    "LockTextEdit",
    "LockVtxEdit",
    "LockCrop",
    "LockGroup",
    "LockCalcWH",
    "LockReplace",
    "LockFromGroupFormat",
    "LockThemeColors",
    "LockThemeEffects",
];

/// The sections of a picture whose rows the group takes.
const ROWS: [&str; 3] = ["Property", "User", "Hyperlink"];

/// The sections that style a picture's text, which go with it.
const TEXT_SECTIONS: [&str; 4] = ["Character", "Paragraph", "Tabs", "Field"];

/// The most rows of one section that are carried.
const MAX_ROWS: usize = 1_024;

/// The word for ink of another program, which Ungroup leaves as it is.
const INK: &str = "ink";

/// Closer than this to the box the picture's own crop is no crop.
const SAME: f64 = 1.0e-6;

/// A picture or a plain shape that became a group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Converted {
    /// The `ID` it had.
    pub picture: u32,
    /// The `ID` of the group that takes its place: the same for a plain shape, which keeps its own.
    pub group: u32,
    /// How many shapes the group holds, at every depth: none for a plain shape.
    pub shapes: usize,
}

/// What a conversion did.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Outcome {
    pub converted: Vec<Converted>,
    /// The shapes left as they are, each with the words of why.
    pub skipped: Vec<(u32, String)>,
    /// What was drawn differently, once for each kind with a count, and what else the person should know.
    pub notes: Vec<String>,
    /// The highest `ID` given on the page.
    pub highest: u32,
}

/// What a picture is read as.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    Svg,
    /// An EMF, an EMF+ or a WMF, by its bytes.
    Metafile,
}

/// A picture to convert.
struct Wanted {
    /// The name of a picture that is its master's: it converts with `break_master` alone, as that breaks the link.
    of_master: Option<String>,
    media: Arc<diacraft_doc::Media>,
    form: Form,
    /// What the shape holds besides its picture, in a word, when it stands for something of another program.
    object: Option<&'static str>,
}

/// What a shape named is.
enum Kind {
    Picture(Wanted),
    /// A plain shape, with its name: converted when no picture is named with it ((B)).
    Plain(String),
    /// A plain shape that is an instance of a master, with its name: converted as a plain shape is when the call breaks the link.
    Instance(String),
    /// Left as it is.
    Skip(Skip),
}

/// Why a shape is left as it is.
struct Skip {
    /// The words `skipped` gives it beside a picture that is converted.
    says: String,
    /// The words it is given when no picture is named, when they say more than `says`: they name the case it is ((B)). A call that converts nothing is refused in these.
    refuses: Option<String>,
    /// Whether a Protection lock is the why (a call that is refused whole for one ends as every refusal by a lock ends: [`protect::CLEAR_LOCK`]).
    by_protection: bool,
}

/// One picture read, and where its shapes go.
struct Read {
    /// The picture is its master's, and the shape loses that link first.
    of_master: bool,
    id: u32,
    at: ShapeRef,
    made: Made,
    /// What the picture's shape held besides it, in words, which is gone with it.
    gone: Option<String>,
    /// Where the lower-left corner of the image box is in the picture's own frame.
    offset: (f64, f64),
    cropped: bool,
}

/// The shapes a picture made, on a page the size of its image box, and what was drawn differently.
struct Made {
    document: Document,
    page: u32,
    ids: Vec<u32>,
    notes: Notes,
}

/// Where the shapes of a picture go: its image box in drawing units, and drawing units to an inch of paper.
#[derive(Clone, Copy)]
struct Place {
    image: (f64, f64),
    per_inch: f64,
}

impl Skip {
    fn new(says: String) -> Skip {
        Skip { says, refuses: None, by_protection: false }
    }

    /// A shape that is no picture and cannot be turned into a group, with the case `why`.
    fn not_picture(name: &str, why: &str) -> Skip {
        Skip {
            refuses: Some(format!(crate::said!("Convert to Group takes plain shapes drawn on the page; {why}"), why = why)),
            ..Skip::new(format!(crate::said!("{name} is not a picture"), name = name))
        }
    }
}

/// Why the shape `shape`, which holds no picture, is not turned into a group: `None` for a plain shape, what the reference application was read to convert. A connector is one, and stays a connector
/// as a group; what keeps a member of a group is [`member::refusal`].
fn not_plain(shape: &Shape, name: &str) -> Option<String> {
    if shape.kind == ShapeType::Group || !shape.children.is_empty() {
        Some(format!(crate::said!("{name} is a group already"), name = name))
    } else if shape.kind == ShapeType::Guide {
        Some(format!("{name} is a guide"))
    } else if shape.kind != ShapeType::Shape || shape.foreign.is_some() {
        Some(format!(crate::said!("{name} is an object, not a plain shape"), name = name))
    } else {
        None
    }
}

/// What the picture `media` is read as: `None` for one that does not convert.
fn form_of(media: &diacraft_doc::Media) -> Option<Form> {
    if Original::of_media(media) == Some(Original::Svg) {
        return Some(Form::Svg);
    }
    diacraft_metafile::sniff(&media.bytes).map(|_| Form::Metafile)
}

/// What a picture shape holds besides its picture: an object or ink of another program. `shown` is the data the shape shows, its own or its master's.
fn object_of(shape: &Shape, shown: &ForeignData) -> Option<&'static str> {
    let kind = shown.attr("ForeignType");
    if kind == Some("Ink") {
        return Some(INK);
    }
    (kind == Some("Object") || crate::across::hold::is_odf_object(shape)).then_some("object")
}

/// The word of the format of a picture that does not convert, with its article.
fn format_words(media: &diacraft_doc::Media) -> String {
    if diacraft_doc::standin::is_webp(&media.bytes) {
        return "a WebP".to_owned();
    }
    match crate::draw::pictures::inspect(&media.bytes).map(|info| info.format.word().to_ascii_uppercase()) {
        // "an EMF" is read letter by letter; the others begin with a consonant sound.
        Ok(word) if word == "EMF" => format!("an {word}"),
        Ok(word) => format!("a {word}"),
        Err(_) => "a picture of another type".to_owned(),
    }
}

/// Whether the shape at `at` is made from a master by itself: it names one, or stands for a shape of one while no shape round it can hold the master. A member that stands for a shape of a master
/// is a part of the instance round it.
fn is_whole_instance(shape: &Shape, at: &ShapeRef) -> bool {
    shape.master.is_some() || shape.master_shape.is_some() && at.path.len() < 2
}

/// What the plain shape at `at` is, unless it is a member that stays as it is.
fn plain_kind(doc: &Document, reader: &Reader<'_>, shape: &Shape, at: &ShapeRef, id: u32, name: String) -> Kind {
    if let Some(skip) = member::refusal(doc, reader, shape, at, id, &name) {
        Kind::Skip(skip)
    } else if is_whole_instance(shape, at) {
        Kind::Instance(name)
    } else {
        // A part of a shape made from a master is converted as a plain member is, and keeps its link.
        Kind::Plain(name)
    }
}

fn classify(doc: &Document, reader: &Reader<'_>, worked: &Worked<'_>, locks: &mut Locks, page: u32, id: u32, at: &ShapeRef) -> Result<Kind, Problem> {
    let shape = reader.doc().shape(at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let name = protect::name_of(doc, at, id);
    // A shape on a locked layer is left as it is whatever it is, in the words of the lock, as every command that names shapes does.
    if let Some(layer) = locks.of(worked, page, shape, || SheetRef::Shape(at.clone()))? {
        return Ok(Kind::Skip(Skip::new(layers::locked_words(id, &layer))));
    }
    // A picture of a master holds no data of its own, and shows the master's.
    let shown = shown_foreign(reader.resolver(), at, shape).and_then(|data| Some((data, data.picture.as_ref()?)));
    let Some((data, media)) = shown else {
        return Ok(match not_plain(shape, &name) {
            Some(why) => Kind::Skip(Skip::not_picture(&name, &why)),
            None => plain_kind(doc, reader, shape, at, id, name),
        });
    };
    let object = object_of(shape, data);
    let Some(form) = form_of(media) else {
        let word = format_words(media);
        let what = object.map_or_else(|| format!("the picture {name} is"), |object| format!("the {object} in {name} shows"));
        return Ok(Kind::Skip(Skip::new(format!("{what} {word}: Convert to Group converts only SVG, EMF, WMF and StarView pictures"))));
    };
    let sheet = SheetRef::Shape(at.clone());
    let passed = if protect::is_on(reader, &sheet, Lock::Delete) {
        // The convert takes the picture away, as a delete does: the words `shape.delete` gives.
        Some((Passed { id, name: name.clone(), why: Why::Own(Lock::Delete) }, "deleted"))
    } else {
        // A picture inside a group whose members are locked.
        protect::locked_group_above(doc, reader, at).map(|group| (Passed { id, name: name.clone(), why: Why::InGroup { group } }, "converted"))
    };
    if let Some((passed, done)) = passed {
        return Ok(Kind::Skip(Skip { by_protection: true, ..Skip::new(passed_words(&[passed], done).unwrap_or_default()) }));
    }
    let of_master = shape.foreign.is_none().then_some(name);
    Ok(Kind::Picture(Wanted { of_master, media: Arc::clone(media), form, object }))
}

/// B: turns each of the plain shapes into a group of no members: its kind changes and nothing else of it, but an instance first loses its master, keeping what it gave. A part of
/// a shape made from a master keeps its link, as the shape keeps its master.
fn convert_plain(doc: &mut Document, page: u32, plain: Vec<(u32, ShapeRef)>, outcome: &mut Outcome) -> Result<(), Problem> {
    let mut changed = Vec::new();
    for (id, at) in &plain {
        if doc.shape(at).is_some_and(|shape| is_whole_instance(shape, at)) {
            changed.extend(unlink_master(doc, page, at)?);
        }
        shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?.kind = ShapeType::Group;
        outcome.converted.push(Converted { picture: *id, group: *id, shapes: 0 });
    }
    if !changed.is_empty() {
        commit(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    }
    Ok(())
}

/// What each shape of `ids` (distinct, on `page`) is.
fn kinds_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<(u32, ShapeRef, Kind)>, Problem> {
    let named = Named::of(doc, page, ids.iter().copied())?;
    let reader = Reader::new(doc);
    let worked = Worked::new(doc);
    let mut locks = Locks::default();
    let mut kinds = Vec::with_capacity(ids.len());
    for id in ids {
        let at = named.require(*id)?;
        let kind = classify(doc, &reader, &worked, &mut locks, page, *id, &at)?;
        kinds.push((*id, at, kind));
    }
    Ok(kinds)
}

/// The shapes among `kinds` that stand for a part of a master's shape, each with the shape of the master.
fn parts_of(doc: &Document, page: u32, kinds: &[(u32, ShapeRef, Kind)]) -> Vec<(ShapeRef, u32)> {
    let parts = parts_at(doc, page, kinds.iter().map(|(_, at, _)| at.path.as_slice()));
    kinds.iter().zip(parts).filter_map(|((_, at, _), part)| Some((at.clone(), part?))).collect()
}

/// Marks as deleted each of `parts` that the shape which stood for it stands for no more: its instance would be given the part again beside what the shape became.
fn mark_parts(doc: &mut Document, page: u32, parts: &[(ShapeRef, u32)]) -> Result<(), Problem> {
    for (at, part) in parts {
        if let Some((_, group)) = at.path.split_last()
            && doc.shape(at).is_some_and(|shape| shape.master_shape != Some(*part))
        {
            leave_markers(doc, page, group, std::iter::once(*part))?;
        }
    }
    Ok(())
}

/// Whether Convert to Group of the shapes `ids` of `page` with `break_master` would break one of them from its master, which the window asks the person about first. With a
/// picture that converts among them the call converts pictures, so a picture of a master is what counts then; and no for shapes that cannot be looked at, which the command refuses in its own words.
pub fn breaks_a_master(doc: &Document, page: u32, ids: &[u32]) -> bool {
    let ids = crate::draw::scan::distinct(ids);
    if ids.len() > MAX_PICTURES {
        return false;
    }
    kinds_of(doc, page, &ids).is_ok_and(|kinds| {
        if phases::pictures_named(&kinds, true) {
            kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Picture(picture) if picture.of_master.is_some()))
        } else {
            kinds.iter().any(|(_, _, kind)| matches!(kind, Kind::Instance(_)))
        }
    })
}

/// The words of a read that gives no shapes.
fn cannot(name: &str, why: &ReadError) -> Problem {
    let words = match why {
        ReadError::Unsupported { features } => {
            let kinds: Vec<&str> = features.iter().map(|f| f.words()).collect();
            let list = match kinds.split_last() {
                Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
                _ => kinds.join(", "),
            };
            format!(crate::said!("its SVG uses {list}, which has no editable form, so it stays a picture"), list = list)
        }
        ReadError::Empty => crate::said!("its SVG draws nothing").to_owned(),
        why => why.to_string(),
    };
    unconverted(name, &words)
}

/// The refusal of a picture that cannot be converted, and why.
fn unconverted(name: &str, why: &str) -> Problem {
    Problem::failed(format!("the picture {name} cannot be converted: {why}"))
}

/// The number of a cell of the picture, 0 when it holds none.
fn number(reader: &Reader<'_>, at: &ShapeRef, name: &str) -> f64 {
    reader.number(&SheetRef::Shape(at.clone()), name)
}

/// Reads the picture at `at` and lays its shapes on its image box.
fn read_one(doc: &Document, page: u32, id: u32, at: ShapeRef, wanted: &Wanted, spent: &mut Spent) -> Result<Read, Problem> {
    let media = &wanted.media;
    let name = protect::name_of(doc, &at, id);
    spent.bytes = spent.bytes.saturating_add(media.bytes.len() as u64);
    if spent.bytes > MAX_BYTES {
        return Err(Problem::failed(format!(
            "the pictures hold more than {} MiB between them, and Convert to Group reads no more in one step: convert fewer at a time",
            MAX_BYTES / (1024 * 1024)
        )));
    }
    let reader = Reader::new(doc);
    let (width, height) = (number(&reader, &at, "Width"), number(&reader, &at, "Height"));
    let given = |name: &str, whole: f64| {
        let v = number(&reader, &at, name);
        if v.is_finite() && v > 0.0 { v } else { whole }
    };
    let image = (given("ImgWidth", width), given("ImgHeight", height));
    let offset = (number(&reader, &at, "ImgOffsetX"), number(&reader, &at, "ImgOffsetY"));
    if !(image.0 > 0.0 && image.1 > 0.0 && offset.0.is_finite() && offset.1.is_finite()) {
        return Err(unconverted(&name, crate::said!("it has no size")));
    }
    let cropped = offset.0 < -SAME || offset.1 < -SAME || offset.0 + image.0 > width + SAME || offset.1 + image.1 > height + SAME;
    // Drawing units to a paper inch: line weights and text are on paper, and the box is in drawing units.
    let place = Place { image, per_inch: crate::draw::units_per_inch(doc, page) };
    let made = match wanted.form {
        Form::Svg => svg_shapes(media, &name, place, spent)?,
        Form::Metafile => metafile::read(&media.bytes, place, spent).map_err(|why| match why {
            metafile::Refusal::Words(why) => unconverted(&name, &why),
            metafile::Refusal::Budget(problem) => problem,
        })?,
    };
    let gone =
        wanted.object.map(|object| format!(crate::said!("the {object} in {name} is gone: its picture became shapes"), object = object, name = name));
    Ok(Read { of_master: wanted.of_master.is_some(), id, at, made, gone, offset, cropped })
}

/// The shapes of an SVG laid on `place`.
fn svg_shapes(media: &diacraft_doc::Media, name: &str, place: Place, spent: &mut Spent) -> Result<Made, Problem> {
    let Place { image, per_inch: k } = place;
    let first = read_svg(&media.bytes, &Limits::default()).map_err(|why| cannot(name, &why))?;
    spent.shapes = spent.shapes.saturating_add(first.work.shapes);
    spent.segments = spent.segments.saturating_add(first.work.path_segments);
    spent.check()?;
    let (sx, sy) = (image.0 / first.size.0, image.1 / first.size.1);
    let (px, py) = (sx / k, sy / k);
    if !(sx.is_finite() && sy.is_finite() && sx > 0.0 && sy > 0.0 && px > 0.0 && py > 0.0) {
        return Err(unconverted(name, crate::said!("its size is not one its SVG can be laid on")));
    }
    let close = |a: f64| (a - 1.0).abs() < 1.0e-9;
    let selection = if close(sx) && close(sy) && close(px) && close(py) {
        first
    } else {
        let stretch = Stretch { x: sx, y: sy, lengths: px.min(py), fine: px.max(py) };
        read_stretched(&media.bytes, &Limits::default(), stretch).map_err(|why| cannot(name, &why))?
    };
    let Selection { document, page, ids, notes, .. } = selection;
    Ok(Made { document, page, ids, notes: Notes::of_reader(&notes) })
}

/// A copy of the picture's cell `name` for the group: its own as it is, one it inherits as the value it has.
fn carried_cell(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<Cell> {
    let found = res.resolve(sheet, &CellAddr::direct(name))?;
    if found.formula.source == Source::Local {
        return found.formula.cell.cloned();
    }
    kept_cell(&found)
}

/// The rows of `name` the picture has, each cell its own as it is and one it inherits as the value it has. `Err` with the count when the picture has more rows than are carried.
fn carried_rows(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Result<Option<Section>, usize> {
    let key = SectionKey::new(name, None);
    let Some(rows) = res.effective_rows_within(sheet, &key, MAX_ROWS) else { return Ok(None) };
    let rows = rows?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut section = Section::new(name, None);
    for row in rows {
        let cells = cells_of(row.cells.iter().filter_map(|(n, found)| kept_cell(found).map(|c| (n.clone(), c))));
        let mut made = Row { cells, row_type: row.row_type.clone(), ..Row::default() };
        match &row.key {
            RowKey::Name(n) => made.name = Some(Arc::clone(n)),
            RowKey::Ix(ix) => made.ix = Some(*ix),
        }
        section.rows.push(Arc::new(made));
    }
    Ok(Some(section))
}

/// The group that takes the picture's place: the picture's frame, what it carried and `members`, holding the picture's `ID` until what named it is followed.
fn group_of(doc: &Document, at: &ShapeRef, id: u32, members: Vec<Arc<Shape>>) -> Result<Shape, Problem> {
    let picture = doc.shape(at).ok_or_else(|| Problem::failed("the picture went away"))?;
    let res = Resolver::new(doc);
    let of = SheetRef::Shape(at.clone());
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    for name in FRAME.iter().chain(CARRIED.iter()) {
        if let Some(cell) = carried_cell(&res, &of, name) {
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    for section in ROWS {
        match carried_rows(&res, &of, section) {
            Ok(Some(rows)) => sheet.sections.push(Arc::new(rows)),
            Ok(None) => {}
            Err(count) => {
                let name = protect::name_of(doc, at, id);
                return Err(Problem::failed(format!(
                    "the picture {name} has {count} rows in its {section} section, and Convert to Group carries at most {MAX_ROWS} of them"
                )));
            }
        }
    }
    if picture.text.is_some() {
        sheet.sections.extend(picture.sheet.sections.iter().filter(|s| TEXT_SECTIONS.contains(&s.name.as_str())).cloned());
    }
    sheet.check_limits()?;
    Ok(Shape { kind: ShapeType::Group, sheet: Arc::new(sheet), children: ShapeList::from_vec(members), text: picture.text.clone(), ..Shape::new(id) })
}

/// How many shapes are at and below `shape`.
fn count_below(shapes: &[Arc<Shape>]) -> usize {
    let mut count = 0_usize;
    let mut stack: Vec<&Shape> = shapes.iter().map(Arc::as_ref).collect();
    while let Some(shape) = stack.pop() {
        count = count.saturating_add(1);
        stack.extend(shape.children.iter().map(Arc::as_ref));
    }
    count
}

/// Moves the shapes at the top of a read by `offset`, from the read's page into the picture's frame.
fn offset_members(members: &mut [Arc<Shape>], offset: (f64, f64)) -> Result<(), Problem> {
    for member in members {
        let member = Arc::make_mut(member);
        let sheet = Arc::make_mut(&mut member.sheet);
        for (name, by) in [("PinX", offset.0), ("PinY", offset.1)] {
            let held = sheet.cell(name).cloned().ok_or_else(|| Problem::failed("a shape of the picture has no pin"))?;
            let at = held.value.as_ref().and_then(Value::number).ok_or_else(|| Problem::failed("a shape of the picture has no pin"))?;
            let moved = crate::draw::checked(name, at + by)?;
            let mut cell = Cell::constant(Value::from_text(&crate::stencil::number_text(moved)));
            cell.unit.clone_from(&held.unit);
            sheet.set_cell(&CellAddr::direct(name), cell)?;
        }
    }
    Ok(())
}

/// The cells of the frames the groups hold, so that what reads one is worked out again.
fn frame_changes(doc: &Document, groups: &[ShapeRef]) -> Vec<(SheetRef, CellAddr)> {
    groups
        .iter()
        .filter(|at| doc.shape(at).is_some())
        .flat_map(|at| FRAME.iter().map(|name| (SheetRef::Shape(at.clone()), CellAddr::direct(name))))
        .collect()
}

/// Converts the SVG and metafile pictures among `ids` of `page` into groups. The new groups and their shapes take `ID`s above `above` and above every `ID` of the page. A
/// refusal leaves the document as it was (the caller edits a copy). `break_master` lets an instance of a master be converted, losing its link.
pub fn convert_to_group(doc: &mut Document, page: u32, ids: &[u32], above: u32, break_master: bool) -> Result<Outcome, Problem> {
    require_page(doc, page)?;
    let ids = crate::draw::scan::distinct(ids);
    if ids.is_empty() {
        return Err(Problem::bad("`ids` must name a shape at least"));
    }
    if ids.len() > MAX_PICTURES {
        return Err(Problem::bad(format!("`ids` names {} shapes, and at most {MAX_PICTURES} are converted at once", ids.len())));
    }
    let mut outcome = Outcome::default();
    let kinds = kinds_of(doc, page, &ids)?;
    let parts = parts_of(doc, page, &kinds);
    let pictures = phases::pictures_named(&kinds, break_master);
    if let Some(wanted) = phases::collect_wanted(doc, page, kinds, pictures, break_master, &mut outcome)? {
        phases::convert_pictures(doc, page, wanted, above, &mut outcome)?;
        mark_parts(doc, page, &parts)?;
    }
    Ok(outcome)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/convert_group/tests.rs"]
mod tests;
