//! What a save cost ([`WriteWork`]), counted and charged against its caps, with the state that one writing of a save hands to the next.

mod start;

use std::collections::{BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_container::Work;

use super::{beside::TheEdit, made_file::Formats, thin_read::OldFile, written::Written};
use crate::write::caller_answers::RouteEnds;
use crate::write::{GroupFigures, GroupGlues, HiddenText, LeftSections, OfCopies, StyleLooks, TextFaces, WriteError, elements, model, splice};
use crate::{ReadWork, ShownEffects, index::ReadCost, limits::Limits};

/// What a save cost, in the units each loop walks. Every field only grows; [`WriteWork::default`] is all zeros but the two caps, which a save
/// sets from its [`Limits`] when it starts.
#[derive(Clone, Debug)]
pub struct WriteWork {
    /// The package: the archive's directory, bytes inflated, bytes of the tag scans' events, and the extra-field records walked.
    pub package: Work,
    /// What reading the original again cost: the baseline.
    pub baseline_read: ReadWork,
    /// The reads of the file saved into, each started: one for the save, however often it writes (a save from the model alone splices into a package it makes, which it reads once more).
    pub old_reads: u64,
    /// Shapes built while that file was read, over all those reads, members of groups included ([`ReadWork::shapes_built`]).
    pub shapes_from_the_file: u64,
    /// The reads of a file the save made, whole and started, whatever asks for one: the checks of the bytes made, the numbers of the shapes, the positions of group members, the formatting of the
    /// words and the items of the outlines.
    pub whole_reads_made: u64,
    /// Shapes built in those reads.
    pub shapes_from_made: u64,
    /// The items that the last of them took that read the file of the write under way to its end; none where none has.
    pub(crate) items_of_made: Option<u64>,
    /// Whether a style of the drawing holds a `Tabs` section, asked once for a save.
    pub(crate) tab_styles: Option<bool>,
    /// Bytes of parts scanned for the elements a change reaches.
    pub scan_bytes: u64,
    /// Elements those scans walked.
    pub elements_walked: u64,
    /// Bytes of start tags looked at for their attributes.
    pub attribute_bytes: u64,
    /// Bytes of the parts a save made that were read through for a start tag that names an attribute twice or declares a prefix twice: counted apart from the
    /// scans, and held to [`Limits::max_write_bytes`] on their own.
    pub checked_name_bytes: u64,
    /// Bytes copied: of the parts the splice wrote between its edits, and of the entries copied or replaced.
    pub bytes_copied: u64,
    /// Bytes of text the edits wrote.
    pub bytes_written: u64,
    /// Bytes the save held to write the annotations of the comments, as it charged them before it made any: never fewer than the annotations come to.
    pub comment_bytes_held: u64,
    /// Edits made to parts.
    pub edits: u64,
    /// Attributes written, added or taken out.
    pub attributes_written: u64,
    /// Shapes compared with the baseline's.
    pub shapes_compared: u64,
    /// Cells compared with the baseline's.
    pub cells_compared: u64,
    /// Shapes whose shadow was worked out as the file and as the drawing have it, since what gives them one changed (their page, their master, their style sheet): none for a save that changed none
    /// of these, and else each shape once.
    pub shadows_compared: u64,
    /// Items the tier 2 that styles carry cost the save, over all of it: a decode of a style takes the items its attributes stand for, and each shape whose edit
    /// uses what a style carries is charged what that decode took. Charged against [`Limits::max_items`], the budget one read of the drawing has, so
    /// that the decodes of a save with many styles share one budget and do not each have a whole one.
    pub tier2_items: u64,
    /// Decodes of the tier 2 that a style carries that the save made: a style that many shapes name is decoded once, and the shapes that name it take a copy.
    pub tier2_decodes: u64,
    /// Steps along the chain of namespace declarations a prefix was looked up in.
    pub scope_steps: u64,
    /// Shapes and elements the plan of `draw:z-index` and of the order walked.
    pub order_steps: u64,
    /// What a retext did with zero-width elements and fields: the bytes of a paragraph it took out that it looked at for a tag, the elements it listed, carried
    /// over to where the new text has them, and put in, and the characters its block comparisons walked.
    pub zero_steps: u64,
    /// Looks in the sets and maps of names the manifest's rows are chosen by: each entry of the package is looked up in the rows the manifest
    /// has, the entries a save drops, and the names already queued, once each.
    pub manifest_probes: u64,
    /// The comparisons of names those looks made: the units they walked, which is about one a look for a set that is looked up and a pass over
    /// the set for each look for one that is searched (the calls are not the cost).
    pub manifest_compares: u64,
    /// The entries of the model compared to tell whether the image a frame keeps behind its picture is the PNG replacement of one: one for
    /// each look, since the entry its link names is found in the index of the names the save holds and not by a walk of the entries.
    pub replacement_compares: u64,
    /// Looks in the prefixes in force on `meta.xml`'s elements, and among those that name the meta namespace when the generator's prefix is chosen.
    pub meta_probes: u64,
    /// The comparisons of prefixes those looks made.
    pub meta_compares: u64,
    /// What the save estimated it would hold at its peak, or a check of the file it makes where that is more, in bytes, before it read the file again and again once the read's cost was known (the
    /// larger): the figure the gate compares with [`Limits::max_write_memory`].
    pub estimated_memory: u64,
    /// The most bytes the save is taken to have held at once: that estimate, or what a read of the file it made took beside what the save still held, or a check of that file takes, where one of them is
    /// more. The memory of the process is no more than this and what it held before the save.
    pub most_held: u64,
    /// The work of drawing the markers of the line ends a save wrote or checked: the pairs of edges tried when pieces of a mark are united, and the edges walked
    /// by each winding count that tells which part of an edge is the union's (`marker_art.rs`). A marker is drawn once to write it and once to check it.
    pub marker_art_steps: u64,
    /// The pages a save found, matched, moved, planned and wrote: each page of the model and of the index once for the matching, and each page the save adds, takes
    /// away or moves for its own work. Charged to [`Limits::max_write_steps`] with the other steps.
    pub page_steps: u64,
    /// The names of master pages looked at and the numbers tried when a copy of a master page is named: the units that choice walks (it was a walk
    /// from `_2` for each split; it is the names in use once and a cursor that only moves on).
    pub master_name_tries: u64,
    /// What the walk of the caller's model counted: shapes, cells and text parts, each once ([`crate::figures`]).
    pub model_walk_steps: u64,
    /// The shapes of the caller's model, members included (the same walk): what a read of the file made charges the walk that maps the links to the style sheets.
    pub model_shapes: u64,
    /// Bytes the caller's model has grown by since the read that made it, by that walk against the read's: charged to the memory a save holds
    /// before the file is read again.
    pub grown_bytes: u64,
    /// Bytes of start tags the check of the bytes made looked at: those the save wrote attributes on.
    pub checked_tag_bytes: u64,
    /// Attributes those tags hold, each looked at once.
    pub checked_attributes: u64,
    /// Paragraphs the save wrote that the check of the bytes made read back, and shapes whose geometry element it read back.
    pub checked_paragraphs: u64,
    pub checked_outlines: u64,
    /// Paragraphs the save put in whose paragraph style the check of the bytes made looked for (each is one of `checked_paragraphs` too).
    pub checked_inserted: u64,
    /// Members of new groups the save gathered into their groups' elements: each is looked at once to be listed under its group and once in each of the two passes that
    /// assemble the elements, so a save of `m` members counts `3m` (a scan of every new shape for each new group would be quadratic).
    pub group_members: u64,
    /// New shapes the pass that finds what each new group's members take up looked at: one each, from the last to the first, whatever the groups hold, so a
    /// save of `n` new shapes of which any is a member of a group counts `n`, and one with no member of a group counts none.
    pub group_boxes: u64,
    /// Paragraphs the check of the bytes made read again for the zero-width elements put in them.
    pub checked_zero: u64,
    /// Bytes of a paragraph's content the retext tokenized (the paragraph it edits, and a neighbour it takes the styles of its runs from, each once: charged to
    /// [`WriteWork::scan_bytes`] too, before the tokens are made).
    pub tokenized_bytes: u64,
    /// Bytes of the package the check of the bytes made read again through the reader, to count the paragraphs of the shapes that had one put in, taken out or
    /// made a list's (charged to [`WriteWork::scan_bytes`] too).
    pub read_back_bytes: u64,
    /// The memory a save may hold (`Limits::max_write_memory`), and what is left of it after the estimate the gate made before the read: the lists a retext makes
    /// of the paragraphs of the two texts and of its plan are charged against it, before they are made ([`text_edit`](crate::write::paragraphs::text::text_edit)).
    pub memory_cap: u64,
    pub memory_room: u64,
    /// The most steps ([`WriteWork::steps_used`]) and bytes of start tags the save may take, as its limits say ([`Limits::max_write_steps`],
    /// [`Limits::max_write_bytes`]): the loops that walk a chain of namespace declarations or a start tag hold them from inside, as they walk.
    pub step_cap: u64,
    pub byte_cap: u64,
    /// What the file's own markup gives each style sheet of the baseline (the name it holds it by, and the sheet before the document file was put over it): what the
    /// writer names a style by and judges a change of a style sheet against (`newstyles.rs`). Empty for a model no read made.
    pub(crate) file_styles: Vec<crate::ext::docfile::NativeStyle>,
    /// The parts of the file that use DiaCraft's prefix where nothing declares it ([`crate::ReadReport`]).
    pub(crate) undeclared: Vec<String>,
    /// The file's generator is of an older program ([`crate::ReadReport`]): an edited save says in the default graphic style that words stay on one line ([`older_lines`](crate::write::bookkeeping::older_lines)).
    pub(crate) of_older_program: bool,
    /// The default graphic style must state black when an edited save replaces the generator.
    pub(crate) fixed_unstated_letters: bool,
    /// The file's generator writes a bare `draw:angle` in tenths of a degree ([`crate::ReadReport`]): an edited save gives the definitions' bare angles their unit ([`angle_units`](crate::write::bookkeeping::angle_units)).
    pub(crate) generator_writes_tenths: bool,
    /// The `Layer` section each page of the file reads from the file's own markup (the layer set of the page, else the document's), before DiaCraft's document file puts
    /// its rows over it, by the page's place in the file; and the section a page the save adds reads (the document's set). A new shape's `draw:layer` is resolved by the
    /// reader against these and not against the model's rows ([`layers`](elements::layers)).
    pub(crate) file_layers: Vec<Option<std::sync::Arc<diacraft_doc::Section>>>,
    pub(crate) new_page_layers: Option<std::sync::Arc<diacraft_doc::Section>>,
    /// What the trees the reader reads may still grow by: the lesser of [`Limits::max_read_xml_nodes`] and `container.xml.max_nodes` (what the reader caps a tree at) less what the read of the file counted ([`ReadCost::tree_nodes`], which
    /// is at least the items of either tree). What a save adds to a part that is more than a few items (a style copied whole) is charged against it
    /// before it is made, so that a save never writes a file the reader refuses ([`WriteWork::charge_tree_items`]).
    pub(crate) tree_room: u64,
    /// The items (elements, attributes, texts) the styles this save copied add to their part, net of those given back when a copy turned out to change nothing.
    pub copied_items: u64,
    /// The bytes of the styles this save copied, and of the keys it holds to find them again: each is charged to [`WriteWork::bytes_copied`] too, before the copy is put in.
    pub style_copy_bytes: u64,
    pub style_key_bytes: u64,
    /// The most bytes of memory a save held at once for the trees of DiaCraft's document file, each taken from the room of [`WriteWork::memory_room`] **before** the tree was
    /// made, from the figures of the models: the masters' trees, and the sheets of the entries.
    pub docfile_held: u64,
    /// The trees of masters the save made for the document file. A save refused for its memory before the first tree is made counts none.
    pub docfile_trees: u64,
    /// The items (elements, attributes and text nodes) of the tree of the document file the save wrote, which the memory held for it is never below.
    pub docfile_items: u64,
    /// The model writer asks the splice to leave `meta.xml`'s generator as the package it made holds it, because the content is as it was read (`WriteOptions::content_unchanged`):
    /// an edited save writes DiaCraft's generator otherwise. Set and cleared by the model writer; false for every save into a file.
    pub(crate) keep_meta: bool,
    /// The save is the model writer's (`write_with` with no original): every shape is new, and a new shape **writes the markup of the file it was read from** that it keeps in its `odf`
    /// slot. Set and cleared by the model writer; false for every save into a file, which says what a new shape held that it did not write instead.
    pub(crate) model_path: bool,
    /// The fingerprint of the formatting of the text the model writer's first pass wrote for each new shape that carries its text in DiaCraft's data, as a read of the file that pass made gives
    /// it, by the page's place in the model and the shape's `ID`: the second pass stamps `diacraft:fp-format` with them. Empty in the first pass.
    pub(crate) formats: Formats,
    /// The same for that second pass, from the read that the checks of the first had made ([`MadeFile::leave_formats`](super::made_file::MadeFile::leave_formats)).
    pub(crate) formats_read: Option<Formats>,
    /// What the style sheets say of the words of the shapes on them, for a new shape and for one of the file that names other style sheets.
    pub(crate) words_above: crate::read::styling::words::AboveInBoth,
    /// What a reader makes of the dash that a new element is written with.
    pub(crate) dash_back: crate::write::styling::dash_back::DashBack,
    /// The markers of DiaCraft's own that the file holds in an older box, noted as its parts are scanned.
    pub(crate) older_boxes: crate::write::styling::older_boxes::OlderBoxes,
    /// What a reader leaves out of a shape though the shape shows it.
    pub(crate) left_out: crate::write::styling::left_out::LeftOut,
    /// How many new shapes carried their text in DiaCraft's data: the model writer makes its second pass only when there are some.
    pub(crate) carried_texts: u64,
    /// Those of them whose fingerprint a second pass would write, by the `ID`s of the page and of the shape.
    pub(crate) texts_unstamped: BTreeSet<(u32, u32)>,
    /// A save into a file wrote the words of a shape whose text's formatting rides in DiaCraft's data and had no fingerprint of the markup written: [`write_counted`](crate::write_counted) reads what it made and saves once more.
    pub(crate) words_unstamped: bool,
    /// The stamping of the group members' positions gave the texts the model writer carried their fingerprints too ([`member_places`](crate::write::splice::shapes::member_places)): it makes no second pass.
    pub(crate) words_stamped: bool,
    /// A grouped member carries a formula for a native position, or the input already marks one.
    pub(crate) member_positions: bool,
    pub(crate) member_group_edits: HashSet<(usize, u32)>,
    /// The shapes of the file that this write is asked to give their `ID`s, by the page's place in the model and the shape's `ID`: those a first writing showed that the file made reads
    /// under another number than the model's, though something names them. Empty in the first writing.
    pub(crate) stamps: splice::shapes::named::Wanted,
    /// The pages (by place in the model) whose shapes this write puts, takes away or moves the places of: the reader numbers a shape by its place, so what names a shape on such a page may name another.
    pub(crate) moved_pages: std::collections::BTreeSet<usize>,
    /// The file made reads an end that this write glued, or let go, otherwise than the model has it, on a page of `moved_pages`: the shapes may read under other numbers in the next writing of the save,
    /// whose last is refused with it (`check_glue::settled`).
    pub(crate) glue_misread: bool,
    /// The largest number that an id given in this writing may have, in either part: the ids of its own that a shape is given ([`changes::plan::shared_ids`]) are past it.
    pub(crate) largest_id: u64,
    /// The groups that this write puts an `ID` on in DiaCraft's document file (item 5), by the page's `ID` and the group's: what the file lacks of them is written even when the
    /// entries of the model and the file's are the same.
    pub(crate) stamped_groups: HashSet<(u32, u32)>,
    /// The face of a group whose words are hidden, or were in the file, is written otherwise: DiaCraft's document file is written with it, since the words are in the one or in the other.
    pub(crate) hidden_words_moved: bool,
    /// The save writes a group in a new element, or under another name. Its look and its connection points are then in its entry, though a group of its name that the file had may have held the same in
    /// its markup.
    pub(crate) wrote_a_group: bool,
    /// The shapes of each page that a comment, a data link or an issue names, grouped once a save.
    pub(crate) named_outside: Arc<splice::shapes::named_outside::NamedOutside>,
    /// The comments on groups that a flat drawing cannot name, written as comments of their pages (the note says how many).
    pub(crate) group_comments_unnamed: usize,
    /// The form of each style sheet the model writer writes in ODF 1.4's form where the drawing holds an earlier version's, by its place (`ext::odf14::prepare`): worked out
    /// once a save, before anything is written, and read by the step that writes the styles and by the document file's. Empty for a save into a file.
    pub(crate) odf14: std::sync::Arc<Vec<Option<std::sync::Arc<crate::ext::odf14::Form14>>>>,
    /// **The model writer wrote some of the drawing in the form ODF 1.4 takes where the drawing held an earlier version's**: a style's property 1.4 has no place for, a list style with
    /// no name, a negative label width, a font size of 0, and a weight, a slant or a variant 1.4 lists no value for, and the `text:enable-numbering` of a style kept whole.
    /// DiaCraft's data carries the source's form, so a DiaCraft read gives it back; the engine's card says it in the group of what is written as values the file format holds.
    pub forms_1_4: bool,
    /// How many new shapes and groups carried VSDX data on their own style or in an item of the document file (the note says it).
    pub(crate) carried_shapes: u64,
    /// The caller chose to leave out the macro projects of the other formats (`WriteOptions::drop_macros`), which the document file's writer asks.
    pub(crate) drop_macros: bool,
    /// The entries of DiaCraft's own that the document file's items name, for the save to put in the package.
    pub(crate) carried: Vec<crate::ext::items::Blob>,
    /// The classes of data the save carried, for the note: see `ext::items::Built::classes`.
    pub(crate) carried_classes: Vec<&'static str>,
    pub(crate) carried_macros: bool,
    pub(crate) carried_objects: bool,
    /// The parts of a macro project the caller chose to leave out.
    pub(crate) macros_dropped: Vec<String>,
    /// What the model writer made of the whole model's data before it handed the splice a model with that data taken out (the document file's items and the entries they name): the document file's writer
    /// takes it from here, since the model it is given no longer holds it.
    pub(crate) built: Option<Arc<crate::ext::items::Built>>,
    /// The automatic styles the model writer wrote under the names the file gave them: those of the model that are not among them are unwritten, and the note says so.
    pub(crate) written_styles: model::written_styles::WrittenStyles,
    /// The largest number among the ids of the form `id` and digits that the shapes of the model hold (the model writer writes the ids a shape was read with, and a new target
    /// is given one above them): found once for a save, at the first page that has a new shape.
    pub(crate) held_id_max: Option<u64>,
    /// The figures groups draw themselves, as the caller resolved them ([`WriteOptions::group_figures`](crate::WriteOptions::group_figures)).
    pub(crate) figures: GroupFigures,
    /// The tables whose words changed ([`WriteOptions::tables`](crate::WriteOptions::tables)).
    pub(crate) tables: std::sync::Arc<crate::table::edit::TableEdits>,
    /// The shapes whose text is hidden ([`WriteOptions::hidden_text`](crate::WriteOptions::hidden_text)).
    pub(crate) hidden_text: HiddenText,
    /// The faces of the texts that name none ([`WriteOptions::text_faces`](crate::WriteOptions::text_faces)).
    pub(crate) text_faces: TextFaces,
    /// What the ends of the connectors stand on ([`WriteOptions::route_ends`](crate::WriteOptions::route_ends)).
    pub(crate) route_ends: RouteEnds,
    /// What the copies hold for the markup alone ([`WriteOptions::style_looks`](crate::WriteOptions::style_looks)).
    pub(crate) style_looks: StyleLooks,
    /// What the connectors name the points of the groups by: the sides the caller gave ([`WriteOptions::group_sides`](crate::WriteOptions::group_sides)), and the groups that have elements of their own.
    pub(crate) group_glue: GroupGlues,
    /// The connection points of the groups a connector is glued to ([`WriteOptions::group_points`](crate::WriteOptions::group_points)), and those of them that are written.
    pub(crate) group_points: elements::shapes::connection_points::group_points::PointsOfGroups,
    /// The groups that the file is to hold under another name than their own (`given`), and those the file read again holds so.
    pub(crate) given: Arc<crate::members::given::Given>,
    pub(crate) base_given: Arc<crate::members::given::Given>,
    /// The shapes that stand for members an instance leaves to its master (`from_master`), of the drawing and of the file read again.
    pub(crate) from_master: crate::FromMaster,
    pub(crate) base_from_master: crate::FromMaster,
    /// The sections that shapes leave to their masters ([`WriteOptions::left_sections`](crate::WriteOptions::left_sections)), and what the save found of the masters' outlines.
    pub(crate) left_sections: LeftSections,
    /// The shapes that the copies of background pages are made of ([`WriteOptions::of_copies`](crate::WriteOptions::of_copies)).
    pub(crate) of_copies: OfCopies,
    pub(crate) master_outlines: crate::ext::native::as_master::MasterOutlines,
    /// What shapes show of the effect cells now ([`WriteOptions::shown_effects`](crate::WriteOptions::shown_effects)).
    pub(crate) shown: ShownEffects,
    /// And as the file was last read or saved ([`WriteOptions::shown_effects_before`](crate::WriteOptions::shown_effects_before)).
    pub(crate) shown_before: ShownEffects,
    /// The shapes whose polyline outlines are past what a read of the file takes (`save::budget::over_budget`), by page place and `ID`.
    pub(crate) outline_over: Arc<HashSet<(usize, u32)>>,
    /// How many of them the save wrote as rectangles and the shapes whose words another program shows otherwise, for the one note that says each.
    pub(crate) said_once: super::said_once::SaidOnce,
    /// The writes made with every polyline outline a rectangle to measure a drawing whose outlines may not fit a read: none for an ordinary drawing.
    pub outline_trials: u64,
    /// The reads of such a file.
    pub outline_reads: u64,
    /// The reads of a first file a save made for the formatting of its words ([`formats_of`](crate::write::model::formats_of)), started: a read refused before it inflates anything is not counted.
    pub format_reads: u64,
    /// The reads of a file a save made for the positions of its group members ([`member_places`](crate::write::splice::shapes::member_places)), started.
    pub member_reads: u64,
    /// The bytes those two reads inflated out of the files they read, whether they read them or refused them.
    pub reread_inflated: u64,
    /// The rectangles a first pass over the same drawing chose, for the next one to take with no measure.
    pub(crate) outline_known: Option<Arc<HashSet<(usize, u32)>>>,
    /// The deleted-member markers taken out of the drawing the save was given (`delmarkers`): what DiaCraft's data of this save holds of them.
    pub(crate) del_markers: Arc<crate::members::delmarkers::Markers>,
    /// The markers of the file read again: what its data holds of them now.
    pub(crate) base_del_markers: Arc<crate::members::delmarkers::Markers>,
    /// The connections taken out of the drawing that no element says as they are (`ext::connects`), and those of the file read again (`None` until it is).
    pub(crate) kept_glue: Arc<crate::ext::connects::KeptGlue>,
    pub(crate) base_kept_glue: Option<Arc<crate::ext::connects::KeptGlue>>,
    /// The file is one flat drawing, which has no place for them.
    pub(crate) flat: bool,
    /// The pages have not one scale, so the settings of the file say none.
    pub(crate) scales_differ: bool,
    /// The file the save goes into, once the first writing of the save has read it ([`for_one_save_boxed`](super::thin_read::for_one_save_boxed)).
    pub(crate) old_file: Option<Arc<OldFile>>,
    /// What of [`WriteWork::estimated_memory`] is held still when the save is made.
    pub(crate) held_after: u64,
    /// What of it is let go of once the package is made ([`WriteWork::let_go_of_the_edit`]), and what the plan of the shapes that the save writes takes of that until the save is done.
    pub(crate) room_let_go: u64,
    pub(crate) held_for_the_plan: u64,
    /// What stays, at the most, of a read of the file made but for its shapes ([`Beside::stays_of_the_made`](super::beside::Beside::stays_of_the_made)).
    pub(crate) stays_of_the_made: u64,
    /// What the edit is taken to hold ([`WriteWork::count_the_edit`]).
    pub(crate) edit: TheEdit,
    /// The bytes of the parts written that hold no picture in their markup.
    pub(crate) without_pictures: u64,
}

impl WriteWork {
    /// A copy in a box, for a save that is made again from the counts it started with. The counts are some kilobytes and a save holds copies of them while it reads the drawing, which calls itself once
    /// for each group: out of line, so that no frame of a step holds one.
    #[inline(never)]
    pub(crate) fn boxed(&self) -> Box<Self> {
        Box::new(self.clone())
    }

    /// Says on `made` the counts of the save as they are. Out of line, as [`boxed`](Self::boxed) is.
    #[inline(never)]
    pub(crate) fn say_on(&self, made: &mut Written) {
        made.work = self.clone();
    }

    /// The steps of every loop charged to [`Limits::max_write_steps`]: shapes and cells compared, steps along a chain of declarations, and the pages a save works on.
    pub fn steps_used(&self) -> u64 {
        self.shapes_compared.saturating_add(self.cells_compared).saturating_add(self.scope_steps).saturating_add(self.page_steps)
    }

    /// Whether the save writes the entries of the groups in DiaCraft's document file whatever the two models say of them: it puts an `ID` in one, moves words between a group's face and
    /// its entry, or writes a group in a new element or under another name.
    pub(crate) fn changes_group_entries(&self) -> bool {
        !self.stamped_groups.is_empty() || self.hidden_words_moved || self.wrote_a_group
    }

    /// One step along a chain of namespace declarations, charged before it is taken: `false` when it is past the step cap, and the walk stops
    /// (its answer is then no answer: [`WriteWork::check_steps`] refuses the save at the next write, and at the end of each part).
    pub(crate) fn step(&mut self) -> bool {
        self.scope_steps = self.scope_steps.saturating_add(1);
        self.steps_used() <= self.step_cap
    }

    /// `Err` once the steps taken are past the cap: a loop that stopped at the cap said nothing, and the save is refused.
    pub(crate) fn check_steps(&self) -> Result<(), WriteError> {
        if self.steps_used() > self.step_cap {
            return Err(WriteError::Limit {
                what: "steps of looking namespace prefixes up and of comparing the drawing with the file",
                max: self.step_cap,
            });
        }
        Ok(())
    }

    /// Charges `bytes` of start tags looked at for their attributes, before they are: refused past the byte cap.
    pub(crate) fn charge_attribute_bytes(&mut self, bytes: usize) -> Result<(), WriteError> {
        let next = self.attribute_bytes.saturating_add(bytes as u64);
        if next > self.byte_cap {
            return Err(WriteError::Limit { what: "bytes of start tags looked at", max: self.byte_cap });
        }
        self.attribute_bytes = next;
        Ok(())
    }

    /// Charges `bytes` of a part scanned, before the scan: refused past [`Limits::max_write_bytes`] over the save.
    pub(crate) fn charge_scan(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        let next = self.scan_bytes.saturating_add(bytes as u64);
        if next > limits.max_write_bytes {
            return Err(WriteError::Limit { what: "bytes of parts scanned", max: limits.max_write_bytes });
        }
        self.scan_bytes = next;
        Ok(())
    }

    /// Charges `bytes` of a paragraph's content about to be tokenized: counted apart, and against the bytes a save may scan.
    pub(crate) fn charge_tokens(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        self.charge_scan(bytes, limits)?;
        self.tokenized_bytes = self.tokenized_bytes.saturating_add(bytes as u64);
        Ok(())
    }

    /// Takes `bytes` of the memory a save may hold for a time (a paragraph's tokens, while it is planned): refused as a limit, in the words `what`, when there is not
    /// that much of it left, and given back by [`WriteWork::release`] when what holds it is done. What is kept for good is charged from `memory_room` and never given
    /// back.
    pub(crate) fn hold(&mut self, bytes: u64, what: &'static str) -> Result<(), WriteError> {
        self.memory_room = self.memory_room.checked_sub(bytes).ok_or(WriteError::Limit { what, max: self.memory_cap })?;
        Ok(())
    }

    /// Gives back the `bytes` that [`WriteWork::hold`] took.
    pub(crate) fn release(&mut self, bytes: u64) {
        self.memory_room = self.memory_room.saturating_add(bytes);
    }

    /// Charges `bytes` copied, before the copy.
    pub(crate) fn charge_copy(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        let next = self.bytes_copied.saturating_add(bytes as u64);
        if next > limits.max_write_bytes {
            return Err(WriteError::Limit { what: "bytes copied", max: limits.max_write_bytes });
        }
        self.bytes_copied = next;
        Ok(())
    }

    /// What the save has left of the budget of items its decodes of tier 2 share ([`Limits::max_items`]).
    pub(crate) fn tier2_room(&self, limits: &Limits) -> u64 {
        (limits.max_items as u64).saturating_sub(self.tier2_items)
    }

    /// Charges `items` that a use of the tier 2 a style carries takes: refused past [`Limits::max_items`] over the save.
    pub(crate) fn charge_tier2(&mut self, items: u64, limits: &Limits) -> Result<(), WriteError> {
        let next = self.tier2_items.saturating_add(items);
        if next > limits.max_items as u64 {
            return Err(WriteError::Limit { what: "items of the tier 2 the styles of the drawing carry", max: limits.max_items as u64 });
        }
        self.tier2_items = next;
        Ok(())
    }

    /// Charges `n` steps of a loop over what a shape's edit carries, before the loop: refused past the steps a save may take.
    pub(crate) fn charge_steps(&mut self, n: usize) -> Result<(), WriteError> {
        self.cells_compared = self.cells_compared.saturating_add(n as u64);
        self.check_steps()
    }

    /// The most items the reader reads in one tree: the lesser of [`Limits::max_read_xml_nodes`] and `container.xml.max_nodes`, as `read` and the flat reader set the
    /// limit of the trees they parse.
    fn tree_cap(limits: &Limits) -> u64 {
        limits.max_read_xml_nodes.min(limits.container.xml.max_nodes) as u64
    }

    /// Sets what a tree may still grow by from the cost the read of the file had (see [`WriteWork::tree_room`]).
    pub(crate) fn set_tree_room(&mut self, cost: &ReadCost, limits: &Limits) {
        self.tree_room = Self::tree_cap(limits).saturating_sub(cost.tree_nodes);
    }

    /// Charges `items` that a style copied whole adds to a part, before it is made: refused when the part would hold more than the reader reads.
    pub(crate) fn charge_tree_items(&mut self, items: u64, limits: &Limits) -> Result<(), WriteError> {
        match self.tree_room.checked_sub(items) {
            Some(room) => {
                self.tree_room = room;
                self.copied_items = self.copied_items.saturating_add(items);
                Ok(())
            }
            None => Err(WriteError::Limit {
                what: "items in a part, counting the styles this save copies for the runs and paragraphs whose formatting changed (the most DiaCraft reads in one part)",
                max: Self::tree_cap(limits),
            }),
        }
    }

    /// Charges the bytes of a style copied whole, before the copy is put in ([`WriteWork::style_copy_bytes`]).
    pub(crate) fn charge_style_copy(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        self.charge_copy(bytes, limits)?;
        self.style_copy_bytes = self.style_copy_bytes.saturating_add(bytes as u64);
        Ok(())
    }

    /// Charges the bytes of the key a style made is found again by, before it is kept ([`WriteWork::style_key_bytes`]).
    pub(crate) fn charge_style_key(&mut self, bytes: usize, limits: &Limits) -> Result<(), WriteError> {
        self.charge_copy(bytes, limits)?;
        self.style_key_bytes = self.style_key_bytes.saturating_add(bytes as u64);
        Ok(())
    }

    /// Gives back `items` charged for a copy that was not made.
    pub(crate) fn refund_tree_items(&mut self, items: u64) {
        self.tree_room = self.tree_room.saturating_add(items);
        self.copied_items = self.copied_items.saturating_sub(items);
    }

    /// Takes from what the read found the layers the file's own markup gives each of its pages and a page the save adds (see [`WriteWork::file_layers`]).
    pub(crate) fn take_markup_layers(&mut self, native: &crate::ext::docfile::Native) {
        let key = diacraft_doc::SectionKey::new("Layer", None);
        self.file_layers = native.pages.iter().map(|p| p.sheet.section(&key).cloned()).collect();
        self.new_page_layers.clone_from(&native.new_page_layers);
    }

    /// Charges one attribute written, before it is.
    pub(crate) fn charge_attribute(&mut self, limits: &Limits) -> Result<(), WriteError> {
        self.check_steps()?;
        if self.attributes_written >= limits.max_write_attributes as u64 {
            return Err(WriteError::Limit { what: "attributes written", max: limits.max_write_attributes as u64 });
        }
        self.attributes_written += 1;
        Ok(())
    }

    /// Charges one shape compared, and the steps its cells and the namespace lookups have taken, against [`Limits::max_write_steps`].
    pub(crate) fn charge_compared(&mut self, limits: &Limits) -> Result<(), WriteError> {
        self.shapes_compared = self.shapes_compared.saturating_add(1);
        if self.steps_used() > limits.max_write_steps {
            return Err(WriteError::Limit { what: "steps of comparing the drawing with the file", max: limits.max_write_steps });
        }
        Ok(())
    }
}
