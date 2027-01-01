//! Employee Onboarding: the content of the template `bpmn_employee_onboarding`, it.

use diacraft_i18n::nc_;

use super::{
    DATA_OBJECT, END_EVENT, MANUAL_TASK, PARALLEL_JOIN, PARALLEL_SPLIT, PoolRow, START_EVENT, Starter, TIMER_EVENT, USER_TASK, data, placed, sequence,
};

pub(super) static STARTER: Starter = Starter {
    id: "bpmn_employee_onboarding",
    shows: nc_!(
        "template.bpmn_employee_onboarding",
        "A person has accepted an offer, and HR prepares the contract. Three things then happen side by side: IT sets up a computer, HR sets up payroll, and the manager plans the first week. When all three are done, HR welcomes the new employee and fills in the onboarding checklist. After 30 days the manager reviews the first month."
    ),
    pools: &[PoolRow {
        name: nc_!("template.bpmn_employee_onboarding", "Company"),
        bottom: 1.4,
        lanes: &[
            (nc_!("template.bpmn_employee_onboarding", "IT"), 1.9),
            (nc_!("template.bpmn_employee_onboarding", "HR"), 1.9),
            (nc_!("template.bpmn_employee_onboarding", "Manager"), 1.9),
        ],
    }],
    elements: &[
        placed(START_EVENT, nc_!("template.bpmn_employee_onboarding", "Offer accepted"), 1.8, 4.25),
        placed(USER_TASK, nc_!("template.bpmn_employee_onboarding", "Prepare the contract"), 2.85, 4.25),
        placed(PARALLEL_SPLIT, "", 3.9, 4.25),
        placed(USER_TASK, nc_!("template.bpmn_employee_onboarding", "Set up a computer"), 5.05, 6.15),
        placed(USER_TASK, nc_!("template.bpmn_employee_onboarding", "Set up payroll"), 5.05, 4.25),
        placed(USER_TASK, nc_!("template.bpmn_employee_onboarding", "Plan the first week"), 5.05, 2.35),
        placed(PARALLEL_JOIN, "", 6.2, 4.25),
        placed(MANUAL_TASK, nc_!("template.bpmn_employee_onboarding", "Welcome the new employee"), 7.3, 4.25),
        placed(DATA_OBJECT, nc_!("template.bpmn_employee_onboarding", "Onboarding checklist"), 8.75, 4.25),
        placed(TIMER_EVENT, nc_!("template.bpmn_employee_onboarding", "After 30 days"), 7.3, 2.35),
        placed(USER_TASK, nc_!("template.bpmn_employee_onboarding", "Review the first month"), 8.55, 2.35),
        placed(END_EVENT, nc_!("template.bpmn_employee_onboarding", "Onboarding complete"), 9.9, 2.35),
    ],
    flows: &[
        sequence((1, 4), (2, 1), ""),
        sequence((2, 7), (3, 3), ""),
        sequence((3, 0), (4, 1), ""),
        sequence((3, 1), (5, 1), ""),
        sequence((3, 2), (6, 1), ""),
        sequence((4, 7), (7, 0), ""),
        sequence((5, 7), (7, 3), ""),
        sequence((6, 7), (7, 2), ""),
        sequence((7, 1), (8, 1), ""),
        sequence((8, 10), (10, 1), ""),
        sequence((10, 4), (11, 1), ""),
        sequence((11, 7), (12, 2), ""),
        data((8, 7), (9, 0)),
    ],
};
