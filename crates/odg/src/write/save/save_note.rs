//! What a save said.

use std::fmt;

use crate::DataKind;

/// Marks a sentence that a person reads: the rows of the catalogs are made from these (`cargo xtask i18n`), as from the engine's `said!`.
macro_rules! said {
    ($text:literal) => {
        $text
    };
}

/// The sentence for a count of one and the one for any other number, each whole, with `{n}` the count.
macro_rules! counted {
    ($one:literal, $other:literal) => {
        ($one, $other)
    };
}

/// What a save said. A `page` is the page's place in the file, from 0; the words count the pages from 1.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum SaveNote {
    /// The package holds a signature file and the save changed the drawing: the signature no longer matches it. The file is kept as it was.
    SignatureStale,
    /// A shape's `draw:transform` held a shear, a scale or a matrix, which the save dropped by writing the transform whole.
    ShearDropped { page: usize, shape: u32 },
    /// A connector's route in the model could not be written as a path: its path is the file's own.
    RouteNotWritten { page: usize, shape: u32 },
    /// The same for a connector the file holds no path (`svg:d`) of: there is none to keep, and another program draws its own between the ends.
    RouteNotWrittenNoPath { page: usize, shape: u32 },
    /// A connector was routed anew in a part of ODF 1.0 or 1.1 (or one that declares no version), which has no place for a connector's path (`svg:d`, `svg:viewBox`) or
    /// its skew: the save wrote the connector's ends and left those out, and one the file had is taken out, so the file's reader draws the route its own way
    /// (the connector rows are for 1.2 and later).
    RouteDroppedForVersion { page: usize, shape: u32 },
    /// A new connector draws no line, or more than one (a gap in it, two sections, a line that is not shown), which the one path of a `draw:connector` cannot say: the file has the connector's ends, its
    /// glue and its look with no path, and what it draws rides in DiaCraft's data, which DiaCraft reads and another program does not.
    PathNotWritten { page: usize, shape: u32 },
    /// `meta.xml` could not be changed (it is too large, or is not a part the writer edits): it is the file's own, with its old generator.
    MetaNotUpdated,
    /// A new shape held what a new shape of this writer cannot: the model keeps it, and the file has none of it. A copy of a shape the
    /// reader read carries attributes and child elements of the file's own that the model has no field for. The counts are of what the shape
    /// held beside what this save writes: the attributes and the elements it writes itself (the style, the layer, the ends, the geometry) and
    /// the ids it never copies are not among them.
    NewShapeUnwritten { page: usize, shape: u32, attributes: usize, elements: usize },
    /// A new shape's outline is not one the writer writes as a path: the file holds a rectangle on its frame as the native outline, and the shape's own
    /// outline as tier 2, which DiaCraft reads and another program does not.
    OutlineApproximated { page: usize, shape: u32 },
    /// **A shape of a kind the file has an element of its own for** (a callout, a dimension line, a 3-D scene, a form control) **is written as a custom shape in its place** (
    /// bullet on objects written again, item 4): its element cannot say what the drawing holds now (a text added to it, an outline drawn on it, a change of its dimension), or none is
    /// held, or it is a form control, which is never written again. The custom shape keeps what the element held in DiaCraft's data, and LibreOffice draws a plain shape in its place.
    ObjectStandIn { page: usize, shape: u32 },
    /// **A turned 3-D scene whose fit LibreOffice makes is not predicted** (a perspective scene with no `dr3d:vrp`, an extrusion with a back scale, a scene in a scene, a solid or an outline the writer
    /// cannot read) **is written with its turn in the upright box of the turned frame** (the bullet on objects written again, item 5): LibreOffice may draw it stretched.
    SceneTurnApproximate { page: usize, shape: u32 },
    /// Outlines of new shapes were written as rectangles because a file that held them all as paths could not be read back: a reader keeps at most [`Limits::max_items`](crate::limits::Limits::max_items) items, and each point of a
    /// path is a row and two cells of its model. The shapes get their real outlines in the order of the pages until the room is used, and the ones after it are written as rectangles
    /// with their outlines in DiaCraft's data; each has its [`SaveNote::OutlineApproximated`], and this one note says how many they are.
    OutlinesOverBudget { shapes: usize },
    /// **The memory a save may hold did not hold the read that tells where the file puts the parts of the groups this save wrote**, so the file has no record of their places (`member-positions`). A part
    /// that another program moves inside the box of its group is then not told from one it left alone, and DiaCraft's formula puts it back. One note for the save.
    MemberPlacesNotRecorded,
    /// A new shape's line is drawn with a master as its pattern (`LinePattern` 254): the file holds a solid line in the line's colour for programs other than
    /// DiaCraft, and the pattern rides in DiaCraft's data, which DiaCraft reads.
    LinePatternSolid { page: usize, shape: u32 },
    /// Shapes of a page whose own style carries a DiaCraft id that an earlier shape carries too, which is what a LibreOffice copy and paste, or a
    /// conversion to curves, makes: they are read from their native markup alone and hold none of DiaCraft's data.
    DuplicateIds { page: usize, shapes: Vec<u32>, count: usize },
    /// A text field of a paragraph written whole had its characters changed, so the paragraph holds them as plain text and the field's element is not in the file
    /// (item 4). `element` is the field's name in the text namespace, as the standard names it (`author-name`). **One note for each kind of
    /// field in a shape, however many of that kind changed** (a text can hold a million of them): a shape has at most as many
    /// notes as the standard has names for a field.
    FieldWritten { page: usize, shape: u32, element: &'static str },
    /// Links of a shape's text (`text:a`) are not in the file: the text round them was replaced, and the words each was on are not found in the new one. A link whose words
    /// a person took out goes with them, and is not said. One note for each shape that has any, with how many.
    TextLinksLeftOut { page: usize, shape: u32, links: usize },
    /// A group's own frame is not kept: it is not the box of its members (a size it was held to by `LockCalcWH` after a member moved out or turned, a margin, or a pin set
    /// away from the middle), and a `draw:g` has no frame of its own, so the save wrote the group as its members and the file reads the group back as their box.
    /// **One note for each such group, new or already in the file** (a group of the file that a save changed something under, whose frame the model
    /// has held to a size), in the order the page holds them. `glued` are the connectors glued to the group itself (the first [`MOST_GLUED_NAMED`](crate::write::MOST_GLUED_NAMED), in the order of their
    /// `ID`s) and `glued_total` how many there are: a connection point of the group moves to the box, and a connector's end stays where it was in the file.
    GroupFrameNotKept { page: usize, shape: u32, glued: Vec<u32>, glued_total: usize },
    /// Groups with nothing in them were left out of a flat drawing, which has no place for the frame of one. One note for a save, with how many.
    EmptyGroupsLeftOut { groups: usize },
    /// New groups of the page are one-dimensional shapes (a line or a connector that holds shapes: a block arrow, a bus). A `draw:g` has members and no ends, so another program shows what each draws, and
    /// neither its ends nor what they are glued to; DiaCraft reads both from the group's entry in its document file. One note for a page, with how many there are and how many
    /// of their ends are glued.
    LineGroups { page: usize, groups: usize, glued: usize },
    /// Connections of the page that no element of an `.odg` says (a line glued to a guide, a shape glued to a guide, a second place for one end): the file has each shape where it is, and the connection
    /// rides in DiaCraft's data, which DiaCraft reads and another program does not. One note for a page, with how many the save put there.
    GlueByData { page: usize, rows: usize },
    /// The same connections in a flat drawing, which has no place for them: the file has each shape where it is, and no connection. One note for a page, with how many.
    GlueLeftOut { page: usize, rows: usize },
    /// Comments on groups of a flat drawing whose pages moved places: a flat drawing has no place for a group's `ID`, so each was saved as a comment of its page. One note for the save.
    CommentsOnGroups { count: usize },
    /// The model holds ODF data of the document that a save from the model alone does not write yet: fill images (a package entry the definition's bytes make, which has no manifest row here),
    /// the automatic styles of the shapes' own families that no shape written takes up, and pieces of the document's containers a part made has no place for. The model keeps them; the file
    /// has none of them. **The named definitions but fill images, the layer set, the other style families and the pages' master pages are written.** `layers` counts the layers left out
    /// because their kept markup uses a prefix that nothing binds.
    /// The model keeps what is not written, and a save says it and never leaves it out without a word.
    DocumentDataUnwritten { definitions: usize, layers: usize, styles: usize, containers: usize },
    /// A new object frame (a chart, a table, an embedded file) has a text with words. A frame round an object has no place for them, so another program does not show them; DiaCraft reads them from its
    /// own data in the file.
    ObjectWords { page: usize, shape: u32 },
    /// A field of a shape's text that the `.odg` has no element for the reader would read back as a field (a page name, a shape data field, a field that shows a cell's value, a date or time
    /// the document calculates): the save wrote **the characters it shows now, as plain text**. The field itself rides in DiaCraft's extension, which DiaCraft
    /// reads and another program does not. One note for each shape that has any, with how many.
    FieldAsText { page: usize, shape: u32, fields: usize },
    /// The save wrote the words of shapes with a format that no attribute says, so another program shows them without it (a cell whose formula has no value, a size of its own for the letters of complex scripts): DiaCraft
    /// reads the format from its own data in the file. One note for a save, with the first such shape and how many there are.
    TextShownPlain { page: usize, shape: u32, shapes: usize },
    /// A shape's text is past what DiaCraft's data in the file holds, so none of it rides there: the file has it **with the look of each run**, a formula of its rows as the value it works out to
    /// and a field as the characters it shows. One note for each such shape.
    LongText { page: usize, shape: u32 },
    /// Elements round the runs of a shape's text that the file held (a link, a span with an attribute of its own) were **not written**: each crosses another element of its
    /// paragraph (a file's elements nest), or is nested deeper than the files DiaCraft reads allow, or is in a paragraph with more runs than is matched. Their characters are written, with the
    /// runs' formatting, and the elements are in the model only. One note for each shape that has any, with how many.
    TextElementsNotWritten { page: usize, shape: u32, elements: usize },
    /// Elements of the text of a shape that the file held (a link, a field, a span or paragraph with an attribute of its own, a mark) use a namespace prefix that nothing binds where they are
    /// written, so the model writer **could not write them as they were**: an element that is a run of the text is left out, and one that is a paragraph, a span, a list or
    /// a field is written without its attributes. The characters are written all the same, and the elements are in the model only. One note for each shape that has any, with how many.
    /// (A prefix an element above declared on its own start tag is declared again on each element that uses it when the file is read, so this is for a prefix nothing binds: one
    /// the file itself left unbound, or one the drawing holds without its declaration.)
    TextMarkupUnbound { page: usize, shape: u32, elements: usize },
    /// The properties of an automatic text or paragraph style of the file held attributes that no cell reads and that the model writer **could not write**: a name that is no
    /// qualified name, a value XML cannot hold, a prefix nothing binds, or one the writer has for another namespace. The rest of what such a style kept is written, each attribute where it was.
    /// One note for the save, with how many.
    StyleAttributesNotWritten { attributes: usize },
    /// The drawing holds data of the VSDX format that an `.odg` has no place for, and the file carries it: on the shapes' own styles, in DiaCraft's document
    /// file and in the entries of its own folder. `classes` are the kinds of it, in plain words; `document_level` says that some of it is in the document file and the folder, which a program that
    /// edits the drawing may keep or drop **whole** (the manifest's row of the folder keeps it through a LibreOffice save, but what is kept is judged against the drawing it now sits in, and an item
    /// that no longer matches is dropped); `macros` and `objects` say that a macro project or embedded objects ride as bytes.
    Carried { classes: Vec<&'static str>, document_level: bool, macros: bool, objects: bool },
    /// The caller chose to leave out the macro project of the other format ([`WriteOptions::drop_macros`](crate::write::WriteOptions::drop_macros)): the number of its parts that were left out of the file.
    MacroProjectLeftOut { parts: usize },
    /// A flat drawing has no place for data of these kinds, which the drawing holds and the file does not (gives DiaCraft's own data one element). The save is written all the
    /// same, and each save says so while the drawing holds them. One note for the save, in the order of [`DataKind::ALL`].
    NotInAFlatFile(Vec<DataKind>),
}

impl SaveNote {
    /// A word for a harness to compare.
    pub fn class(&self) -> &'static str {
        match self {
            SaveNote::SignatureStale => "signature_stale",
            SaveNote::ShearDropped { .. } => "shear_dropped",
            SaveNote::RouteNotWritten { .. } | SaveNote::RouteNotWrittenNoPath { .. } => "route_not_written",
            SaveNote::RouteDroppedForVersion { .. } => "route_dropped_for_version",
            SaveNote::PathNotWritten { .. } => "path_not_written",
            SaveNote::MetaNotUpdated => "meta_not_updated",
            SaveNote::NewShapeUnwritten { .. } => "new_shape_unwritten",
            SaveNote::OutlineApproximated { .. } => "outline_approximated",
            SaveNote::ObjectStandIn { .. } => "object_stand_in",
            SaveNote::SceneTurnApproximate { .. } => "scene_turn_approximate",
            SaveNote::OutlinesOverBudget { .. } => "outlines_over_budget",
            SaveNote::MemberPlacesNotRecorded => "member_places_not_recorded",
            SaveNote::LinePatternSolid { .. } => "line_pattern_solid",
            SaveNote::DuplicateIds { .. } => "duplicate_ids",
            SaveNote::FieldWritten { .. } => "field_written",
            SaveNote::TextLinksLeftOut { .. } => "text_links_left_out",
            SaveNote::GroupFrameNotKept { .. } => "group_frame_not_kept",
            SaveNote::EmptyGroupsLeftOut { .. } => "empty_groups_left_out",
            SaveNote::LineGroups { .. } => "line_groups",
            SaveNote::GlueByData { .. } => "glue_by_data",
            SaveNote::GlueLeftOut { .. } => "glue_left_out",
            SaveNote::CommentsOnGroups { .. } => "comments_on_groups",
            SaveNote::DocumentDataUnwritten { .. } => "document_data_unwritten",
            SaveNote::ObjectWords { .. } => "object_words",
            SaveNote::FieldAsText { .. } => "field_as_text",
            SaveNote::TextShownPlain { .. } => "text_shown_plain",
            SaveNote::LongText { .. } => "long_text",
            SaveNote::TextElementsNotWritten { .. } => "text_elements_not_written",
            SaveNote::TextMarkupUnbound { .. } => "text_markup_unbound",
            SaveNote::StyleAttributesNotWritten { .. } => "style_attributes_not_written",
            SaveNote::Carried { .. } => "carried",
            SaveNote::MacroProjectLeftOut { .. } => "macro_project_left_out",
            SaveNote::NotInAFlatFile(_) => "not_in_a_flat_file",
        }
    }
}

impl SaveNote {
    /// The page the note names, when it names one. The match names every note, so that a new note says whether it has a page.
    fn page_mut(&mut self) -> Option<&mut usize> {
        match self {
            SaveNote::ShearDropped { page, .. }
            | SaveNote::RouteNotWritten { page, .. }
            | SaveNote::RouteNotWrittenNoPath { page, .. }
            | SaveNote::RouteDroppedForVersion { page, .. }
            | SaveNote::PathNotWritten { page, .. }
            | SaveNote::ObjectWords { page, .. }
            | SaveNote::DuplicateIds { page, .. }
            | SaveNote::NewShapeUnwritten { page, .. }
            | SaveNote::LineGroups { page, .. }
            | SaveNote::GlueByData { page, .. }
            | SaveNote::GlueLeftOut { page, .. }
            | SaveNote::GroupFrameNotKept { page, .. }
            | SaveNote::OutlineApproximated { page, .. }
            | SaveNote::ObjectStandIn { page, .. }
            | SaveNote::SceneTurnApproximate { page, .. }
            | SaveNote::LinePatternSolid { page, .. }
            | SaveNote::FieldWritten { page, .. }
            | SaveNote::TextShownPlain { page, .. }
            | SaveNote::TextLinksLeftOut { page, .. }
            | SaveNote::TextElementsNotWritten { page, .. }
            | SaveNote::TextMarkupUnbound { page, .. }
            | SaveNote::FieldAsText { page, .. }
            | SaveNote::LongText { page, .. } => Some(page),
            SaveNote::SignatureStale
            | SaveNote::MetaNotUpdated
            | SaveNote::DocumentDataUnwritten { .. }
            | SaveNote::Carried { .. }
            | SaveNote::OutlinesOverBudget { .. }
            | SaveNote::EmptyGroupsLeftOut { .. }
            | SaveNote::MemberPlacesNotRecorded
            | SaveNote::MacroProjectLeftOut { .. }
            | SaveNote::StyleAttributesNotWritten { .. }
            | SaveNote::NotInAFlatFile(_)
            | SaveNote::CommentsOnGroups { .. } => None,
        }
    }
}

impl fmt::Display for SaveNote {
    /// Words and numbers, never a name from the file.
    #[expect(clippy::too_many_lines, reason = "message table: one arm per message")]
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        // A person counts the pages from 1, as the engine's own notes of the same save do.
        let mut counted = self.clone();
        if let Some(page) = counted.page_mut() {
            *page = page.saturating_add(1);
        }
        match &counted {
            SaveNote::SignatureStale => write!(f, "the drawing is signed and was changed, so the signature no longer matches it"),
            SaveNote::ShearDropped { page, shape } => {
                write!(f, "shape {shape} on page {page} was sheared or scaled by its transform, which the save wrote without")
            }
            SaveNote::RouteNotWritten { page, shape } => {
                write!(f, "the route of connector {shape} on page {page} could not be written, and the file's own is kept")
            }
            SaveNote::RouteNotWrittenNoPath { page, shape } => write!(
                f,
                "the route of connector {shape} on page {page} could not be written: the file holds no path for it, so another program draws its own between the ends"
            ),
            SaveNote::RouteDroppedForVersion { page, shape } => write!(
                f,
                "the route of connector {shape} on page {page} was not saved: this file is of an early version of the format, which holds the two ends alone"
            ),
            SaveNote::PathNotWritten { page, shape } => write!(
                f,
                "connector {shape} on page {page} does not draw one line, so the file has no path for it: other programs draw a line of their own between its ends, and DiaCraft reads what it draws from the data kept with it"
            ),
            SaveNote::ObjectWords { page, shape } => write!(
                f,
                "the words on the embedded object of shape {shape} on page {page} are not shown by other programs, which have no place for them; DiaCraft reads them from its own data in the file"
            ),
            SaveNote::MetaNotUpdated => write!(f, "the file's title, author and dates could not be changed, and stay as they were"),
            SaveNote::DocumentDataUnwritten { definitions, layers, styles, containers } => {
                unwritten_data(f, [*definitions, *layers, *styles, *containers])
            }
            SaveNote::DuplicateIds { page, shapes, count } => duplicate_ids(f, *page, shapes, *count),
            SaveNote::NewShapeUnwritten { page, shape, .. } => {
                write!(f, "shape {shape} on page {page} had settings of another program that this file does not hold. The drawing keeps them")
            }
            SaveNote::LineGroups { page, groups, glued } => line_groups(f, *page, *groups, *glued),
            SaveNote::GlueByData { page, rows } => no_place_for_glue(
                f,
                (*page, *rows),
                said!("an OpenDocument drawing: other programs show each shape where it is and do not hold it there, and DiaCraft reads what holds it from its own data in the file"),
            ),
            SaveNote::GlueLeftOut { page, rows } => no_place_for_glue(
                f,
                (*page, *rows),
                said!("a flat drawing (.fodg): each shape is where it was, and nothing holds it there when the file is opened again (save the drawing as .odg to keep what holds it)"),
            ),
            SaveNote::GroupFrameNotKept { page, shape, glued, glued_total } => frame_not_kept(f, (*page, *shape), glued, *glued_total),
            SaveNote::CommentsOnGroups { count } => comments_on_groups(f, *count),
            SaveNote::NotInAFlatFile(kinds) => not_in_a_flat_file(f, kinds),
            SaveNote::Carried { classes, document_level, macros, objects } => carried(f, classes, *document_level, *macros || *objects),
            SaveNote::OutlineApproximated { page, shape } => write!(
                f,
                "new shape {shape} on page {page} has an outline that is written as a rectangle for programs other than DiaCraft, which reads the outline itself from the data kept with it"
            ),
            SaveNote::ObjectStandIn { page, shape } => write!(
                f,
                "shape {shape} on page {page} is written as a custom shape in place of its own element (a callout, a dimension line, a 3-D scene or a form control): LibreOffice draws a plain shape in its place, and DiaCraft reads what the element held from the data kept with it"
            ),
            SaveNote::SceneTurnApproximate { page, shape } => {
                write!(f, "shape {shape} on page {page}: LibreOffice may draw this turned 3-D scene stretched (its box could not be worked out)")
            }
            SaveNote::OutlinesOverBudget { shapes } => f.write_str(&of_count(
                counted!(
                    "{n} outline is written as a rectangle for programs other than DiaCraft, which keeps its own outlines: with every outline as a path, the file takes more memory than DiaCraft gives to a save or to an open",
                    "{n} outlines are written as rectangles for programs other than DiaCraft, which keeps its own outlines: with every outline as a path, the file takes more memory than DiaCraft gives to a save or to an open"
                ),
                *shapes,
            )),
            SaveNote::EmptyGroupsLeftOut { groups: 1 } => write!(f, "1 empty group was left out: a flat file cannot hold it"),
            SaveNote::EmptyGroupsLeftOut { groups } => write!(f, "{groups} empty groups were left out: a flat file cannot hold them"),
            SaveNote::MemberPlacesNotRecorded => write!(
                f,
                "the places of the parts of grouped shapes were not recorded, because checking them takes more memory than a save may hold: the drawing is saved whole, but if another program moves a part inside its group, DiaCraft may put the part back"
            ),
            SaveNote::LinePatternSolid { page, shape } => write!(
                f,
                "new shape {shape} on page {page} has a line drawn with a pattern from a stencil: other programs show it as a solid line, and DiaCraft reads the pattern from the data kept with it"
            ),
            SaveNote::FieldWritten { page, shape, .. } => {
                write!(f, "a field in shape {shape} on page {page} shows other words now, so it was saved as plain text")
            }
            SaveNote::TextLinksLeftOut { page, shape, links } => on_shape(
                f,
                counted!(
                    "{n} link of the text of shape {shape} on page {page} is not in the file: the text round it was replaced, and the save did not find the words it was on in the new text",
                    "{n} links of the text of shape {shape} on page {page} are not in the file: the text round them was replaced, and the save did not find the words they were on in the new text"
                ),
                *links,
                (*page, *shape),
            ),
            SaveNote::MacroProjectLeftOut { parts } => f.write_str(&of_count(
                counted!(
                    "the macro project of the other format was left out of the file at your choice: {n} part was not written",
                    "the macro project of the other format was left out of the file at your choice: {n} parts were not written"
                ),
                *parts,
            )),
            SaveNote::TextElementsNotWritten { page, shape, elements } => on_shape(
                f,
                counted!(
                    "{n} link or mark in the text of shape {shape} on page {page} was not saved. The words were saved",
                    "{n} links or marks in the text of shape {shape} on page {page} were not saved. The words were saved"
                ),
                *elements,
                (*page, *shape),
            ),
            SaveNote::TextMarkupUnbound { page, shape, elements } => on_shape(
                f,
                counted!(
                    "{n} link or mark in the text of shape {shape} on page {page}, made by another program, was not saved. The words were saved",
                    "{n} links or marks in the text of shape {shape} on page {page}, made by another program, were not saved. The words were saved"
                ),
                *elements,
                (*page, *shape),
            ),
            SaveNote::StyleAttributesNotWritten { attributes } => f.write_str(&of_count(
                counted!(
                    "{n} setting of the text styles, made by another program, was not saved",
                    "{n} settings of the text styles, made by another program, were not saved"
                ),
                *attributes,
            )),
            SaveNote::TextShownPlain { page, shape, shapes } => on_shape(
                f,
                counted!(
                    "the words of {n} shape have a format that an .odg cannot say, such as a size whose formula has no value: other programs show the words without it, and DiaCraft keeps it in its own data in the file (it is shape {shape} on page {page})",
                    "the words of {n} shapes have a format that an .odg cannot say, such as a size whose formula has no value: other programs show the words without it, and DiaCraft keeps it in its own data in the file (the first is shape {shape} on page {page})"
                ),
                *shapes,
                (*page, *shape),
            ),
            SaveNote::LongText { page, shape } => write!(
                f,
                "the text of shape {shape} on page {page} is longer than DiaCraft's data in the file holds, so the file has it with its look, without its formulas and with its fields as text"
            ),
            SaveNote::FieldAsText { page, shape, fields } => on_shape(
                f,
                counted!(
                    "{n} field of shape {shape} on page {page} is plain text for other programs. DiaCraft still reads it as a field",
                    "{n} fields of shape {shape} on page {page} are plain text for other programs. DiaCraft still reads them as fields"
                ),
                *fields,
                (*page, *shape),
            ),
        }
    }
}

/// The sentence of `pair` for a count of `n`: the first for 1 and the second for any other number, with `n` where `{n}` stands.
fn of_count((one, other): (&str, &str), n: usize) -> String {
    let said = if n == 1 { one } else { other };
    said.replace("{n}", &n.to_string())
}

/// [`of_count`] of a note about a shape on a page.
fn on_shape(f: &mut fmt::Formatter<'_>, pair: (&str, &str), n: usize, (page, shape): (usize, u32)) -> fmt::Result {
    f.write_str(&of_count(pair, n).replace("{shape}", &shape.to_string()).replace("{page}", &page.to_string()))
}

/// What the file the drawing came from held that this file does not, each kind with its count.
fn unwritten_data(f: &mut fmt::Formatter<'_>, [definitions, layers, styles, containers]: [usize; 4]) -> fmt::Result {
    let held: Vec<String> = [
        (definitions, counted!("{n} named definition", "{n} named definitions")),
        (layers, counted!("{n} layer", "{n} layers")),
        (styles, counted!("{n} style of another kind", "{n} styles of other kinds")),
        (containers, counted!("{n} piece of container data", "{n} pieces of container data")),
    ]
    .into_iter()
    .filter(|(n, _)| *n > 0)
    .map(|(n, pair)| of_count(pair, n))
    .collect();
    write!(f, said!("the file it came from held {held} that this file does not hold. The drawing keeps them"), held = held.join(", "))
}

/// The shapes read without DiaCraft's data because an earlier one has their id.
fn duplicate_ids(f: &mut fmt::Formatter<'_>, page: usize, shapes: &[u32], count: usize) -> fmt::Result {
    let named: Vec<String> = shapes.iter().map(u32::to_string).collect();
    let more = count.saturating_sub(shapes.len());
    let several = said!(
        "{n} shapes on page {page} (shapes {names} and {more} more) hold a DiaCraft id that an earlier shape holds, as a copy made by another program does, and are read without DiaCraft's data"
    );
    let pair = if more > 0 {
        (several, several)
    } else {
        counted!(
            "{n} shape on page {page} (shape {names}) holds a DiaCraft id that an earlier shape holds, as a copy made by another program does, and is read without DiaCraft's data",
            "{n} shapes on page {page} (shapes {names}) hold a DiaCraft id that an earlier shape holds, as a copy made by another program does, and are read without DiaCraft's data"
        )
    };
    let said = of_count(pair, count).replace("{page}", &page.to_string()).replace("{more}", &more.to_string());
    f.write_str(&said.replace("{names}", &named.join(", ")))
}

/// The lines and connectors that the file has as groups.
fn line_groups(f: &mut fmt::Formatter<'_>, page: usize, groups: usize, glued: usize) -> fmt::Result {
    let pair = counted!(
        "{n} line or connector of page {page} holds shapes of its own, so the file has it as a group: other programs show what it draws and not its two ends",
        "{n} lines or connectors of page {page} hold shapes of their own, so the file has each as a group: other programs show what they draw and not their two ends"
    );
    f.write_str(&of_count(pair, groups).replace("{page}", &page.to_string()))?;
    if glued > 0 {
        let pair = counted!(
            "{n} end is joined to a shape, which other programs do not show either",
            "{n} ends are joined to shapes, which other programs do not show either"
        );
        write!(f, "; {}", of_count(pair, glued))?;
    }
    write!(f, "; {}", said!("DiaCraft reads them from its own data in the file"))
}

/// The connections of a page that a drawing of this form has no element for, with what `form` says of it.
fn no_place_for_glue(f: &mut fmt::Formatter<'_>, (page, rows): (usize, usize), form: &str) -> fmt::Result {
    let pair = counted!(
        // i18n: {why} is a whole clause with a colon of its own, such as "a flat drawing (.fodg): each shape is where it was, ...": put no word after it.
        "{n} connection of page {page} (a shape or an end held by a guide, or an end glued in a second place) has no place in {why}",
        "{n} connections of page {page} (a shape or an end held by a guide, or an end glued in a second place) have no place in {why}"
    );
    f.write_str(&of_count(pair, rows).replace("{page}", &page.to_string()).replace("{why}", form))
}

/// The data a flat drawing has no place for, which the file does not hold.
fn not_in_a_flat_file(f: &mut fmt::Formatter<'_>, kinds: &[DataKind]) -> fmt::Result {
    let named: Vec<&str> = kinds.iter().map(|kind| kind.words()).collect();
    let listed = match named.split_last() {
        Some((last, rest)) if !rest.is_empty() => format!("{} and {last}", rest.join(", ")),
        _ => named.concat(),
    };
    write!(f, said!("{listed} were not saved: a flat .fodg file has no place for them"), listed = listed)
}

/// The comments on groups that were written as comments of their pages.
fn comments_on_groups(f: &mut fmt::Formatter<'_>, count: usize) -> fmt::Result {
    let pair = counted!(
        "{n} comment on a group was saved as a comment of its page, because a flat file cannot name the group",
        "{n} comments on groups were saved as comments of their pages, because a flat file cannot name the groups"
    );
    f.write_str(&of_count(pair, count))
}

/// The group whose frame the file reads back as the box of its members, with the connectors glued to it.
fn frame_not_kept(f: &mut fmt::Formatter<'_>, (page, shape): (usize, u32), glued: &[u32], glued_total: usize) -> fmt::Result {
    write!(
        f,
        said!(
            "the frame of group {shape} on page {page} is not kept: it is not the box of the group's members (a size it was held to, a margin, or a pin set away from the middle), and a drawing file has no place for a group's frame, so the file holds the group as its members and reads it back as their box"
        ),
        shape = shape,
        page = page
    )?;
    if glued_total > 0 {
        let names: String = glued.iter().map(u32::to_string).collect::<Vec<_>>().join(", ");
        let more = glued_total.saturating_sub(glued.len());
        let said = if more > 0 {
            said!(
                "the connectors glued to the group itself ({names} and {more} more) keep their ends where they were in the file, and the group's connection points are on the box"
            )
        } else if glued_total == 1 {
            said!(
                "the connector glued to the group itself ({names}) keeps its end where it was in the file, and the group's connection points are on the box"
            )
        } else {
            said!(
                "the connectors glued to the group itself ({names}) keep their ends where they were in the file, and the group's connection points are on the box"
            )
        };
        write!(f, "; {}", said.replace("{more}", &more.to_string()).replace("{names}", &names))?;
    }
    Ok(())
}

/// The kinds of data of the other format that ride in the file; `bytes` says that a macro project or embedded objects are among them.
fn carried(f: &mut fmt::Formatter<'_>, classes: &[&'static str], document_level: bool, bytes: bool) -> fmt::Result {
    write!(
        f,
        said!("this drawing has data an OpenDocument drawing has no place for ({classes}): DiaCraft keeps it inside the file and reads it back"),
        classes = classes.join(", ")
    )?;
    // What a LibreOffice save does with it was measured (26.8.2.2): it kept the data on shapes, and DiaCraft's folder and document file byte for
    // byte in 129 of 145 null saves, because the manifest lists the folder with a media type; another program may keep it or not. What that program changes wins where DiaCraft can tell.
    write!(
        f,
        "; {}",
        said!(
            "another program that saves the file may keep this data or leave it out, and what that program changes in the drawing wins where DiaCraft can tell"
        )
    )?;
    if document_level {
        write!(f, " ({})", said!("DiaCraft reads each piece of its own folder of document data back only while it still matches the drawing"))?;
    }
    if bytes {
        write!(f, "; {}", said!("the macro project and the embedded objects are kept as bytes and are never run or opened"))?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/save/save_note/tests.rs"]
mod tests;
