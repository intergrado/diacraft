//! The drawing core: what the editing commands do to a document, in the page's drawing units.
//!
//! Every function here edits a [`Document`] and nothing else, so a command makes one undo step of it (`Session::edit`), and a test or a tool can
//! build a page without the session. The commands (`crate::cmd`) check their parameters, convert paper inches to drawing units and call these; their
//! rules are in `docs/commands/`.
//!
//! Each area is a folder, and each file's doc says what it holds: `place`, `shapes`, `group`, `copy`, `change` (Change Shape), `connect` (connectors
//! and glue), `route`, `page`, `text`, `data`, `behavior`, `protect` and `sheet` (cell writes, and `settle`: the recalculation after an edit and the
//! routes of the connectors it moved). A command writes the routes of the connectors it moved, and no recalculation hook does, so an undo step holds
//! the rows that were there (`docs/commands/connectors.md`, "The route").

pub mod accessibility;
pub mod callouts;
pub mod comments;
pub mod container;
pub mod data_graphic;
pub mod decor;
pub mod find;
pub mod pen;
pub mod pictures;
pub mod protect;
pub mod relayout;
pub mod route;
pub mod sheet;

mod behavior;
mod change;
mod connect;
mod copy;
mod data;
mod dimension;
mod group;
mod page;
mod place;
mod shapeops;
pub(crate) mod shapes;
mod text;

pub use crate::solutions::garden;
pub use crate::solutions::panel;
pub use crate::solutions::unjoined::{has_no_arrows, is_unglued, is_unjoined, is_unjoined_master};
pub use accessibility::alt_text;
pub use align_box::{Skipped as UnfittedShape, Updated as BoxesUpdated, update as update_alignment_box};
pub use arrange::{GroupTurn, Turn, Turned, groups_turn_of, turn_shapes};
pub use array::array_box;
pub use autoconnect::{AutoConnected, autoconnect, autoconnect_centre, neighbour};
pub use behavior::actions;
pub use behavior::connector_tab;
pub use behavior::controls;
pub use behavior::double_click;
pub use behavior::interaction;
pub use behavior::{Behavior, BehaviorChange, Placement as PlacementBehavior, Plow, set_behavior};
pub use behavior_tab::{Change as TabChange, Content, Field as TabField, Resize, Select, Values as TabValues};
pub use callouts::callout_fields;
pub use callouts::callout_preview;
pub use change::{Changed, Glued, MAX_CHANGED_SHAPES, MAX_DATA_ROWS, Reglued, Replacement, Skipped, change_shapes};
pub use clipboard::{
    BROUGHT_WHOLE_DOCUMENTS, Clipboard, ClipboardPicture, LEFT_OUT_OF_A_PASTE, MAX_COPY_SHAPES, MAX_PICTURE_PIXELS, MAX_PICTURE_SIDE, PICTURE_PPI,
    PasteRoute, Pasted, PictureBudget, PictureError, Placement, Raster, copy_shapes, cut_takes, page_shapes, paste_shapes,
};
pub use connect::attached;
pub use connect::conn_marker;
pub use connect::conn_points;
pub use connect::conn_refs;
pub use connect::connector_split::{NOT_SPLIT, line_kinds, reads_as_connector};
pub use connect::row_glue::glue_shape;
pub use connectors::along::{EndBoxes, LetGo, vertex_near};
pub use connectors::{ConnectorInfo, End, EndGlue, Which, add_connector, attach_connector_above, connector_info, facing_end, facing_ends};
pub use data::fields;
pub use data::links;
pub use data::shapedata;
pub use data::shapedata_sets;
pub use data::shapedata_several;
pub use diagram_copy::{
    DiagramCopy, DrawingBudgets, DrawioOptions, DrawioSave, SceneMade, SceneRequest, copy_diagram, make_scene, save_drawio_within,
    save_drawio_within_budgets,
};
pub use distribute::{LEAST as DISTRIBUTE_LEAST, distribute_count};
pub use dragged::{DraggedConnectors, dragged_connectors, dragged_paths, free_line, resting_path, shapes_inside};
pub use drop_scale::{Class as DropClass, Follow, RANGE as DROP_RANGE, class_of as drop_class_of, scale_of, usable_length};
pub use external::paper_step as paste_step_on_paper;
pub use fit_drawing::{FitPlan, Fitted, Margins as FitMargins, PaperBox, fit_to_drawing, plan_fit};
pub use group::convert_group;
pub use group::from_master;
pub use group::group_drop;
pub use group::inside;
pub use group::tables::{TableCell, any_table, is_table, table_cell, table_cell_at, table_cells, table_holding};
pub use group::{Grouped, MAX_GROUP_DEPTH, MAX_UNGROUP_MEMBERS, only_callouts};
pub use hand::edit_leg;
pub use hand::{ConnectorPath, LegSubject, MAX_HAND_POINTS, connector_path, followed_route, leg_subject, moved_route, written_route};
pub use jump_settings::LineJumpSettings;
pub use jump_settings::{JumpChange, line_jump_settings};
pub use jumps::MAX_JUMP_ROWS;
pub use jumps::MAX_PARTICIPANTS as MAX_JUMP_PARTICIPANTS;
pub use line_ends::{Several, set_end, set_end_of_each, set_length, set_length_of_each};
pub use members::{Member, Removed, add_to_group, remove_from_group};
pub use page::layers;
pub use page::paper;
pub use page::ruler_grid;
pub use page::spaces::Spaces;
pub use page_fit::{MAX_SHIFT_SHAPES, enlarge_page, fit_page};
pub use page_setup::{
    MAX_PAGE_INCHES, MIN_PAGE_INCHES, PageSetup, PaperChoice, PaperSetup, ScaleSetup, SizeChoice, length_unit, read_setup, set_orientation,
    set_paper, set_size, set_units,
};
pub use pages::{Deleted, Duplicated, Moved, Retyped, duplicate_page, set_page_type};
pub use place::cell_units::FrameUnits;
pub use place::overlap;
pub use place::two_ends::{Bow, bow_handle, side_handle_height};
pub use place::{Placed, place_shapes};
pub use placement::ShapePlacement;
pub use placement::{Place, placements};
pub use protect::move_lock;
pub use protect::protection;
pub use read::{ConnectionPoint, Frame, Pose, connection_points, connection_points_within, shape_corners, shape_frame, units_per_inch};
pub use refit::{Left, MAX_REROUTED, NOT_AROUND_START};
pub use rename::is_built_in_style;
pub use reroute::{MAX_CROSSING_ROWS, Reroute, agreed_reroute, connector_reroute};
pub use reverse::{NotReversed, Reversal, reverse_ends};
pub use routable::takes_points_only;
pub use route::route_scene::PAGE_CUT_START;
pub use route::routing;
pub use rows::cubic::curved_line;
pub use scale::{Scaled, holds_formula, keeps_size, left_alone, member_factors, resize_shapes, resize_shapes_turned, set_factors};
pub use scan::{find_named, page_holding};
pub use select::{
    Kind as SelectKind, MAX_SELECT_POINTS, MAX_SELECT_REGION_SHAPES, MAX_SELECT_TYPE_SHAPES, MAX_SELECT_WORK, MAX_SHAPE_POINTS, Mode as SelectMode,
    Role as SelectRole,
};
pub use settle::{MAX_ROUTED_PER_EDIT, settle};
pub use shapeops::Args as ShapeOpsArgs;
pub use shapeops::{Made, Op, check as check_shape_ops, pictures_dropped, run as shape_ops, run_with as shape_ops_with};
pub use shapes::{DropInfo, delete_shapes, drop_for_picture, drop_shape, drop_shape_above, move_shapes, routes_on_drop};
pub use shapes::{guard_hold, guarded_resize};
pub use sheet::sheet_rows;
pub use sheet::worked;
pub use style::ConnectorStyle;
pub use style::{Flow, PathStyle, RouteStyle, StyleChoice, connector_style, page_style, route_style_of};
pub use text::screen_tip;
pub use text::typing_target::{typing_target, words_id, words_owner};
pub use text_block::BlockPlace;
pub use text_block::{text_block_in_frame, text_block_place};
pub use text_edit::{
    TextField, TextView, set_text, set_text_range, shown_parts_with, shown_text_view, text_edit_refusal, text_view, text_write_refusal,
};
pub use text_edits::{MAX_TEXT_EDITS, RangeFormat, TextEdit, apply_text_edits};

pub(crate) use crate::solutions::floorplan;
pub(crate) use crate::solutions::plumbing;
pub(crate) use crate::solutions::unjoined::{unglued_at, unjoined_at};
pub(crate) use arrange::{Align, FlipAxis, Stack, Ways, align_both, align_shapes, flip_shapes, move_with_guides, order_shapes, own_axis_on_page};
pub(crate) use array::{ArrayGrid, Between, array_shapes};
pub(crate) use auto_size::{put_row, set_auto_size};
pub(crate) use autoconnect::autoconnect_join;
pub(crate) use behavior::shape_behavior;
pub(crate) use change::swapping_locked;
pub(crate) use clipboard::{back_on_page, copy_page, duplicate_shapes, duplicate_shapes_at, paste_shift};
pub(crate) use connect::row_glue::glue_end;
pub(crate) use connectors::{add_connector_above, exact_formula_cell, reconnect_connector};
pub(crate) use data::field_refs;
pub(crate) use diagram_copy::{
    block_on_page, drawn_ends, first_char_row, first_section_paints, gradient_first, name_in_summary, path_on_page, rgb_at, save_drawio_in_picture,
    turn_on_page, words_shown,
};
pub(crate) use distribute::{Along, Way, distribute_shapes, distribute_with_guides};
pub(crate) use group::tables;
pub(crate) use group::{group_shapes, split_apart, ungroup_shapes};
pub(crate) use hand::reset_connectors;
pub(crate) use jump_settings::set_line_jumps;
pub(crate) use line_ends::{end_in_frame, end_is_kept, move_kept_end, set_one_end, set_one_length};
pub(crate) use members::{direct_members, join_beside};
pub(crate) use page::page_add::add_page_like;
pub(crate) use page_fit::{
    Grown, ask_route_growth, begin_route_growth, end_route_growth, fit_routed, grown_so_far, note_routed_connectors, note_typing, shrink_pages,
};
pub(crate) use page_setup::{ScaleChoice, copy_setup, drawing_length_code, set_scale};
pub(crate) use pages::{add_background_page, delete_page, move_page, put_page_after, set_background};
pub(crate) use pin::{PinAt, Stays, pin_shapes};
pub(crate) use place::cell_units::{Length, give_unit, in_its_unit, kept_unit, said_unit, said_unit_at, units_of_page};
pub(crate) use place::new_units::give_page_units;
pub(crate) use placement::{LineEnd, size_shapes};
pub(crate) use refit::carry_own_points;
pub(crate) use refit::gesture::{tie_again, tie_again_but};
pub(crate) use refit::{MAX_LEFT_LISTED, MAX_OWN_POINT_ROWS, MAX_REFIT_MEMBERS, refit_groups};
pub(crate) use reroute::{MAX_CROSSING_POINT_ROWS, set_reroute};
pub(crate) use select::{LayerPick, Picked, TypeQuery, by_region, by_type, choices as select_choices};
pub(crate) use settle::{settle_pages, settle_pages_for_save};
pub(crate) use shapeops::only_path;
pub(crate) use shapeops::{share_of, share_text};
pub(crate) use shapes::{ShapesMoved, Sizing, delete_shapes_since, drop_shape_following, glued_connectors, move_shapes_held, resize_shape};
use std::sync::Arc;
pub(crate) use style::{set_connector_look, set_connector_route_style, set_connector_style, set_page_route_style, set_page_style};
pub(crate) use text::typing_target::{owner_at, typing_member, words_holder};
pub(crate) use text_block::{block_number, move_text_block, resize_text_block, rotate_text_block};
pub(crate) use text_box::add_text_box_above;
pub(crate) use text_edit::unfit_char;

use diacraft_doc::{CellAddr, CellEdit, CellWrite, DocError, Document, Owner, Shape, ShapeRef, SheetRef, WriteOrigin, WriteOutcome};

use crate::error::{EngineError, NotMade};
use crate::solutions::process::may_join::Refusal;
pub(crate) use arrange::{Kind as WriteKind, SAME_PLACE, Write};
pub(crate) use arrange::{angle_text, tidy_angle};
use behavior::behavior_tab;
pub(crate) use beside::{Beside, set_beside};
use change::change_copy;
use change::change_ids;
pub(crate) use clipboard::{
    FileTies, Pictures, carry_layers, check_cut, copy_parts, cut_copy, cut_remove, drop_on_page, paste_step, transfer_shapes,
};
use connect::autoconnect;
use connect::beside;
use connect::carried;
pub(crate) use connect::connector_glue;
pub(crate) use connect::connector_split;
pub(crate) use connect::connector_split::heal;
use connect::connectors;
use connect::end_style;
pub(crate) use connect::flow_point;
use connect::glue;
use connect::inner_point;
pub(crate) use connect::inner_point::own_way_out;
use connect::line_glue;
use connect::odg_glue;
pub(crate) use connect::odg_stand::{OdgStand, OdgStands};
pub(crate) use connect::pin_glue;
use connect::reverse;
use connect::slant_glue;
pub(crate) use connect::walkglue;
pub(crate) use connect::{of_master, one_point};
pub(crate) use connectors::along::connector_end;
pub(crate) use connectors::frame_cells as line_frame_cells;
pub(crate) use connectors::glue_place;
pub(crate) use connectors::{ImportedEnd, imported_connector, imported_line};
pub(crate) use container::ties;
use copy::clipboard;
use copy::diagram_copy;
use copy::external;
pub(crate) use copy::remap;
pub(crate) use data::arrival_numbers;
pub(crate) use data::data_linking;
pub(crate) use data::data_refresh;
use data::entry_names;
use data::link_page_ref;
pub(crate) use data::names;
use data::rename;
pub(crate) use data::row_names;
pub(crate) use diagram_copy::{background_colour, line_thickness, scene_refused};
pub(crate) use external::words::{Words, put_words};
pub(crate) use external::{external_centre, insert as insert_external, text_targets};
pub(crate) use fit_drawing::drawn_extent;
pub(crate) use fit_drawing::{draws_a_line as has_a_line, fit_around, plan_around};
pub(crate) use forget::{Leaving, forget_members, take_out_found};
pub(crate) use glue::{AT_POINT, place_moved_ends};
pub(crate) use group::empty::has_members;
pub(crate) use group::is_memberless_group;
use group::lift;
use group::local;
use group::member_flag;
pub(crate) use group::member_flag::{gives_members, mark_built};
use group::members;
pub(crate) use group::members::is_group;
use group::nested;
use group::refit;
pub(crate) use group::ungroup_takes_nothing_apart;
pub(crate) use jumps::MAX_WORK as MAX_JUMP_WORK;
pub(crate) use jumps::refresh as refresh_jumps;
pub(crate) use jumps::refresh_arrived as refresh_jumps_of_arrived;
pub(crate) use jumps::refresh_every as make_every_jump;
pub(crate) use jumps::refresh_order as refresh_jumps_of_order;
pub(crate) use jumps::{Crossed as CrossedJumps, Settings as JumpSettings, crossed_jumps, draws_only_jumps};
pub(crate) use label::{Anchored as LabelAnchor, LABEL_BACKGROUND, OF_THE_LINES, OF_THE_WORDS, UPRIGHT, follow_the_side, words_size, wrapped};
pub(crate) use label_line::{TurnedLabel, lay_along};
pub(crate) use landing::route_landed;
pub(crate) use local::{below, charge_all, localise_geometry, unlink_listed, unlink_trees, unlink_work};
pub(crate) use nested::{Tie, is_tie_to, retie, tie_members_of, tie_to_group, ties_to};
use page::auto_size;
use page::changed_shapes;
pub(crate) use page::counted_ids;
pub(crate) use page::drop_scale;
use page::fit_drawing;
pub(crate) use page::handwriting;
pub(crate) use page::off_page;
use page::page_fit;
pub(crate) use page::page_index;
use page::page_setup;
pub(crate) use page::page_sized;
use page::pages;
pub(crate) use page::subprocess;
pub(crate) use page_setup::set_size_with_origin;
use place::align_box;
use place::arrange;
use place::array;
use place::distribute;
use place::line_ends;
use place::pin;
use place::placement;
use place::scale;
use place::scan;
use place::select;
pub(crate) use read::{GluedPoints, Reader, evaluate_cell};
pub(crate) use remap::{freeze_refs_of, rewrite_refs, sheet_refs};
pub(crate) use rename::{Renames, Renaming, checked_name, held_by_a_peer, reads_as_another, reads_style, same_name};
use route::dragged;
pub(crate) use route::end_follow::{NewPath, follow_path, path_between_ends};
use route::hand;
use route::jump_settings;
use route::jumps;
use route::landing;
use route::line_end;
use route::line_route;
use route::obstacle;
pub(crate) use route::obstacle::HiddenLayers;
pub(crate) use route::obstacle::glued_on;
pub(crate) use route::obstacle::{MEMBERS, PLACEABLE, flags_of};
use route::obstacle_detour;
use route::reroute;
pub(crate) use route::routable;
use route::route_clear;
pub(crate) use route::route_scene;
use route::rows;
use route::style;
pub(crate) use scale::scale_members_of;
pub(crate) use scan::{Named, scan, scan_every};
pub(crate) use settle::{EditRoutes, GivenRoutes, draw_straight, follow_imported, route_given, route_imported};
pub(crate) use settle::{route_recalculated, route_recalculated_on_within, route_recalculated_pages, settle_cells_on_pages, settle_part_names};
pub(crate) use shapes::deleted_part::drop_markers;
use shapes::forget;
pub(crate) use shapes::{apply_membership, drop_asked, drop_picked, drop_shape_from, page_stats};
use sheet::read;
pub(crate) use sheet::settle;
use sheet::sheet_copy;
use sheet::sheet_follow;
use sheet::unpaged;
pub(crate) use style::{is_one_leg, path_style};
pub(crate) use text::hidden_letters;
use text::label;
use text::label_line;
pub(crate) use text::letter_language::give_letter_languages;
pub(crate) use text::links_follow;
use text::text_block;
use text::text_box;
pub(crate) use text::text_edit;
use text::text_edits;
pub(crate) use text::text_end;
pub(crate) use text::words_width;
pub(crate) use text_block::reading_direction;
pub(crate) use text_block::{TextExtent, texts_box};
pub(crate) use text_edit::{
    hidden_words, kept_over, master_text, replaced, set_text_at, set_text_range_at, set_texts_at, shown_parts, shown_text_view_at, shows_something,
    stored_parts, text_edit_refusal_at,
};
pub(crate) use text_edits::refuse_locked;

/// The farthest a coordinate or a size may be from the page's origin, in drawing units: past any page, short of overflowing arithmetic.
pub const MAX_COORD: f64 = 1.0e6;

/// The most characters of text one shape holds through `shape.set_text`.
pub const MAX_TEXT_CHARS: usize = 100_000;

/// Why an edit could not be made. Whatever the reason, the document is as it was (the caller edits a copy).
#[derive(Clone, PartialEq, Eq)]
pub struct Problem {
    /// Whether the fault is in what the caller asked (bad parameters), and not in the document's state.
    pub bad_params: bool,
    pub message: String,
    /// The built-in stencil whose master could not be had, which makes the error the one with the code `stencil_unavailable`.
    pub stencil_unavailable: Option<&'static str>,
    /// The built-in stencil whose file has not come yet, which makes the error the one with the code `not_loaded`.
    pub not_loaded: Option<&'static str>,
    /// Whether a recalculation passed its steps of the evaluator (`Problem::past_steps`), which makes the error [`EngineError::PastSteps`]: a preview says the page is too large to preview.
    pub past_steps: bool,
    /// Whether the drawing is too large for the type of file it was to be written as (`Problem::too_large`): a save then names a type that takes it.
    pub too_large: bool,
    /// The flow that BPMN forbids (`Problem::forbidden`), which makes the error [`EngineError::FlowForbidden`]: a program reads why, and between which shapes.
    pub(crate) forbidden: Option<Refusal>,
}

impl Problem {
    pub(crate) fn bad(message: impl Into<String>) -> Problem {
        Problem { bad_params: true, ..Problem::failed(message) }
    }

    pub(crate) fn failed(message: impl Into<String>) -> Problem {
        Problem {
            bad_params: false,
            message: message.into(),
            stencil_unavailable: None,
            not_loaded: None,
            past_steps: false,
            too_large: false,
            forbidden: None,
        }
    }

    /// The refusal of a recalculation that passed its steps of the evaluator. A change of the words changes what a person reads and nothing else: the kind tells it apart.
    pub(crate) fn past_steps() -> Problem {
        Problem { past_steps: true, ..Problem::failed("the page is too large to recalculate") }
    }

    /// The refusal of a drawing that is too large for a type of file: the kind tells it apart, as [`Problem::past_steps`]'s does.
    pub(crate) fn too_large(message: impl Into<String>) -> Problem {
        Problem { too_large: true, ..Problem::failed(message) }
    }

    /// The refusal of a flow that BPMN forbids, in the words a person reads.
    pub(crate) fn forbidden(refusal: Refusal) -> Problem {
        Problem { forbidden: Some(refusal), ..Problem::failed(refusal.reason.words()) }
    }

    /// Why the save `cmd` made no file, for it.
    pub(crate) fn into_not_made(self, cmd: &str) -> NotMade {
        let too_large = self.too_large;
        NotMade::of(self.into_engine(cmd), too_large)
    }

    /// The error a command `cmd` reports for it.
    pub fn into_engine(self, cmd: &str) -> EngineError {
        if let Some(stencil) = self.not_loaded {
            return crate::error::not_loaded(cmd, stencil, self.message);
        }
        if let Some(refusal) = self.forbidden {
            return crate::error::flow_forbidden(cmd, &refusal, self.message);
        }
        match self.stencil_unavailable {
            Some(stencil) => crate::error::stencil_unavailable(cmd, stencil, self.message),
            None if self.bad_params => crate::error::bad(cmd, self.message),
            None if self.past_steps => crate::error::past_steps(cmd, self.message),
            None => crate::error::failed(cmd, self.message),
        }
    }
}

/// `past_steps` and `forbidden` are written only when they are set: the Page Setup window writes a refusal out whole in its error.
impl std::fmt::Debug for Problem {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut shown = out.debug_struct("Problem");
        shown.field("bad_params", &self.bad_params).field("message", &self.message);
        shown.field("stencil_unavailable", &self.stencil_unavailable).field("not_loaded", &self.not_loaded);
        if self.past_steps {
            shown.field("past_steps", &self.past_steps);
        }
        if let Some(refusal) = &self.forbidden {
            shown.field("forbidden", refusal);
        }
        shown.finish()
    }
}

impl From<DocError> for Problem {
    fn from(error: DocError) -> Problem {
        Problem::failed(error.to_string())
    }
}

/// A coordinate or size that is a number and within [`MAX_COORD`].
pub(crate) fn checked(name: &str, value: f64) -> Result<f64, Problem> {
    if value.is_finite() && value.abs() <= MAX_COORD {
        Ok(value)
    } else {
        Err(Problem::bad(format!("`{name}` must be a number within {MAX_COORD} of the page's origin")))
    }
}

/// The page, which must be there.
pub(crate) fn require_page(doc: &Document, page: u32) -> Result<(), Problem> {
    doc.page(page).map(|_| ()).ok_or_else(|| Problem::bad(format!("there is no page {page}")))
}

/// The path of the shape `id` on a page, which must be there.
pub(crate) fn require_shape(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_page(doc, page)?;
    doc.find_shape(Owner::Page(page), id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))
}

/// [`require_shape`] asked of the session's index of the page ([`page_index`]), which reads the chunks an edit replaced and not the whole list: for the shape a command has just made.
pub(crate) fn require_shape_indexed(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_page(doc, page)?;
    page_index::find_shape(doc, page, id).ok_or_else(|| Problem::bad(format!("page {page} has no shape {id}")))
}

/// The shape with this `ID` on a page, or why there is none: for the commands that ask the engine about a shape before they edit it.
pub(super) fn require_shape_ref(doc: &Document, page: u32, id: u32) -> Result<ShapeRef, Problem> {
    require_shape(doc, page, id)
}

/// The page, to change.
pub(crate) fn page_mut(doc: &mut Document, page: u32) -> Option<&mut diacraft_doc::Page> {
    let at = doc.pages.iter().position(|p| p.id == page)?;
    doc.pages.get_mut(at).map(Arc::make_mut)
}

/// The shape at `path` on a page, to change: every `Arc` on the way is made unique first, so older copies of the document keep what they had.
pub(crate) fn shape_mut<'a>(doc: &'a mut Document, page: u32, path: &[u32]) -> Option<&'a mut Shape> {
    let at = doc.pages.iter().position(|p| p.id == page)?;
    let page = Arc::make_mut(doc.pages.get_mut(at)?);
    let (first, rest) = path.split_first()?;
    let mut shape = Arc::make_mut(page.shapes.get_mut(usize::try_from(*first).ok()?)?);
    for step in rest {
        shape = Arc::make_mut(shape.children.get_mut(usize::try_from(*step).ok()?)?);
    }
    Some(shape)
}

/// Writes cells as a drag in the window does (`WriteOrigin::Drawing`): all or nothing, and a cell a `GUARD` protects is an error and not a
/// silent skip (reports it to the caller). A length keeps the unit it shows in ([`in_its_unit`]).
pub(crate) fn write_cells(doc: &mut Document, writes: Vec<(SheetRef, CellAddr, CellEdit)>) -> Result<(), Problem> {
    let write = |(sheet, addr, edit)| {
        let edit = in_its_unit(doc, &sheet, &addr, edit);
        (sheet, CellWrite { addr, edit, origin: WriteOrigin::Drawing })
    };
    let batch = writes.into_iter().map(write).collect();
    let outcomes = doc.write_batch(batch)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("a cell of the shape is protected by GUARD and cannot be changed by a drag"));
    }
    Ok(())
}

/// Sets a length cell directly under `sheet`, the way a drag does: a cell whose formula is `BOUND(...)` or `SETATREF(...)` keeps it and
/// passes the number on, any other becomes a value of its own. A guarded cell is an error.
pub(crate) fn write_length(doc: &mut Document, sheet: &SheetRef, name: &str, value: f64) -> Result<(), Problem> {
    write_quantity(doc, sheet, name, &diacraft_units::Quantity::new(value, diacraft_units::Unit::Inch))
}

/// [`write_length`] for any quantity (an angle in radians, a flip's 0 or 1).
pub(crate) fn write_quantity(doc: &mut Document, sheet: &SheetRef, name: &str, quantity: &diacraft_units::Quantity) -> Result<(), Problem> {
    match diacraft_calc::write_value(doc, sheet, &CellAddr::direct(name), quantity, WriteOrigin::Drawing)? {
        WriteOutcome::Written => Ok(()),
        WriteOutcome::KeptGuarded | WriteOutcome::Skipped => {
            Err(Problem::failed(format!("`{name}` is protected by GUARD and cannot be changed by a drag")))
        }
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/draw/loops_cost.rs"]
mod loops_cost;

#[cfg(test)]
#[path = "../../../unit-tests/crates/engine/src/draw/route_cost.rs"]
mod route_cost;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/engine/src/draw/kani_proofs.rs"]
mod kani_proofs;
