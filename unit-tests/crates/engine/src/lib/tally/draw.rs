//! Work tallies of drawing for tests: the probes of the unique list, the lookups and reads of a drawing, the work of grouping and refitting, and the connectors its edits route.

use std::cell::Cell;

thread_local! {
    /// The rows of a layer table a lookup has looked at in this thread.
    static ROWS_LOOKED_AT: Cell<usize> = const { Cell::new(0) };
    /// The runs looked at while finding the runs of lines of table cells in this thread.
    static RUNS_LOOKED_AT: Cell<usize> = const { Cell::new(0) };
    /// The cell ids made for shapes in this thread.
    static IDS_MADE: Cell<usize> = const { Cell::new(0) };
    /// The times a shape was looked for by its `ID` from the top of a page.
    static FINDS_MADE: Cell<usize> = const { Cell::new(0) };
    /// The poses read.
    static POSES_READ: Cell<usize> = const { Cell::new(0) };
    /// The times a shape's connection points were read.
    static POINTS_READ: Cell<usize> = const { Cell::new(0) };
    /// The shapes the walks of this thread have visited.
    static NODES_WALKED: Cell<usize> = const { Cell::new(0) };
    /// The times an edit was settled.
    static SETTLES: Cell<usize> = const { Cell::new(0) };
    /// The shapes whose rows of Shape Data were compared with those of the first.
    static SHAPES_COMPARED: Cell<usize> = const { Cell::new(0) };
    /// The times what reads written values of Shape Data was worked out.
    static VALUE_WORKINGS: Cell<usize> = const { Cell::new(0) };
    /// The sections the merge of two sheets looked at.
    static MERGE_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The looks at a row by name in a `RowMap`.
    static NAMED_LOOKS: Cell<usize> = const { Cell::new(0) };
    /// The walks of the page as an edit found it, to look for shapes.
    static OLD_PAGE_WALKS: Cell<usize> = const { Cell::new(0) };
    /// The walls whose outlines were worked out.
    static WALLS_WORKED: Cell<usize> = const { Cell::new(0) };
    /// The shapes asked about in a unique list.
    static UNIQUE_PROBES: Cell<usize> = const { Cell::new(0) };
    /// The times a shape's ties were read.
    static TIES_READ: Cell<usize> = const { Cell::new(0) };
    /// The marks of a call scanned while ties are changed.
    static MARKS_SCANNED: Cell<usize> = const { Cell::new(0) };
    /// The pictures compared with one of the drawing's own.
    static PICTURES_COMPARED: Cell<usize> = const { Cell::new(0) };
    /// The pictures whose bytes were hashed.
    static PICTURES_HASHED: Cell<usize> = const { Cell::new(0) };
    /// The walks of a drawing for its pictures.
    static PICTURE_WALKS: Cell<usize> = const { Cell::new(0) };
    /// The times a page's layer table was read.
    static TABLES_READ: Cell<usize> = const { Cell::new(0) };
    /// The shapes read from chunks of the page index.
    static SHAPES_READ: Cell<usize> = const { Cell::new(0) };
    /// The `Connect` rows read for the ends glued.
    static CONNECT_ROWS_READ: Cell<usize> = const { Cell::new(0) };
    /// The `Connect` rows read for the records of attached events in this thread.
    static ATTACHED_ROWS_READ: Cell<usize> = const { Cell::new(0) };
    /// The shapes visited by a walk of a subtree.
    static SUBTREE_NODES: Cell<usize> = const { Cell::new(0) };
    /// The walks of a shape and everything in it for its callouts.
    static CALLOUT_WALKS: Cell<usize> = const { Cell::new(0) };
    /// The steps of the evaluator's budget handed to routings.
    static STEPS_GRANTED: Cell<u64> = const { Cell::new(0) };
    /// The connectors tried by a routing.
    static CONNECTORS_ATTEMPTED: Cell<usize> = const { Cell::new(0) };
    /// The connectors given a route.
    static CONNECTORS_ROUTED: Cell<usize> = const { Cell::new(0) };
    /// The steps of the work of grouping or ungrouping in this thread.
    static GROUP_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The steps of tying a member's cells to its group in this thread.
    static TIE_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The steps of the work of refitting groups in this thread.
    static REFIT_STEPS: Cell<usize> = const { Cell::new(0) };
    /// The `Connect` rows passed over to find the glued ends of a refit in this thread.
    static REFIT_CONNECTS_READ: Cell<usize> = const { Cell::new(0) };
    /// The commits of the cells a refit wrote in this thread.
    static REFIT_COMMITS: Cell<usize> = const { Cell::new(0) };
    /// The evaluator's steps a refit's commits took in this thread.
    static REFIT_COMMIT_STEPS: Cell<u64> = const { Cell::new(0) };
    /// The points of a group's own content carried by a refit in this thread.
    static OWN_POINTS_WRITTEN: Cell<usize> = const { Cell::new(0) };
    /// The reads of the positions of a page in this thread.
    static POSITIONS_READ: Cell<usize> = const { Cell::new(0) };
    /// The pairs of legs tested by rebuilds for crossings in this thread.
    static PAIRS_TESTED: Cell<u64> = const { Cell::new(0) };
    /// The rows of routes read by searches for a line a shape landed on in this thread.
    static SPLIT_ROUTE_ROWS_READ: Cell<u64> = const { Cell::new(0) };
    /// The passes of pages that put the ends of connectors back in this thread.
    static END_PLACING_PASSES: Cell<u64> = const { Cell::new(0) };
    /// The connector routes written by rebuilds' jumps in this thread.
    static JUMP_ROUTES_WRITTEN: Cell<u64> = const { Cell::new(0) };
    /// The references made to members while walks read groups in this thread.
    static MEMBER_REFS: Cell<usize> = const { Cell::new(0) };
    /// The `Connect` rows read for the glue of the connectors tested in this thread.
    static ROUTE_CONNECT_ROWS_READ: Cell<usize> = const { Cell::new(0) };
    /// The rows of sections scanned by the check for a shown path in this thread.
    static PATH_ROWS_SCANNED: Cell<usize> = const { Cell::new(0) };
    /// The shapes whose links the sub-process reader has read in this thread.
    static LINK_SHAPES_READ: Cell<usize> = const { Cell::new(0) };
    /// The looks at connectors to tell whether they move to a sub-process page in this thread.
    static MOVING_LINES_LOOKED_AT: Cell<usize> = const { Cell::new(0) };
    /// The formulas parsed for the shapes they name by `ID` in this thread.
    static FORMULAS_PARSED: Cell<usize> = const { Cell::new(0) };
    /// The calls into sweeps of the path library in this thread.
    static SWEEPS_CALLED: Cell<usize> = const { Cell::new(0) };
    /// The lists whose items were read to ask what is tied to them in this thread.
    static ITEM_LISTS_READ: Cell<usize> = const { Cell::new(0) };
    /// The shapes whose data graphic was drawn again for an edit of the shapes themselves.
    static GRAPHICS_DRAWN_AGAIN: Cell<usize> = const { Cell::new(0) };
    /// The shapes read to ask what kind a field of a data graphic is.
    static KIND_SHAPES_READ: Cell<usize> = const { Cell::new(0) };
    /// The connectors whose containers the step after an edit asked for in this thread.
    static FLOWS_ASKED: Cell<usize> = const { Cell::new(0) };
    /// The shapes looked at by passes for the labels of the connectors that go.
    static LABELS_LOOKED: Cell<usize> = const { Cell::new(0) };
    /// The shapes asked for the other one of their pair in this thread.
    static TWINS_LOOKED_UP: Cell<usize> = const { Cell::new(0) };
    /// The indexes of the unique ids of a drawing made in this thread.
    static TWIN_INDEXES_MADE: Cell<usize> = const { Cell::new(0) };
    /// The texts with a link read to say where their links stand after an edit.
    static LINKED_TEXTS_READ: Cell<usize> = const { Cell::new(0) };
}

/// Sets every count back to zero.
pub(crate) fn reset() {
    ROWS_LOOKED_AT.with(|c| c.set(0));
    IDS_MADE.with(|c| c.set(0));
    FINDS_MADE.with(|c| c.set(0));
    POSES_READ.with(|c| c.set(0));
    POINTS_READ.with(|c| c.set(0));
    NODES_WALKED.with(|c| c.set(0));
    SETTLES.with(|c| c.set(0));
    SHAPES_COMPARED.with(|c| c.set(0));
    VALUE_WORKINGS.with(|c| c.set(0));
    MERGE_STEPS.with(|c| c.set(0));
    NAMED_LOOKS.with(|c| c.set(0));
    WALLS_WORKED.with(|c| c.set(0));
    OLD_PAGE_WALKS.with(|c| c.set(0));
    UNIQUE_PROBES.with(|c| c.set(0));
    TIES_READ.with(|c| c.set(0));
    MARKS_SCANNED.with(|c| c.set(0));
    PICTURES_COMPARED.with(|c| c.set(0));
    PICTURES_HASHED.with(|c| c.set(0));
    TABLES_READ.with(|c| c.set(0));
    SHAPES_READ.with(|c| c.set(0));
    CONNECT_ROWS_READ.with(|c| c.set(0));
    ATTACHED_ROWS_READ.with(|c| c.set(0));
    SUBTREE_NODES.with(|c| c.set(0));
    CALLOUT_WALKS.with(|c| c.set(0));
    STEPS_GRANTED.with(|c| c.set(0));
    CONNECTORS_ATTEMPTED.with(|c| c.set(0));
    CONNECTORS_ROUTED.with(|c| c.set(0));
    GROUP_STEPS.with(|c| c.set(0));
    TIE_STEPS.with(|c| c.set(0));
    REFIT_STEPS.with(|c| c.set(0));
    REFIT_CONNECTS_READ.with(|c| c.set(0));
    REFIT_COMMITS.with(|c| c.set(0));
    REFIT_COMMIT_STEPS.with(|c| c.set(0));
    OWN_POINTS_WRITTEN.with(|c| c.set(0));
    POSITIONS_READ.with(|c| c.set(0));
    PAIRS_TESTED.with(|c| c.set(0));
    SPLIT_ROUTE_ROWS_READ.with(|c| c.set(0));
    END_PLACING_PASSES.with(|c| c.set(0));
    JUMP_ROUTES_WRITTEN.with(|c| c.set(0));
    MEMBER_REFS.with(|c| c.set(0));
    ROUTE_CONNECT_ROWS_READ.with(|c| c.set(0));
    PATH_ROWS_SCANNED.with(|c| c.set(0));
    LINK_SHAPES_READ.with(|c| c.set(0));
    MOVING_LINES_LOOKED_AT.with(|c| c.set(0));
    FORMULAS_PARSED.with(|c| c.set(0));
    SWEEPS_CALLED.with(|c| c.set(0));
    ITEM_LISTS_READ.with(|c| c.set(0));
    GRAPHICS_DRAWN_AGAIN.with(|c| c.set(0));
    KIND_SHAPES_READ.with(|c| c.set(0));
    FLOWS_ASKED.with(|c| c.set(0));
    LABELS_LOOKED.with(|c| c.set(0));
    TWINS_LOOKED_UP.with(|c| c.set(0));
    TWIN_INDEXES_MADE.with(|c| c.set(0));
    LINKED_TEXTS_READ.with(|c| c.set(0));
    RUNS_LOOKED_AT.with(|c| c.set(0));
}

/// Counts a walk of the page as an edit found it, to look for shapes.
pub(crate) fn old_page_walked() {
    OLD_PAGE_WALKS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The walks of the page as edits found it, on this thread.
pub(crate) fn old_page_walks() -> usize {
    OLD_PAGE_WALKS.with(Cell::get)
}

/// Counts `n` walls whose outlines are worked out.
pub(crate) fn walls_worked_out(n: usize) {
    WALLS_WORKED.with(|c| c.set(c.get().saturating_add(n)));
}

/// The walls whose outlines were worked out on this thread.
pub(crate) fn walls_worked() -> usize {
    WALLS_WORKED.with(Cell::get)
}

/// Counts `n` rows of a layer table looked at by a lookup.
pub(crate) fn row_looked_at(n: usize) {
    ROWS_LOOKED_AT.with(|c| c.set(c.get().saturating_add(n)));
}

/// The rows of a layer table looked at by the lookups of this thread.
pub(crate) fn rows_looked_at() -> usize {
    ROWS_LOOKED_AT.with(Cell::get)
}

/// Counts a run looked at while finding the run of a line of a table cell.
pub(crate) fn run_looked_at() {
    RUNS_LOOKED_AT.with(|c| c.set(c.get().saturating_add(1)));
}

/// The runs looked at while finding the runs of lines of table cells on this thread.
pub(crate) fn runs_looked_at() -> usize {
    RUNS_LOOKED_AT.with(Cell::get)
}

/// Counts a cell id made for a shape.
pub(crate) fn id_made() {
    IDS_MADE.with(|c| c.set(c.get().saturating_add(1)));
}

/// The cell ids made for shapes in this thread.
pub(crate) fn ids_made() -> usize {
    IDS_MADE.with(Cell::get)
}

/// Counts a shape looked for by its `ID` from the top of a page.
pub(crate) fn find_made() {
    FINDS_MADE.with(|c| c.set(c.get().saturating_add(1)));
}

/// The times a shape was looked for by its `ID` from the top of a page.
pub(crate) fn finds() -> usize {
    FINDS_MADE.with(Cell::get)
}

/// Counts a pose read.
pub(crate) fn pose_read() {
    POSES_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The poses read.
pub(crate) fn poses_read() -> usize {
    POSES_READ.with(Cell::get)
}

/// Counts a shape's connection points read.
pub(crate) fn point_read() {
    POINTS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The times a shape's connection points were read.
pub(crate) fn points_read() -> usize {
    POINTS_READ.with(Cell::get)
}

/// Counts a shape visited by a walk of a page.
pub(crate) fn node_walked() {
    NODES_WALKED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes the walks of this thread have visited.
pub(crate) fn nodes_walked() -> usize {
    NODES_WALKED.with(Cell::get)
}

/// Counts a settling of an edit.
pub(crate) fn settled() {
    SETTLES.with(|c| c.set(c.get().saturating_add(1)));
}

/// The times an edit was settled.
pub(crate) fn settles() -> usize {
    SETTLES.with(Cell::get)
}

/// Counts a shape whose rows of Shape Data were compared with those of the first.
pub(crate) fn shape_compared() {
    SHAPES_COMPARED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes whose rows were compared.
pub(crate) fn shapes_compared() -> usize {
    SHAPES_COMPARED.with(Cell::get)
}

/// Counts a working out of what reads the values of Shape Data that were written.
pub(crate) fn values_worked_out() {
    VALUE_WORKINGS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The times values written were worked out.
pub(crate) fn value_workings() -> usize {
    VALUE_WORKINGS.with(Cell::get)
}

/// Counts a section looked at by the merge of two sheets.
pub(crate) fn merge_step() {
    MERGE_STEPS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The sections the merge of two sheets looked at.
pub(crate) fn merge_steps() -> usize {
    MERGE_STEPS.with(Cell::get)
}

/// Counts a look at a row by name in a `RowMap`.
pub(crate) fn named_look() {
    NAMED_LOOKS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The looks at a row by name in a `RowMap`.
pub(crate) fn named_looks() -> usize {
    NAMED_LOOKS.with(Cell::get)
}

/// Counts a shape asked about in a unique list.
pub(crate) fn unique_probe() {
    UNIQUE_PROBES.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes asked about in a unique list.
pub(crate) fn unique_probes() -> usize {
    UNIQUE_PROBES.with(Cell::get)
}

/// Counts a shape's ties read.
pub(crate) fn tie_read() {
    TIES_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The times a shape's ties were read.
pub(crate) fn ties_read() -> usize {
    TIES_READ.with(Cell::get)
}

/// Counts a list's items read to say what is tied to it.
pub(crate) fn item_list_read() {
    ITEM_LISTS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The lists whose items were read to say what is tied to them.
pub(crate) fn item_lists_read() -> usize {
    ITEM_LISTS_READ.with(Cell::get)
}

/// Counts `n` marks of a call scanned while ties are changed.
pub(crate) fn mark_scanned(n: usize) {
    MARKS_SCANNED.with(|c| c.set(c.get().saturating_add(n)));
}

/// The marks of a call scanned while ties are changed.
pub(crate) fn marks_scanned() -> usize {
    MARKS_SCANNED.with(Cell::get)
}

/// Counts a picture compared with one of the drawing's own.
pub(crate) fn picture_compared() {
    PICTURES_COMPARED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The pictures compared with one of the drawing's own.
pub(crate) fn pictures_compared() -> usize {
    PICTURES_COMPARED.with(Cell::get)
}

/// Counts the bytes of a picture hashed, to find one that holds the same.
pub(crate) fn picture_hashed() {
    PICTURES_HASHED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The pictures whose bytes were hashed.
pub(crate) fn pictures_hashed() -> usize {
    PICTURES_HASHED.with(Cell::get)
}

/// Counts a walk of the drawing for its pictures.
pub(crate) fn picture_walk() {
    PICTURE_WALKS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The walks of a drawing for its pictures.
pub(crate) fn picture_walks() -> usize {
    PICTURE_WALKS.with(Cell::get)
}

/// Counts a page's layer table read.
pub(crate) fn table_read() {
    TABLES_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The times a page's layer table was read.
pub(crate) fn tables_read() -> usize {
    TABLES_READ.with(Cell::get)
}

/// Counts `n` shapes read from a chunk of the page index.
pub(crate) fn shape_read(n: usize) {
    SHAPES_READ.with(|c| c.set(c.get().saturating_add(n)));
}

/// The shapes read from chunks of the page index.
pub(crate) fn shapes_read() -> usize {
    SHAPES_READ.with(Cell::get)
}

/// Counts a `Connect` row read for the ends glued.
pub(crate) fn connect_row_read() {
    CONNECT_ROWS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The `Connect` rows read for the ends glued.
pub(crate) fn connect_rows_read() -> usize {
    CONNECT_ROWS_READ.with(Cell::get)
}

/// Counts a `Connect` row read for the records of the attached events of a page.
pub(crate) fn attached_row_read() {
    ATTACHED_ROWS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The `Connect` rows read for the records of attached events.
pub(crate) fn attached_rows_read() -> usize {
    ATTACHED_ROWS_READ.with(Cell::get)
}

/// Counts a shape visited by a walk of a subtree.
pub(crate) fn subtree_node() {
    SUBTREE_NODES.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes visited by a walk of a subtree.
pub(crate) fn subtree_nodes() -> usize {
    SUBTREE_NODES.with(Cell::get)
}

/// Counts a walk of a shape and everything in it for its callouts.
pub(crate) fn callout_walk() {
    CALLOUT_WALKS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The walks of shapes for their callouts.
pub(crate) fn callout_walks() -> usize {
    CALLOUT_WALKS.with(Cell::get)
}

/// Counts `steps` of the evaluator's budget handed to routings.
pub(crate) fn steps_granted(steps: u64) {
    STEPS_GRANTED.with(|c| c.set(c.get().saturating_add(steps)));
}

/// The steps of the evaluator's budget handed to routings.
pub(crate) fn granted_steps() -> u64 {
    STEPS_GRANTED.with(Cell::get)
}

/// Counts `n` connectors tried by a routing.
pub(crate) fn connector_attempted(n: usize) {
    CONNECTORS_ATTEMPTED.with(|c| c.set(c.get().saturating_add(n)));
}

/// The connectors tried by a routing.
pub(crate) fn connectors_attempted() -> usize {
    CONNECTORS_ATTEMPTED.with(Cell::get)
}

/// Counts `n` connectors given a route.
pub(crate) fn connector_routed(n: usize) {
    CONNECTORS_ROUTED.with(|c| c.set(c.get().saturating_add(n)));
}

/// The connectors given a route.
pub(crate) fn connectors_routed() -> usize {
    CONNECTORS_ROUTED.with(Cell::get)
}

/// Counts `n` steps of the work of grouping or ungrouping.
pub(crate) fn group_step(n: usize) {
    GROUP_STEPS.with(|c| c.set(c.get().saturating_add(n)));
}

/// The steps of the work of grouping or ungrouping in this thread.
pub(crate) fn group_steps() -> usize {
    GROUP_STEPS.with(Cell::get)
}

/// Counts `n` steps of tying a member's cells to its group.
pub(crate) fn tie_step(n: usize) {
    TIE_STEPS.with(|c| c.set(c.get().saturating_add(n)));
}

/// The steps of tying a member's cells to its group in this thread.
pub(crate) fn tie_steps() -> usize {
    TIE_STEPS.with(Cell::get)
}

/// Counts `n` steps of the work of refitting groups.
pub(crate) fn refit_step(n: usize) {
    REFIT_STEPS.with(|c| c.set(c.get().saturating_add(n)));
}

/// The steps of the work of refitting groups in this thread.
pub(crate) fn refit_steps() -> usize {
    REFIT_STEPS.with(Cell::get)
}

/// Counts `n` `Connect` rows passed over to find the glued ends of a refit.
pub(crate) fn refit_connect_read(n: usize) {
    REFIT_CONNECTS_READ.with(|c| c.set(c.get().saturating_add(n)));
}

/// The `Connect` rows passed over to find the glued ends of refits in this thread.
pub(crate) fn refit_connects_read() -> usize {
    REFIT_CONNECTS_READ.with(Cell::get)
}

/// Counts a commit of the cells a refit wrote.
pub(crate) fn refit_commit() {
    REFIT_COMMITS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The commits of the cells refits wrote in this thread.
pub(crate) fn refit_commits() -> usize {
    REFIT_COMMITS.with(Cell::get)
}

/// Counts `steps` of the evaluator a refit's commit took.
pub(crate) fn refit_commit_step(steps: u64) {
    REFIT_COMMIT_STEPS.with(|c| c.set(c.get().saturating_add(steps)));
}

/// The evaluator's steps a refit's commits took in this thread.
pub(crate) fn refit_commit_steps() -> u64 {
    REFIT_COMMIT_STEPS.with(Cell::get)
}

/// Counts `n` points of a group's own content carried by a refit.
pub(crate) fn own_point_written(n: usize) {
    OWN_POINTS_WRITTEN.with(|c| c.set(c.get().saturating_add(n)));
}

/// The points of a group's own content carried by refits in this thread.
pub(crate) fn own_points_written() -> usize {
    OWN_POINTS_WRITTEN.with(Cell::get)
}

/// Counts a read of the positions of a page.
pub(crate) fn position_read() {
    POSITIONS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The reads of the positions of pages in this thread.
pub(crate) fn positions_read() -> usize {
    POSITIONS_READ.with(Cell::get)
}

/// Counts `n` pairs of legs tested by a rebuild for a crossing.
pub(crate) fn pair_tested(n: u64) {
    PAIRS_TESTED.with(|c| c.set(c.get().saturating_add(n)));
}

/// The pairs of legs tested by rebuilds for crossings in this thread.
pub(crate) fn pairs_tested() -> u64 {
    PAIRS_TESTED.with(Cell::get)
}

/// Counts a row of a route read by the search for a line a shape landed on.
pub(crate) fn split_route_row_read() {
    SPLIT_ROUTE_ROWS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The rows of routes read by searches for a line a shape landed on in this thread.
pub(crate) fn split_route_rows_read() -> u64 {
    SPLIT_ROUTE_ROWS_READ.with(Cell::get)
}

/// Counts a pass of a page that puts the ends of connectors back where their glue puts them.
pub(crate) fn end_placing_pass() {
    END_PLACING_PASSES.with(|c| c.set(c.get().saturating_add(1)));
}

/// The passes of pages that put the ends of connectors back in this thread.
pub(crate) fn end_placing_passes() -> u64 {
    END_PLACING_PASSES.with(Cell::get)
}

/// Counts a connector's route written by a rebuild's jumps.
pub(crate) fn jump_route_written() {
    JUMP_ROUTES_WRITTEN.with(|c| c.set(c.get().saturating_add(1)));
}

/// The connector routes written by rebuilds' jumps in this thread.
pub(crate) fn jump_routes_written() -> u64 {
    JUMP_ROUTES_WRITTEN.with(Cell::get)
}

/// Counts a reference made to a member while a walk reads a group.
pub(crate) fn member_ref() {
    MEMBER_REFS.with(|c| c.set(c.get().saturating_add(1)));
}

/// The references made to members while walks read groups in this thread.
pub(crate) fn member_refs() -> usize {
    MEMBER_REFS.with(Cell::get)
}

/// Counts a `Connect` row read for the glue of the connectors tested.
pub(crate) fn route_connect_row_read() {
    ROUTE_CONNECT_ROWS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The `Connect` rows read for the glue of the connectors tested in this thread.
pub(crate) fn route_connect_rows_read() -> usize {
    ROUTE_CONNECT_ROWS_READ.with(Cell::get)
}

/// Counts a row of a section scanned by the check for a shown path.
pub(crate) fn path_row_scanned() {
    PATH_ROWS_SCANNED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The rows of sections scanned by the check for a shown path in this thread.
pub(crate) fn path_rows_scanned() -> usize {
    PATH_ROWS_SCANNED.with(Cell::get)
}

/// Counts a shape whose links are read for the sub-process page.
pub(crate) fn link_shape_read() {
    LINK_SHAPES_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes whose links the sub-process reader has read in this thread.
pub(crate) fn link_shapes_read() -> usize {
    LINK_SHAPES_READ.with(Cell::get)
}

/// Counts a look at a connector to tell whether it moves to a sub-process page.
pub(crate) fn moving_line_looked_at() {
    MOVING_LINES_LOOKED_AT.with(|c| c.set(c.get().saturating_add(1)));
}

/// The looks at connectors to tell whether they move to a sub-process page, in this thread.
pub(crate) fn moving_lines_looked_at() -> usize {
    MOVING_LINES_LOOKED_AT.with(Cell::get)
}

/// Counts a formula parsed for the shapes it names by `ID`.
pub(crate) fn formula_parsed() {
    FORMULAS_PARSED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The formulas parsed for the shapes they name by `ID` in this thread.
pub(crate) fn formulas_parsed() -> usize {
    FORMULAS_PARSED.with(Cell::get)
}

/// Counts a call into a sweep of the path library.
pub(crate) fn sweep_called() {
    SWEEPS_CALLED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The calls into sweeps of the path library in this thread.
pub(crate) fn sweeps_called() -> usize {
    SWEEPS_CALLED.with(Cell::get)
}

/// Counts the shapes whose data graphic is drawn again for an edit of the shapes themselves.
pub(crate) fn graphic_drawn_again(n: usize) {
    GRAPHICS_DRAWN_AGAIN.with(|c| c.set(c.get().saturating_add(n)));
}

/// The shapes whose data graphic was drawn again for an edit of the shapes themselves in this thread.
pub(crate) fn graphics_drawn_again() -> usize {
    GRAPHICS_DRAWN_AGAIN.with(Cell::get)
}

/// Counts a shape read to ask what kind a field of a data graphic is.
pub(crate) fn kind_shape_read() {
    KIND_SHAPES_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes this thread has read to ask what kind a field of a data graphic is.
pub(crate) fn kind_shapes_read() -> usize {
    KIND_SHAPES_READ.with(Cell::get)
}

/// Counts a connector whose containers the step after an edit asks for.
pub(crate) fn flow_asked() {
    FLOWS_ASKED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The connectors whose containers the steps after edits of this thread have asked for.
pub(crate) fn flows_asked() -> usize {
    FLOWS_ASKED.with(Cell::get)
}

/// Counts a shape looked at by a pass for the labels of the connectors that go.
pub(crate) fn label_looked() {
    LABELS_LOOKED.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes looked at by passes for the labels of the connectors that go, on this thread.
pub(crate) fn labels_looked() -> usize {
    LABELS_LOOKED.with(Cell::get)
}

/// Counts a shape asked for the other one of its pair.
pub(crate) fn twin_looked_up() {
    TWINS_LOOKED_UP.with(|c| c.set(c.get().saturating_add(1)));
}

/// The shapes asked for the other one of their pair in this thread.
pub(crate) fn twins_looked_up() -> usize {
    TWINS_LOOKED_UP.with(Cell::get)
}

/// Counts an index of the unique ids of a drawing made.
pub(crate) fn twin_index_made() {
    TWIN_INDEXES_MADE.with(|c| c.set(c.get().saturating_add(1)));
}

/// The indexes of the unique ids of a drawing made in this thread.
pub(crate) fn twin_indexes_made() -> usize {
    TWIN_INDEXES_MADE.with(Cell::get)
}

/// Counts a text with a link read to say where its links stand after an edit.
pub(crate) fn linked_text_read() {
    LINKED_TEXTS_READ.with(|c| c.set(c.get().saturating_add(1)));
}

/// The texts with a link read to say where their links stand after an edit, on this thread.
pub(crate) fn linked_texts_read() -> usize {
    LINKED_TEXTS_READ.with(Cell::get)
}
