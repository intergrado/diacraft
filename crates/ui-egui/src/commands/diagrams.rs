//! The window commands of diagram structures: containers, connection points, swimlanes, org charts and BPMN pages.

use diacraft_engine::Result;
use serde_json::{Map, Value};

use super::{UiCommand, flag, optional_text, optional_whole, optional_wholes};
use crate::app::DiacraftApp;

/// The most activities one call of `window.resources` names.
const MAX_ACTIVITIES: usize = 4_096;

/// Containers and connection points.
pub(super) const CONTAINER_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.containerAdd",
        label: "Add Container",
        menu: &["Insert", "Diagram Parts", "Container"],
        shortcut: None,
        params: "style: text, optional, one of the ids container.styles lists (default strip). The container goes round the shapes selected \
                 and holds them. With none selected, an empty one is dropped in the middle of the view. The container it makes is selected",
    },
    UiCommand {
        id: "window.containerDo",
        label: "Container",
        menu: &["Container Format"],
        shortcut: None,
        params: "op: text, what to do to the containers selected (add_member and remove_member: to the shapes selected): style, heading, margin, fit, auto_resize, \
                 lock, disband, select_contents, add_member or remove_member; value: text, optional, what the operation takes. A style id (style), top or right \
                 or bottom or left or rotate (heading), none or narrow or medium or wide or inches (margin), none or expand or fit (auto_resize)",
    },
    UiCommand {
        id: "window.connectionPointsDo",
        label: "Double or Halve Connection Points",
        menu: &["Home", "Tools"],
        shortcut: None,
        params: "action: text, double or halve (the engine's `shape.connection_points`). Double adds a point in the middle of each portion of the edge and moves \
                 no existing point. Halve takes away the points of the last doubling and never an original point; target: text, optional, pointer, all or menu. \
                 Pointer, the default, is the edge under the pointer, else every edge of the shapes selected, as Ctrl+Alt+K and Ctrl+Alt+Shift+K do. All is \
                 every edge of the shapes selected, as the ribbon's rows do. Menu is the edge at the right click that opened the menu, else every edge, as the \
                 right-click rows do. It is refused in words when it would change nothing (the rows are greyed then), and the status bar says what changed",
    },
    UiCommand {
        id: "window.connectionMinGap",
        label: "Minimum Distance Between Doubled Connection Points",
        menu: &["File", "Options", "Advanced"],
        shortcut: None,
        params: "inches: number, paper inches from 0.01 to 2 (0.254 mm to 50.8 mm), the least distance between the points a doubling makes. An edge whose added points would be closer is not doubled. It is the \
                 program-wide setting, 3 mm at first, saved with the person's settings and no edit of the drawing. It is sent as `min_gap` with every doubling and read for every enabled state (File, Options, Advanced)",
    },
];

/// Swimlanes and org charts.
pub(super) const SWIMLANE_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.swimlaneDo",
        label: "Swimlanes",
        menu: &["Cross-Functional Flowchart"],
        shortcut: None,
        params: "op: text, what to do to the lane, the phase or the structure selected, or to the page's first structure with none selected. It is insert (a swimlane before or after the lane selected, or at the end), separator \
                 (splits the phase selected, or the last), orientation or direction. Direction runs the structure from the left or the right (`swimlane.direction`, one undo step \"Change Direction\"). It may be rotate_label, \
                 earlier or later (the lane selected moves one place), or style, the Style gallery's look on the structure (`swimlane.style`, one undo step \"Apply Style\"); value: text, optional. It is before or after \
                 (insert), horizontal or vertical (orientation), left_to_right or right_to_left (direction) or one of the Style gallery's ids, such as no-fill-1 or side-fill-2 (style). The lane or phase it adds is selected",
    },
    UiCommand {
        id: "window.orgChartDo",
        label: "Org Chart",
        menu: &["Org Chart"],
        shortcut: None,
        params: "op: text, what the Org Chart tab does: layout, relayout, style, family, arrange, picture, picture_delete, picture_hide, export or pictures; value: text, optional, what the operation takes. One of the six layouts of \
                 orgchart.layout (layout), default or an id of orgchart.styles (style), an id of orgchart.change_family (family), or horizontal, vertical_right, vertical_left or inherit (arrange, to the position \
                 selected); path: text, optional, the picture file (picture, to the position selected), the workbook or CSV file to write (export, a name with no type gets .xlsx) or the folder of pictures \
                 (pictures). Without it a person's click shows the file chooser, and a program's call is refused in words. Export in a browser with no dialog to name a file downloads it. Export writes every page, and the other operations act on the page on view",
    },
    UiCommand {
        id: "window.orgChartAutoLayout",
        label: "Apply Automatic Layouts to Shape Styles",
        menu: &["Org Chart", "Shapes", "Change Style"],
        shortcut: None,
        params: "on: true or false, and without it the mark is turned. Checked, a family chosen in Change Style is laid out again as a second undo step, Layout, after Apply Style, \
                 and cleared, every position keeps its centre. The mark is the window's own (provisional), checked when the window opens",
    },
];

/// The page's own data of a BPMN page.
pub(super) const BPMN_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.processDocument",
        label: "Process Document",
        menu: &["Process", "Export"],
        shortcut: None,
        params: "close: true closes the card without writing anything. Opens a card with the title and subtitle, the pages, what to tell about each, the order, the diagram options, the table of contents and the file type (the paper for a PDF or a Word document), \
             filled from `process.document_options`. Save keeps the choices in the drawing as one step when the tick is on and they differ from the kept ones (`process.document_set`), asks for the file's name and writes the file with `process.document`. A program \
             writes the file with that command and needs no card; type: text, optional. html, pdf or docx, the type of file the card opens with. The browser version writes no docx",
    },
    UiCommand {
        id: "window.processProperties",
        label: "Process Properties",
        menu: &["Process", "BPMN"],
        shortcut: None,
        params: "page: whole number, optional, the id of the page (default: the page on view). Opens a card with the page's name, version, author and description, in that order; close: true closes the card without \
             writing anything. OK writes what the card changed as one step Process Properties (`page.rename` and `bpmn.process_set`), and nothing when nothing changed. A name that another page has is refused under its box \
             and the card stays open. Escape and Cancel change nothing. A program sets the values with those two commands and needs no card",
    },
    UiCommand {
        id: "window.resources",
        label: "Resources",
        menu: &["Process", "BPMN"],
        shortcut: None,
        params: "ids: array of whole numbers, optional, the activities, at most 4,096. Without ids, opens the card of the drawing's list of roles and entities, where Add, Rename, Kind and Delete are each one undo step. With ids, opens \
             the card of those activities, where OK writes the names ticked and unticked as one step Shape Data (`bpmn.raci_set`), and nothing when nothing changed. A shape that is no activity refuses the call and no card opens. A program \
             sets the list with `bpmn.resource_add` and the roles with `bpmn.raci_set` and needs no card; page: whole number, optional, the id of the page of the activities (default: the page on view); close: true closes the card without writing anything",
    },
    UiCommand {
        id: "window.documentation",
        label: "Documentation",
        menu: &["Process", "BPMN"],
        shortcut: None,
        params: "id: whole number, optional, the shape, a BPMN element, a flow or a lane, whose documentation the card holds (without it the description of the page); page: whole number, optional, the id of the page (default: the page on view). Opens a card with \
             the text in a box of several lines and the text read as Markdown beside it, or below it in a narrow window. OK and Ctrl+Enter write a changed text as one step Shape Data (`shapedata.set`, for a page `bpmn.process_set`), and nothing when nothing \
             changed. Enter starts a new line in the box. Escape and Cancel change nothing. A shape with no documentation refuses the call and no card opens. A program reads the text with `bpmn.documentation` and sets it with those commands; close: \
             true closes the card without writing anything",
    },
];

/// The view in which a process is checked and run.
pub(super) const SIMULATION_ROWS: &[UiCommand] = &[
    UiCommand {
        id: "window.simulation",
        label: "Simulation View",
        menu: &["Process", "Simulation"],
        shortcut: None,
        params: "on: true or false, optional, and without it the view is turned the other way. The view checks and runs the process on the page on view, with its pane at the side. With true and the view on already, \
                 it takes the page on view now. While it is on, the drawing cannot be changed: each command that would is refused with \"Close the simulation view to change the drawing.\" The commands simulation.*, \
                 the list of resources, Undo, Redo, saving, printing, exporting, opening and closing run as ever. Another drawing, a page that is gone and Presentation Mode end the view, and the view ends a run that goes \
                 on. Opening it changes nothing in the drawing",
    },
    UiCommand {
        id: "window.simulationRun",
        label: "Run Simulation",
        menu: &["Process", "Simulation"],
        shortcut: None,
        params: "action: text, start, pause or stop. Start makes a run of the page with the scenario and the level that the pane shows, or lets a run that is held go on. It is refused with the first finding that \
                 stops a run. Pause holds the run, and Stop ends it where it is. The results of a run that has ended stand until the next run or the end of the view. The run goes on between two frames of the window, and \
                 the simulation part of window.state tells how far it is. simulation.run gives a program the same results in one call. The view must be on",
    },
    UiCommand {
        id: "window.simulationPace",
        label: "Simulation Pace",
        menu: &["Process", "Simulation"],
        shortcut: None,
        params: "watch: true or false, optional. True watches the run slowly so that a person can follow it, and false runs it as fast as it can; \
                 speed: whole number, optional, the seconds of the run in each second of watching: 1, 5, 15, 60, 300, 900, 3600, 14400, 86400, 604800, 2592000 or \
                 31536000, and any other is refused; dots: true or false, optional, whether tokens are seen to move along the flows while the run is watched. What is \
                 not given stays. The answer holds the three values as they then are. It changes nothing in the drawing. The view must be on",
    },
    UiCommand {
        id: "window.simulationResults",
        label: "Simulation Results",
        menu: &["Process", "Simulation"],
        shortcut: None,
        params: "shown: true or false, optional, and without it the results are turned the other way, or shown when a table or a sort is asked for. They show what the last run came to, below the drawing. The view must be on; \
                 table: text, optional, the table to put in front: processes, elements, resources or run. There is a table of resources at level 3. Without it the table stays; \
                 sort: text or null, optional, the name of a column of the table in front, such as Waiting, average. With null the rows are in the order of the process again. Without it the sort stays; \
                 descending: true or false, optional, and without it the sort runs up. It goes with sort, or turns the sort that the table has",
    },
    UiCommand {
        id: "window.scenarioSettings",
        label: "Scenario Settings",
        menu: &["Process", "Simulation"],
        shortcut: None,
        params: "scenario: text, optional, the id of the scenario (default the one the Simulation pane shows, else the first that holds no results of a run). Opens a card with the name, description, author, version, start, duration, \
                 warm-up, time unit, currency, seed and replications of the scenario. OK writes what the card changed as one step (`simulation.scenario_set`), and nothing when nothing changed. A box that breaks a rule is refused \
                 under it and the card stays open. Escape and Cancel change nothing. A program sets the values with `simulation.scenario_set` and needs no card; close: true to close the card without writing anything",
    },
];

impl DiacraftApp {
    /// Whether the diagram structure command `id` can run now, and if not why; `None` for an id of another area.
    pub(super) fn diagrams_enabled(&self, id: &str) -> Option<std::result::Result<(), String>> {
        Some(match id {
            // The containers: one is added anywhere there is a drawing; the rest act on the shapes selected (`features/container.rs`).
            "window.containerAdd" => self.command_enabled("container.add"),
            // Doubling and halving connection points (`edit/connectors/conn_edges.rs`): a command with no action named can run when a doubling or a halving of every edge of the shapes selected can; the
            // controls and the keys ask with their action (`connection_verdict_for`).
            "window.connectionPointsDo" => self.connection_verdict_any(),
            // The swimlanes: the page on view has a structure of lanes (`features/swimlane.rs`).
            "window.swimlaneDo" => self.swimlane_verdict(),
            "window.containerDo" => self.container_verdict(),
            // The Org Chart tab (`features/org.rs`): where there is a chart.
            "window.orgChartDo" => self.command_enabled("orgchart.relayout"),
            // Change Style's check item: where the gallery is (a drawing open, a page with no position too).
            "window.orgChartAutoLayout" => self.command_enabled("orgchart.change_family"),
            // Process, Export, Process Document: the card opens wherever the report can be written (`features/process_document.rs`).
            "window.processDocument" => self.command_enabled("process.document"),
            // Process, BPMN, Process Properties: the card opens wherever there is a drawing (`features/process_properties.rs`).
            "window.processProperties" => self.drawing_verdict(),
            // Process, BPMN, Resources: the card opens wherever there is a drawing (`features/resources.rs`).
            "window.resources" => self.drawing_verdict(),
            // Edit Documentation...: the card opens wherever there is a drawing (`features/documentation.rs`).
            "window.documentation" => self.drawing_verdict(),
            // Process, Simulation, the settings of a scenario: the card opens wherever there is a drawing (`features/simulation/scenario.rs`).
            "window.scenarioSettings" => self.drawing_verdict(),
            // Process, Simulation (`features/simulation/commands.rs`).
            "window.simulation" | "window.simulationRun" | "window.simulationPace" | "window.simulationResults" => self.simulation_enabled(id),
            _ => return None,
        })
    }

    /// Whether `window.swimlaneDo` can run: the page has swimlanes.
    fn swimlane_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("swimlane.info")?;
        if self.swimlane_present() { Ok(()) } else { Err("the page has no swimlanes".to_owned()) }
    }

    /// Whether `window.containerDo` can run: the drawing takes `container.info` and a shape is selected.
    fn container_verdict(&self) -> std::result::Result<(), String> {
        self.command_enabled("container.info")?;
        if self.ui.edit.selection().is_empty() { Err("nothing is selected".to_owned()) } else { Ok(()) }
    }

    /// Runs the diagram structure command `id`; `None` for an id of another area.
    pub(super) fn diagrams_command(&mut self, id: &str, p: &Map<String, Value>) -> Result<Option<Value>> {
        match id {
            "window.containerAdd" | "window.containerDo" => self.container_window_command(id, p)?,
            "window.connectionPointsDo" => self.connection_points_window_command(p)?,
            "window.connectionMinGap" => self.connection_min_gap_command(p)?,
            "window.swimlaneDo" => self.swimlane_window_command(id, p)?,
            "window.orgChartDo" => self.org_window_command(p)?,
            // Change Style's Apply Automatic Layouts to Shape Styles: the window's own mark (`features/org.rs`).
            "window.orgChartAutoLayout" => self.ui.org_auto_layout = flag(id, p, "on")?.unwrap_or(!self.ui.org_auto_layout),
            "window.processDocument" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_process_document_card();
                } else {
                    self.open_process_document_card(optional_text(id, p, "type")?)?;
                }
            }
            "window.processProperties" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_process_card();
                } else {
                    let page = optional_whole(id, p, "page")?;
                    self.open_process_card(page)?;
                }
            }
            "window.resources" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_resources_card();
                } else {
                    let ids = optional_wholes(id, p, "ids", MAX_ACTIVITIES)?;
                    let page = optional_whole(id, p, "page")?;
                    self.open_resources_card(ids, page)?;
                }
            }
            "window.documentation" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_documentation_card();
                } else {
                    let shape = optional_whole(id, p, "id")?;
                    let page = optional_whole(id, p, "page")?;
                    self.open_documentation_card(shape, page)?;
                }
            }
            "window.scenarioSettings" => {
                if flag(id, p, "close")?.unwrap_or(false) {
                    self.close_scenario_card();
                } else {
                    let scenario = optional_text(id, p, "scenario")?;
                    self.open_scenario_card(scenario)?;
                }
            }
            "window.simulation" | "window.simulationRun" | "window.simulationResults" => self.simulation_command(id, p)?,
            "window.simulationPace" => return self.simulation_pace_command(id, p).map(Some),
            _ => return Ok(None),
        }
        Ok(Some(self.window_state()))
    }
}
