//! Leave Request: the content of the template `bpmn_leave_request`, it.

use diacraft_i18n::nc_;

use super::End::Element;
use super::{
    END_EVENT, EVENT_GATEWAY, EXCLUSIVE_GATEWAY, MESSAGE_START, PoolRow, RECEIVE_TASK, SEND_TASK, START_EVENT, Starter, TIMER_EVENT, USER_TASK,
    message, placed, sequence,
};

pub(super) static STARTER: Starter = Starter {
    id: "bpmn_leave_request",
    shows: nc_!(
        "template.bpmn_leave_request",
        "An employee fills in a leave request and sends it to the manager, then waits for whichever comes first: the answer, or the end of 3 days. The manager checks the team calendar and sends an answer. When it is yes, the employee books the days off. When it is no, the request ends there. When no answer comes in 3 days, the employee asks HR to decide."
    ),
    pools: &[
        PoolRow { name: nc_!("template.bpmn_leave_request", "Employee"), bottom: 3.55, lanes: &[("", 3.6)] },
        PoolRow { name: nc_!("template.bpmn_leave_request", "Manager"), bottom: 1.35, lanes: &[("", 1.7)] },
    ],
    elements: &[
        placed(START_EVENT, nc_!("template.bpmn_leave_request", "Leave needed"), 1.75, 4.5),
        placed(USER_TASK, nc_!("template.bpmn_leave_request", "Fill in the leave request"), 2.7, 4.5),
        placed(SEND_TASK, nc_!("template.bpmn_leave_request", "Send the request"), 3.9, 4.5),
        placed(EVENT_GATEWAY, "", 5.0, 4.5),
        placed(TIMER_EVENT, nc_!("template.bpmn_leave_request", "3 days passed"), 6.15, 6.5),
        placed(USER_TASK, nc_!("template.bpmn_leave_request", "Ask HR to decide"), 7.35, 6.5),
        placed(END_EVENT, nc_!("template.bpmn_leave_request", "Passed to HR"), 8.75, 6.5),
        placed(RECEIVE_TASK, nc_!("template.bpmn_leave_request", "Get the answer"), 6.15, 4.5),
        placed(EXCLUSIVE_GATEWAY, nc_!("template.bpmn_leave_request", "Approved?"), 7.35, 4.5),
        placed(USER_TASK, nc_!("template.bpmn_leave_request", "Book the days off"), 8.95, 4.5),
        placed(END_EVENT, nc_!("template.bpmn_leave_request", "Leave booked"), 10.05, 4.5),
        placed(END_EVENT, nc_!("template.bpmn_leave_request", "Leave refused"), 8.75, 5.6),
        placed(MESSAGE_START, nc_!("template.bpmn_leave_request", "Request received"), 3.9, 2.3),
        placed(USER_TASK, nc_!("template.bpmn_leave_request", "Check the team calendar"), 4.95, 2.3),
        placed(SEND_TASK, nc_!("template.bpmn_leave_request", "Send the answer"), 6.15, 2.3),
        placed(END_EVENT, nc_!("template.bpmn_leave_request", "Answer sent"), 7.35, 2.3),
    ],
    flows: &[
        sequence((1, 4), (2, 1), ""),
        sequence((2, 7), (3, 1), ""),
        sequence((3, 7), (4, 3), ""),
        sequence((4, 0), (5, 2), ""),
        sequence((5, 4), (6, 1), ""),
        sequence((6, 7), (7, 2), ""),
        sequence((4, 1), (8, 1), ""),
        sequence((8, 7), (9, 3), ""),
        sequence((9, 1), (10, 1), nc_!("template.bpmn_leave_request", "Yes")),
        sequence((10, 7), (11, 2), ""),
        sequence((9, 0), (12, 2), nc_!("template.bpmn_leave_request", "No")),
        sequence((13, 4), (14, 1), ""),
        sequence((14, 7), (15, 1), ""),
        sequence((15, 7), (16, 2), ""),
        message(Element(3, 10), Element(13, 1), nc_!("template.bpmn_leave_request", "Request")),
        message(Element(15, 4), Element(8, 10), nc_!("template.bpmn_leave_request", "Answer")),
    ],
};
