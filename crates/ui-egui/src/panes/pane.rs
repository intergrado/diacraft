//! A pane of the docks.

use diacraft_i18n::{context_text, n_, nc_, tc, tl};

/// A pane of the docks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    SizePosition,
    FormatShape,
    PanZoom,
    DrawingExplorer,
    /// The Shape Data window (`panes/shape_data.rs`).
    ShapeData,
    /// The Shape Data Sets window (`panes/shape_data_sets.rs`), which the Shape Data window's right-click menu opens.
    ShapeDataSets,
    /// The Comments pane (`features/comments.rs`).
    Comments,
    /// The Accessibility Assistant pane that Review, Accessibility, Check Accessibility opens (`panes/accessibility.rs`).
    Accessibility,
    /// The Issues pane that Process, Diagram Validation, Check Diagram opens (`panes/issues.rs`).
    Issues,
    /// The Help pane (`help.rs`), which the Help tab, F1 and `window.help` open.
    Help,
    /// The Compare pane (`features/compare.rs`), which Review, Compare, Compare Drawings opens.
    Compare,
    /// The Data Graphic Fields pane (`panes/data_graphic_fields.rs`), which Data, Show/Hide, Data Graphic Fields opens.
    DataGraphicFields,
    /// The External Data window (`external_data/`). It docks below the drawing at first, and the person's settings keep whether it does or docks at the right, so it is opened and closed
    /// through the window's own command ([`DiacraftApp::set_external_data_shown`](crate::app::DiacraftApp::set_external_data_shown)).
    ExternalData,
    /// The Refresh Conflicts pane (`refresh_conflicts.rs`), which a refresh that leaves conflicts opens.
    RefreshConflicts,
    /// The Simulation pane (`features/simulation/pane.rs`), which Process, Simulation, Simulation View opens with its view.
    Simulation,
    /// The Master Explorer (`panes/explorer/master_explorer.rs`), which the Developer tab's check box opens while a master's window is in front.
    MasterExplorer,
}

impl Pane {
    /// Every pane, in the order the View tab lists them (then Format Shape and Drawing Explorer, which other places open, Shape Data, which the Data tab and the shape's menu open, Shape Data Sets, which the Shape Data window's menu opens, Comments, which the Review tab and the title bar open, Accessibility, which the Review tab opens, Help, Compare, Data Graphic Fields and the External Data window, which the Data tab opens, Simulation, which the Process tab opens, and the Master Explorer, which the Developer tab opens).
    pub const ALL: [Pane; 16] = [
        Pane::SizePosition,
        Pane::FormatShape,
        Pane::PanZoom,
        Pane::DrawingExplorer,
        Pane::ShapeData,
        Pane::ShapeDataSets,
        Pane::Comments,
        Pane::Accessibility,
        Pane::Issues,
        Pane::Help,
        Pane::Compare,
        Pane::DataGraphicFields,
        Pane::ExternalData,
        Pane::RefreshConflicts,
        Pane::Simulation,
        Pane::MasterExplorer,
    ];

    /// The Compare pane's title for a comparison of organization data.
    pub(crate) const ORGANIZATION_COMPARISON: &'static str = n_!("Compare Organization Data");

    /// The word the window's commands and the elements of `ui.elements` call it.
    pub const fn word(self) -> &'static str {
        match self {
            Pane::SizePosition => "size_position",
            Pane::FormatShape => "format_shape",
            Pane::PanZoom => "pan_zoom",
            Pane::DrawingExplorer => "drawing_explorer",
            Pane::ShapeData => "shape_data",
            Pane::ShapeDataSets => "shape_data_sets",
            Pane::Comments => "comments",
            Pane::Accessibility => "accessibility",
            Pane::Issues => "issues",
            Pane::Help => "help",
            Pane::Compare => "compare",
            Pane::DataGraphicFields => "data_graphic_fields",
            Pane::ExternalData => "external_data",
            Pane::RefreshConflicts => "refresh_conflicts",
            Pane::Simulation => "simulation",
            Pane::MasterExplorer => "master_explorer",
        }
    }

    /// The pane's title in English, which the commands take and their refusals say. The window draws [`Pane::shown_title`].
    pub const fn title(self) -> &'static str {
        match self {
            Pane::SizePosition => nc_!("ribbon", "Size & Position"),
            Pane::FormatShape => nc_!("ribbon", "Format Shape"),
            Pane::PanZoom => nc_!("ribbon", "Pan & Zoom"),
            Pane::DrawingExplorer => nc_!("ribbon", "Drawing Explorer"),
            Pane::ShapeData => nc_!("ribbon", "Shape Data"),
            Pane::ShapeDataSets => n_!("Shape Data Sets"),
            Pane::Comments => nc_!("ribbon", "Comments"),
            Pane::Accessibility => n_!("Accessibility Assistant"),
            Pane::Issues => n_!("Issues"),
            Pane::Help => nc_!("ribbon", "Help"),
            Pane::Compare => nc_!("ribbon", "Compare"),
            Pane::DataGraphicFields => nc_!("ribbon", "Data Graphic Fields"),
            Pane::ExternalData => nc_!("ribbon", "External Data"),
            Pane::RefreshConflicts => n_!("Refresh Conflicts"),
            Pane::Simulation => nc_!("ribbon", "Simulation"),
            Pane::MasterExplorer => nc_!("ribbon", "Master Explorer"),
        }
    }

    /// The title in the window's language: the ribbon's words where the ribbon has the same title.
    pub(crate) fn shown_title(self) -> &'static str {
        context_text("ribbon", self.title())
    }

    /// What the button of the header's menu is called.
    pub(crate) fn options_words(self) -> String {
        tc!("ribbon", "{name} options").replace("{name}", self.shown_title())
    }

    /// What the close button of the pane is called.
    pub(crate) fn close_words(self) -> String {
        // i18n: The close button of a pane. {pane}: the pane's title.
        tl!("Close {pane}").replace("{pane}", self.shown_title())
    }

    /// Whether AutoFit is on at first for a pane that has it; `None` for one that has not.
    pub(crate) const fn first_fit(self) -> Option<bool> {
        match self {
            Pane::SizePosition => Some(true),
            Pane::ShapeData => Some(false),
            _ => None,
        }
    }

    /// Whether the pane shows what a command found, and nothing before one has run: at the start of the program it is closed.
    pub(crate) const fn shows_a_result(self) -> bool {
        matches!(self, Pane::Accessibility | Pane::Issues | Pane::Compare | Pane::RefreshConflicts | Pane::Simulation | Pane::MasterExplorer)
    }

    /// Whether the pane is a list, which uses all the width it gets. The others are boxes and buttons, which are not laid out wider than a person reads.
    pub(crate) const fn is_a_list(self) -> bool {
        matches!(
            self,
            Pane::DrawingExplorer
                | Pane::MasterExplorer
                | Pane::Comments
                | Pane::Accessibility
                | Pane::Issues
                | Pane::DataGraphicFields
                | Pane::RefreshConflicts
        )
    }

    /// The pane that is called `name`, by its word or its title, in any case.
    pub fn from_name(name: &str) -> Option<Pane> {
        let name = name.trim();
        Pane::ALL.into_iter().find(|p| p.word().eq_ignore_ascii_case(name) || p.title().eq_ignore_ascii_case(name))
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/panes/pane/tests.rs"]
mod tests;
