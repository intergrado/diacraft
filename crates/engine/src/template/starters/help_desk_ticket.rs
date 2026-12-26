//! Help Desk Ticket: the content of the template `bpmn_help_desk_ticket`, it.

use diacraft_i18n::nc_;

use super::End::{Element, Pool};
use super::{
    BOUNDARY_TIMER, DATA_STORE, END_EVENT, EXCLUSIVE_GATEWAY, ElementRow, MESSAGE_START, PoolRow, SEND_TASK, Starter, USER_TASK, data, message,
    placed, sequence,
};

pub(super) static STARTER: Starter = Starter {
    id: "bpmn_help_desk_ticket",
    shows: nc_!(
        "template.bpmn_help_desk_ticket",
        "An employee reports a problem. A support agent logs a ticket and looks for a known fix in the knowledge base. A known fix is sent at once. When there is none, a specialist finds the cause, and the agent then sends the fix. If the cause takes more than 4 hours to find, the team lead is told while the specialist goes on working. The ticket is closed when the fix is sent."
    ),
    pools: &[
        PoolRow { name: nc_!("template.bpmn_help_desk_ticket", "Employee"), bottom: 6.5, lanes: &[("", 1.3)] },
        PoolRow {
            name: nc_!("template.bpmn_help_desk_ticket", "IT support"),
            bottom: 0.9,
            lanes: &[(nc_!("template.bpmn_help_desk_ticket", "Specialist"), 3.35), (nc_!("template.bpmn_help_desk_ticket", "Support agent"), 1.85)],
        },
    ],
    elements: &[
        placed(MESSAGE_START, nc_!("template.bpmn_help_desk_ticket", "Problem reported"), 2.25, 1.75),
        placed(USER_TASK, nc_!("template.bpmn_help_desk_ticket", "Log the ticket"), 3.3, 1.75),
        placed(USER_TASK, nc_!("template.bpmn_help_desk_ticket", "Look for a known fix"), 4.5, 1.75),
        placed(DATA_STORE, nc_!("template.bpmn_help_desk_ticket", "Knowledge base"), 3.3, 3.5),
        placed(EXCLUSIVE_GATEWAY, nc_!("template.bpmn_help_desk_ticket", "Fix found?"), 5.7, 1.75),
        placed(USER_TASK, nc_!("template.bpmn_help_desk_ticket", "Find the cause"), 5.7, 3.35),
        ElementRow { attach: Some((6, "top")), ..placed(BOUNDARY_TIMER, "", 5.7, 3.8) },
        placed(USER_TASK, nc_!("template.bpmn_help_desk_ticket", "Tell the team lead"), 5.7, 5.45),
        placed(END_EVENT, nc_!("template.bpmn_help_desk_ticket", "Team lead informed"), 6.8, 5.45),
        placed(SEND_TASK, nc_!("template.bpmn_help_desk_ticket", "Send the fix"), 7.2, 1.75),
        placed(USER_TASK, nc_!("template.bpmn_help_desk_ticket", "Close the ticket"), 8.55, 1.75),
        placed(END_EVENT, nc_!("template.bpmn_help_desk_ticket", "Ticket closed"), 9.85, 1.75),
    ],
    flows: &[
        sequence((1, 4), (2, 1), ""),
        sequence((2, 7), (3, 1), ""),
        sequence((3, 7), (5, 3), ""),
        sequence((5, 1), (10, 1), nc_!("template.bpmn_help_desk_ticket", "Yes")),
        sequence((5, 0), (6, 10), nc_!("template.bpmn_help_desk_ticket", "No")),
        sequence((6, 7), (10, 3), ""),
        sequence((10, 7), (11, 1), ""),
        sequence((11, 7), (12, 2), ""),
        sequence((7, 1), (8, 10), nc_!("template.bpmn_help_desk_ticket", "After 4 hours")),
        sequence((8, 7), (9, 2), ""),
        message(Pool(0, 2), Element(1, 1), nc_!("template.bpmn_help_desk_ticket", "Problem")),
        message(Element(10, 5), Pool(0, 10), nc_!("template.bpmn_help_desk_ticket", "Fix")),
        data((4, 1), (3, 4)),
    ],
};
