//! Whose each field of [`UiState`] is, the window's or the drawing's, and the swap of two drawings that follows from it.
//!
//! **A field that is in no list does not compile**: say here whose it is. A drawing's field holds what is read, typed or open of the drawing; a window's holds a setting
//! or a place of the person, what the window drew, or a job that ends in the window. A state that holds both goes with the drawing and hands the person's part over.

use crate::state::UiState;

/// Writes [`swap`] from the names of the fields.
macro_rules! owners {
    (window: [$($window:ident),* $(,)?], drawing: [$($drawing:ident),* $(,)?], both: [$($both:ident),* $(,)?]) => {
        /// Swaps the drawing in `parked` with the one in `front`, the window's fields. The window's own stay in `front`.
        pub(super) fn swap(parked: &mut UiState, front: &mut UiState) {
            // Every field by its name and no `..`, so that a new one stops the build until it is in a list.
            let UiState { $($window: _,)* $($drawing: _,)* $($both: _,)* } = &*front;
            std::mem::swap(parked, front);
            $(std::mem::swap(&mut parked.$window, &mut front.$window);)*
            $(parked.$both.hand_over(&mut front.$both);)*
        }
    };
}

owners! {
    window: [
        // A setting or a place of the person.
        tab, ribbon_collapsed, shapes_collapsed, scaling, enable_autoconnect, select_partial, user_name, user_initials,
        status_bar, no_profile, language, handwriting,
        open_place, home_tab, recent_focus_first, recent_read, theme, org_auto_layout, ribbon_picks, report_run, offset_last, move_polar, licenses, connection_min_gap, new_screen_on_launch,
        collapse_search, screentip_style, other_tips_off, tip_keys_off, mac_keytips, options_dialog, new_page, splash, recent_colours,
        // Words on their way to the status bar.
        change_note, lock_note, follow_note, copy_note, points_note, page_cut_note, given_up,
        // One for the window: no drawing is switched while a dialog, a chooser or Presentation Mode is up.
        exec_depth, step_selection, logged_file_dialog, choosers, rules_import, org_jobs, system_copy, channel_keys_held, presentation, presentation_ask,
        // What the window shows or drew.
        backstage, ribbon_body, status_language_rect, fold_card, menu_was_open, mini, touch, scroll, glide, input_split, keytips, undo_list, quick_access, print, help, stencil_files, search,
        // The pictures of the galleries, the same for every drawing, and the preview, whose pictures are drawn in the faces the window was given.
        scheme_tiles, page_designs, org_styles, org_families, swimlane_pictures, callouts, theme_preview,
        // The width of the File view's column, measured for the language and fonts of the window.
        rail_labels,
    ],
    drawing: [
        // Which drawing it is, and what it says to show.
        generation, initial_blank, show_grid, show_rulers, show_guides, show_connection_points, show_page_breaks, windows_seen, seen_boxes,
        // The view in front, and the others (`drawing_views.rs`).
        page, views, canvas_rect, tab_scrolled_to, report, pictures, drawing_views,
        // The cell of a table chosen for typing, and whether the shapes selected hold a table.
        cells, table_look,
        // What was done last in the drawing, which Repeat does again.
        repeat,
        // What is read of the drawing, kept for its generation and revision.
        status_language, page_resize_label, page_reads, design, sketch, drawing_words, kept_verdicts, rule_rows, subprocess, resources_check, moving_boxes, data_graphics, container, swimlane, org, quick, shape_ops, points, palette,
        // What is open or read of the drawing, and what is typed for it.
        comments, held_follow, page_setup, tabs, layers, shape_data, link_data, refresh, sheet, find, info, external_data,
        // The dialogs of the drawing: none is open when a drawing is switched.
        select_by_type, protection, protect_document, define_styles, pattern_dialog, delete_pattern, behavior, repeat_plants, break_master, remove_pictures, org_arrange, text_dialog, snap_dialog, zoom_dialog, reports_dialog, ruler_grid, offset_dialog,
        align_shapes, fit_dialog, array, move_shapes, distribute, relayout, doc_properties, colors_dialog, theme_colours, data_graphic_item, data_graphic_edit, callout_fields,
        schedule_dialog, off_page_dialog, process_card, resources_card, documentation_card, scenario_card, scenario_deletion, icon_editor,
    ],
    // The simulation view ends when its drawing goes to the back (`features/simulation.rs`); the export of its results is the window's and goes to the drawing in front.
    both: [edit, panes, stencils, insert, proof, data, format, compare, simulation]
}
