//! The Process tab.

use diacraft_i18n::n_;

use super::{Body, Ctl, NONE, PLUS, Slot, Tab, c, g, i};
use crate::window::icons::{Badge, Base};

const LINK_EXISTING: &[Ctl] = &[
    c("SubprocessBrowseToOtherDocument", i(Base::FolderOpen)).k("B").l(n_!("Browse to Other Document")).cmd("hyperlink.add"),
    c("SubprocessEditLink", i(Base::Link)).k("L").l(n_!("Edit Link")).cmd("window.hyperlinks"),
];
const CHECK_ITEMS: &[Ctl] = &[
    c("DiagramCheck", i(Base::Spelling)).l(n_!("Check Diagram")).cmd("window.checkDiagram"),
    c("RulesToCheck", i(Base::Gear)).k("R").l(n_!("Rules to Check")).cmd("process.rule_sets").menu(NONE).body(Body::RuleSets),
    c("RulesImportFrom", i(Base::FolderOpen)).k("M").l(n_!("Import Rules From")).cmd("process.import_rules").menu(NONE).body(Body::RuleSources),
];
const IGNORE_ITEMS: &[Ctl] = &[
    c("IgnoreThisIssue", i(Base::Eye)).l(n_!("Ignore This Issue")).cmd_with("window.ignoreIssue", r#"{"rule":false,"on":true}"#),
    c("IgnoreRule", i(Base::Eye)).l(n_!("Ignore Rule")).cmd_with("window.ignoreIssue", r#"{"rule":true,"on":true}"#),
    c("StopIgnoringThisIssue", i(Base::Eye)).l(n_!("Stop Ignoring This Issue")).cmd_with("window.ignoreIssue", r#"{"rule":false,"on":false}"#),
    c("StopIgnoringRule", i(Base::Eye)).l(n_!("Stop Ignoring Rule")).cmd_with("window.ignoreIssue", r#"{"rule":true,"on":false}"#),
    c("ShowIgnoredIssues", i(Base::Eye)).l(n_!("Show Ignored Issues")).cmd("window.showIgnoredIssues"),
];

pub(super) static PROCESS: Tab = Tab {
    id: "TabProcess",
    // i18n: The name of the tab with the tools for process diagrams.
    label: n_!("Process"),
    key: "P",
    groups: &[
        g(
            "GroupSubProcess",
            n_!("Subprocess"),
            true,
            i(Base::Pages),
            &[
                Slot::Big(c("SubprocessCreateNew", i(Base::Page).with(PLUS)).k("N").l(n_!("Create New")).cmd("process.create_subprocess")),
                Slot::Big(
                    c("SubprocessLinkToExisting", i(Base::Link))
                        .k("L")
                        .l(n_!("Link to Existing"))
                        .cmd("process.link_subprocess")
                        .menu(LINK_EXISTING)
                        .body(Body::SubprocessPages),
                ),
                Slot::Big(
                    c("SubprocessCreateFromSelection", i(Base::Select)).k("S").l(n_!("Create from Selection")).cmd("process.move_to_subprocess"),
                ),
            ],
        )
        .k("ZS"),
        g(
            "GroupDiagramValidation",
            n_!("Diagram Validation"),
            true,
            i(Base::Spelling),
            &[
                Slot::Big(c("DiagramCheckMenu", i(Base::Spelling)).k("D").l(n_!("Check Diagram")).cmd("window.checkDiagram").split(CHECK_ITEMS)),
                Slot::Big(c("IgnoreThisIssueMenu", i(Base::Eye)).k("I").g(n_!("Ignore This Issue")).menu(IGNORE_ITEMS)),
                Slot::Big(c("IssuesWindow", i(Base::Window)).k("W").l(n_!("Issues Window")).check().cmd_with("window.pane", r#"{"pane":"issues"}"#)),
            ],
        )
        .k("ZV"),
        g(
            "GroupBpmn",
            n_!("BPMN"),
            false,
            i(Base::TextBlock),
            &[
                Slot::Big(c("ProcessProperties", i(Base::TextBlock)).k("B").g(n_!("Process Properties")).cmd("window.processProperties")),
                Slot::Big(c("Resources", i(Base::Person)).k("U").g(n_!("Resources")).cmd("window.resources")),
            ],
        )
        .k("ZB"),
        g(
            "GroupSimulation",
            // i18n: Tries out a drawn process: tokens go through it and are counted.
            n_!("Simulation"),
            false,
            i(Base::Play),
            &[
                Slot::Big(c("SimulationView", i(Base::Chart)).k("V").g(n_!("Simulation View")).check().cmd("window.simulation")),
                // i18n: Starts the simulation of a process. While it goes on the button is Pause.
                Slot::Big(c("SimulationRun", i(Base::Play)).k("G").g(n_!("Run")).cmd_with("window.simulationRun", r#"{"action":"start"}"#)),
                // i18n: Ends the simulation of a process before its end. What it counted until then stays.
                Slot::Big(c("SimulationStop", i(Base::Stop)).k("H").g(n_!("Stop")).cmd_with("window.simulationRun", r#"{"action":"stop"}"#)),
                // i18n: Shows and hides the table with what a simulation counted and measured.
                Slot::Big(c("SimulationResults", i(Base::Table)).k("A").g(n_!("Results")).check().cmd("window.simulationResults")),
            ],
        )
        .k("ZM"),
        g(
            "GroupSharepointWorkflow",
            n_!("SharePoint Workflow"),
            true,
            i(Base::Globe),
            &[
                Slot::Stack(&[
                    c("SharePointWorkflowImport", i(Base::FolderOpen)).k("P").l(n_!("Import")),
                    // i18n: A button that writes data out for another program, and the name of a group of such buttons.
                    c("SharePointWorkflowExport", i(Base::Save)).k("E").l(n_!("Export")),
                ]),
                Slot::Stack(&[
                    c("CreateStageViewDiagram", i(Base::Page)).k("T").l(n_!("Stage Outline")),
                    c("CreateWorkflowDiagram", i(Base::Page)).k("O").l(n_!("Create Workflow")),
                ]),
            ],
        )
        .k("ZW"),
        g(
            "GroupExport",
            n_!("Export"),
            true,
            i(Base::Save),
            &[
                Slot::Big(c("ProcessDocument", i(Base::Book).with(Badge::Arrow)).k("C").l(n_!("Process Document")).cmd("window.processDocument")),
                // i18n: Word is the name of another program and stays as it is.
                Slot::Big(
                    c("ExportToWord", i(Base::Page).with(Badge::Arrow))
                        .k("R")
                        .l(n_!("Word"))
                        .cmd_with("window.processDocument", r#"{"type":"docx"}"#),
                ),
            ],
        )
        .k("ZE"),
    ],
};
