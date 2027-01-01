//! Purchase Request: the content of the template `bpmn_purchase_request`, it.

use diacraft_i18n::nc_;

use super::{DATA_OBJECT, END_EVENT, EXCLUSIVE_GATEWAY, MANUAL_TASK, PoolRow, START_EVENT, Starter, USER_TASK, data, placed, sequence};

pub(super) static STARTER: Starter = Starter {
    id: "bpmn_purchase_request",
    shows: nc_!(
        "template.bpmn_purchase_request",
        "An employee needs an item and fills in a request. The manager reviews it. A request that is not approved ends there. An approved one goes to purchasing, who choose a supplier and place the order. The purchase order is kept for finance. When the item arrives, the employee checks the delivery, and finance pays the invoice against the purchase order."
    ),
    pools: &[PoolRow {
        name: nc_!("template.bpmn_purchase_request", "Company"),
        bottom: 1.05,
        lanes: &[
            (nc_!("template.bpmn_purchase_request", "Employee"), 1.6),
            (nc_!("template.bpmn_purchase_request", "Manager"), 1.6),
            (nc_!("template.bpmn_purchase_request", "Purchasing"), 1.6),
            (nc_!("template.bpmn_purchase_request", "Finance"), 1.6),
        ],
    }],
    elements: &[
        placed(START_EVENT, nc_!("template.bpmn_purchase_request", "Item needed"), 1.8, 6.65),
        placed(USER_TASK, nc_!("template.bpmn_purchase_request", "Fill in the request"), 2.85, 6.65),
        placed(USER_TASK, nc_!("template.bpmn_purchase_request", "Review the request"), 2.85, 5.05),
        placed(EXCLUSIVE_GATEWAY, nc_!("template.bpmn_purchase_request", "Approved?"), 4.25, 5.05),
        placed(END_EVENT, nc_!("template.bpmn_purchase_request", "Request declined"), 5.2, 6.65),
        placed(USER_TASK, nc_!("template.bpmn_purchase_request", "Choose a supplier"), 5.4, 3.45),
        placed(USER_TASK, nc_!("template.bpmn_purchase_request", "Place the order"), 6.9, 3.45),
        placed(DATA_OBJECT, nc_!("template.bpmn_purchase_request", "Purchase order"), 6.9, 1.95),
        placed(MANUAL_TASK, nc_!("template.bpmn_purchase_request", "Check the delivery"), 8.4, 6.65),
        placed(USER_TASK, nc_!("template.bpmn_purchase_request", "Pay the invoice"), 8.4, 1.95),
        placed(END_EVENT, nc_!("template.bpmn_purchase_request", "Invoice paid"), 9.8, 1.95),
    ],
    flows: &[
        sequence((1, 4), (2, 1), ""),
        sequence((2, 10), (3, 4), ""),
        sequence((3, 7), (4, 3), ""),
        sequence((4, 0), (5, 2), nc_!("template.bpmn_purchase_request", "No")),
        sequence((4, 1), (6, 4), nc_!("template.bpmn_purchase_request", "Yes")),
        sequence((6, 7), (7, 1), ""),
        sequence((7, 4), (9, 1), ""),
        sequence((9, 10), (10, 4), ""),
        sequence((10, 7), (11, 2), ""),
        data((7, 10), (8, 2)),
        data((8, 3), (10, 1)),
    ],
};
