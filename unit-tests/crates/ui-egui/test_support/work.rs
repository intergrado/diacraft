//! Counters of the work the panes and the drags do, for tests that **count** the work on a crafted drawing instead of timing it.
//!
//! They are per thread, so that tests run side by side do not meet, and they cost a few instructions each. Nothing reads them but tests.

use std::cell::Cell;

/// The most points the picture of Pan & Zoom holds in all: the bound the counts are held to.
pub const THUMB_POINT_BUDGET: usize = 40_000;

thread_local! {
    static WORK: Cell<Work> = const { Cell::new(Work { caps_built: 0, placement_queries: 0, data_queries: 0, thumb_builds: 0, thumb_points: 0, thumb_simplified: 0, thumb_left_out: 0, thumb_painted: 0, thumb_asks: 0, explorer_scans: 0, explorer_names: 0, explorer_sorted: 0, explorer_layer_read: 0, snap_page_reads: 0, move_subjects: 0, snaps: 0, hovers: 0, points_marked: 0, shape_op_checks: 0, marks_painted: 0, labels_painted: 0, index_built_here: 0, targets_built_here: 0, reads_asked: 0, reads_inline: 0, comment_rows_seen: 0, comment_cells_probed: 0, comment_cards_laid: 0, tile_pictures_made: 0, data_rows_laid: 0, choice_lists_made: 0, explorer_resolvers_made: 0, verdicts_read: 0, rule_sets_read: 0, drawing_rules_read: 0, connection_edge_queries: 0, pin_reads: 0, frame_takes: 0, selection_marks: 0, callout_rows_seen: 0, refresh_line_reads: 0, typed_letters_seen: 0, stencil_reads: 0, grid_works: 0, grid_lines_drawn: 0, selection_words_read: 0, folders_synced: 0, scene_shapes_read: 0, scene_lookups: 0, ribbon_queries: 0, scene_gathers: 0, moving_box_walks: 0, symbol_face_reads: 0, documentation_reads: 0, info_inspects: 0, flow_asks: 0, process_reads: 0, connector_routes_read: 0, ruler_builds: 0, glide_frames: 0 }) };
}

/// What the panes have done since the last [`reset`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// Size & Position: the shapes it looked up in the scene to see what each can do (a count of shapes, never of outline points: it copies none).
    pub caps_built: usize,
    /// Size & Position: `shape.placement` asked of the engine.
    pub placement_queries: usize,
    /// Shape Data: `shapedata.list` asked of the engine.
    pub data_queries: usize,
    /// Pan & Zoom: times the picture's lines were made again from the scene.
    pub thumb_builds: usize,
    /// Pan & Zoom: points in the lines of the last picture made.
    pub thumb_points: usize,
    /// Pan & Zoom: shapes the last picture drew with less detail than they have, and shapes it left out because not even their boxes fit.
    pub thumb_simplified: usize,
    pub thumb_left_out: usize,
    /// Pan & Zoom: points drawn in the last frame.
    pub thumb_painted: usize,
    /// Pan & Zoom: times the page's picture was asked of its maker.
    pub thumb_asks: usize,
    /// Drawing Explorer: times the tree's counts were worked out again from the document.
    pub explorer_scans: usize,
    /// Drawing Explorer: captions built for rows, once for each row drawn and each revision.
    pub explorer_names: usize,
    /// Drawing Explorer: names read to sort the folders that are open, once for each folder and revision.
    pub explorer_sorted: usize,
    /// Drawing Explorer: shapes of a page read for the layers they are on, in parts, once each for a revision.
    pub explorer_layer_read: usize,
    /// The drags' snap: times a page was read for the snap (`SnapPage::read`: its guides, its grid, and later the index of its shapes), times
    /// a move's shapes were looked up for their box and their connection points, and snaps asked.
    pub snap_page_reads: usize,
    pub move_subjects: usize,
    pub snaps: usize,
    /// Times the engine was asked which shapes the pointer came near for their extension lines (`edit/drags/extend.rs`): once for each place of the pointer, and never with the option off.
    pub hovers: usize,
    /// The connection points marked over the page (crosses and the one lit), counted as they are painted (View > Connection Points).
    pub points_marked: usize,
    /// The Operations menu: times the engine was asked whether a shape operation can run on the shapes selected (`check_shape_ops`: it reads
    /// the shapes' geometry), which is once for each operation for a drawing, revision, page and selection, and never for a frame.
    pub shape_op_checks: usize,
    /// The marks of a drag's snap painted, and the labels among them (a gap's, a size's, an angle's), counted as they are painted.
    pub marks_painted: usize,
    pub labels_painted: usize,
    /// Times a query of the snap on this thread made the index of the page's shapes itself: the reader makes it off the window's thread, so a drag asks none.
    pub index_built_here: usize,
    /// Times a query of the snap on this thread built the set of targets the library is given: the reader builds it, so a drag asks none either. The count of
    /// the index does not show it: a drag can build its targets here over an index made elsewhere.
    pub targets_built_here: usize,
    /// Requests the window made of the reader of pages: a drag held while the reader works asks once, not once a frame.
    pub reads_asked: usize,
    /// Times the reader of pages did its work on this thread, inside the frame that asked for it: where it has no thread of its own (the web) or a test fixes the order.
    pub reads_inline: usize,
    /// The markers of the comments (`features/comments.rs`): the rows of the listing looked at to place a frame's markers (one each, whatever their anchors), and the places of the table that groups them by
    /// where they sit probed (at most two for each row).
    pub comment_rows_seen: usize,
    pub comment_cells_probed: usize,
    /// The Comments pane: the cards drawn in full, which are those in view and those that hold a box.
    pub comment_cards_laid: usize,
    /// The Data Graphics gallery: the pictures of tiles made, which is a few in a frame.
    pub tile_pictures_made: usize,
    /// The Shape Data window: the fields laid out, which are those near the view and those beside the keyboard.
    pub data_rows_laid: usize,
    /// The Shape Data window: the lists of choices made, which is the open drop-down's alone.
    pub choice_lists_made: usize,
    /// The Drawing Explorer: the resolvers of the drawing made, which is one a frame.
    pub explorer_resolvers_made: usize,
    /// The ribbon's verdicts (`features/kept_verdicts.rs`): times one was read of the drawing, which is once for each drawing, revision, page and selection, and never for a frame.
    pub verdicts_read: usize,
    /// Process, Rules to Check (`ribbon/rule_rows.rs`): times `process.rule_sets` was asked, which is once for each drawing and revision, and never for a frame.
    pub rule_sets_read: usize,
    /// Process, Import Rules From (`ribbon/rule_rows.rs`): times the other open drawings' rule sets were listed, which is once for each change of the drawings, and never for a frame.
    pub drawing_rules_read: usize,
    /// Doubling and halving connection points: times the engine was asked what the edges of the shapes selected can take (`shape.connection_edges`'s query: it reads the
    /// shapes' outlines), which is once for each drawing, revision, page, selection and minimum distance, and never for a frame.
    pub connection_edge_queries: usize,
    /// The pin of a selection (`edit/handles/pin.rs`): times the shapes selected were read for their joint box, which is once for each drawing, revision and selection, and never for a frame.
    pub pin_reads: usize,
    /// The frame round a selection (`edit/scene/many.rs`): the shapes read to widen it, at most a few for a large selection, and none in a frame at rest.
    pub frame_takes: usize,
    /// The frames of single shapes of a selection painted (`edit/overlay/select_look.rs`), which is bounded however many are selected.
    pub selection_marks: usize,
    /// Configure Callout: the rows of the dialog and the chosen names looked at to match them (`CalloutFieldsDialog::params`), at most four for each row.
    pub callout_rows_seen: usize,
    /// Refresh Data: times the rows of its list were read from the engine (`data.refresh_status`), which is once for each drawing, revision, order and progress, and never for a frame.
    pub refresh_line_reads: usize,
    /// The open text box (`edit/typing/text/typed.rs`): the letters looked at one by one to tell what was typed where, at most six for each letter of the text in a keystroke, however many places
    /// have changed, and none in a frame that types nothing.
    pub typed_letters_seen: usize,
    /// The Shapes window: times a stencil was read beside the window's thread (a chosen file, or a bundled stencil's for a tile), counted on the thread that reads it.
    pub stencil_reads: usize,
    /// The External Data grid: times the order and the links of all the rows were worked out, which is once for each drawing, revision, data set and arrangement, and
    /// never for a key or a press.
    pub grid_works: usize,
    /// The External Data grid: lines drawn, which are those in view.
    pub grid_lines_drawn: usize,
    /// The words a screen reader is told of the selection (`canvas/drawing_node.rs`): times they were read of the drawing, which is once for each drawing, revision, page and selection, and never for a frame.
    pub selection_words_read: usize,
    /// The recovery store: times a folder was synced to the disk, counted on the thread that waits for it.
    pub folders_synced: usize,
    /// The queries the ribbon's tabs make of the engine (sub-pages, org chart, containers, swimlanes): none when a selection of very many shapes is made on a page they have read.
    pub ribbon_queries: usize,
    /// The pointer's scene: the shapes looked up by their `ID` (`Scene::get`), which a frame of a selection of very many shapes looks up a bounded number of.
    pub scene_lookups: usize,
    /// The pointer's scene (`edit/scene/demand.rs`): the shapes read from their cells, top-level ones and members, which a frame reads a bounded number of.
    pub scene_shapes_read: usize,
    /// The pointer's scene (`edit/scene/below.rs`): the calls of `gather_in` that walk a group's members by their `ID`.
    pub scene_gathers: usize,
    /// The ruler marks (`edit/drags/moving_box.rs`): times the boxes of the shapes of a move were read from the scene, which is once for a drag and never for a frame.
    pub moving_box_walks: usize,
    /// The Symbol dialog (`insert/symbol/face.rs`): the reads of a face asked for, which is one for each font shown, and never one for a frame.
    pub symbol_face_reads: usize,
    /// The preview of a documentation (`features/documentation/preview.rs`): times a text was read as Markdown, which is once for each text it is given, and never for a frame of a text that stands.
    pub documentation_reads: usize,
    /// The Info page: times `document.inspect` was asked, which is once for each drawing and revision, and never for a frame.
    pub info_inspects: usize,
    /// The end of a connector dragged over shapes (`edit/drags/gesture/forbidden.rs`): the questions asked of the engine, one for each shape the pointer comes onto.
    pub flow_asks: usize,
    /// The same drag: times the page was read as a process, which is once at most.
    pub process_reads: usize,
    /// The ticks and numbers of a ruler made, once for each ruler whose view or settings changed; a still view makes none.
    pub ruler_builds: usize,
    /// The nearest place on a connector's path (`edit/scene/take.rs`): times the route of a connector was asked for, once for each connector that an end or a finger comes to at a revision, and never
    /// for a scene that is read or another frame.
    pub connector_routes_read: usize,
    /// The frames in which something was on its way in the drawing area (`canvas/glide.rs`): none while nothing is.
    pub glide_frames: usize,
}

/// What the panes have done on this thread since the last [`reset`].
pub fn work() -> Work {
    WORK.with(Cell::get)
}

/// Starts the count again from nothing.
pub fn reset() {
    WORK.with(|w| w.set(Work::default()));
}

/// Changes the count.
pub(crate) fn count(change: impl FnOnce(&mut Work)) {
    WORK.with(|w| {
        let mut now = w.get();
        change(&mut now);
        w.set(now);
    });
}
