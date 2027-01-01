//! Customer Complaint: the content of the template `bpmn_customer_complaint`, it.

use diacraft_i18n::nc_;

use super::End::{Element, Pool};
use super::{
    DATA_OBJECT, END_EVENT, INCLUSIVE_JOIN, INCLUSIVE_SPLIT, MANUAL_TASK, MESSAGE_START, PoolRow, SEND_TASK, Starter, USER_TASK, data, message,
    placed, sequence,
};

pub(super) static STARTER: Starter = Starter {
    id: "bpmn_customer_complaint",
    shows: nc_!(
        "template.bpmn_customer_complaint",
        "A customer complains about an item. Customer service logs the complaint, the warehouse inspects the item, and customer service agrees on a solution with the customer. The solution is a refund, a new item, or both. When everything agreed is done, customer service confirms the solution to the customer, files the complaint and closes the case."
    ),
    pools: &[
        PoolRow { name: nc_!("template.bpmn_customer_complaint", "Customer"), bottom: 6.3, lanes: &[("", 1.3)] },
        PoolRow {
            name: nc_!("template.bpmn_customer_complaint", "Company"),
            bottom: 1.1,
            lanes: &[
                (nc_!("template.bpmn_customer_complaint", "Customer service"), 3.1),
                (nc_!("template.bpmn_customer_complaint", "Warehouse"), 1.7),
            ],
        },
    ],
    elements: &[
        placed(MESSAGE_START, nc_!("template.bpmn_customer_complaint", "Complaint received"), 2.25, 4.65),
        placed(USER_TASK, nc_!("template.bpmn_customer_complaint", "Log the complaint"), 3.35, 4.65),
        placed(MANUAL_TASK, nc_!("template.bpmn_customer_complaint", "Inspect the item"), 3.35, 1.95),
        placed(USER_TASK, nc_!("template.bpmn_customer_complaint", "Agree on a solution"), 4.85, 4.65),
        placed(INCLUSIVE_SPLIT, "", 5.8, 4.65),
        placed(USER_TASK, nc_!("template.bpmn_customer_complaint", "Pay a refund"), 7.25, 4.65),
        placed(MANUAL_TASK, nc_!("template.bpmn_customer_complaint", "Ship a new item"), 7.25, 1.95),
        placed(INCLUSIVE_JOIN, "", 8.2, 4.65),
        placed(SEND_TASK, nc_!("template.bpmn_customer_complaint", "Confirm the solution"), 9.15, 4.65),
        placed(DATA_OBJECT, nc_!("template.bpmn_customer_complaint", "Complaint file"), 9.15, 3.5),
        placed(END_EVENT, nc_!("template.bpmn_customer_complaint", "Case closed"), 10.1, 4.65),
    ],
    flows: &[
        sequence((1, 4), (2, 1), ""),
        sequence((2, 10), (3, 4), ""),
        sequence((3, 7), (4, 10), ""),
        sequence((4, 7), (5, 3), ""),
        sequence((5, 1), (6, 1), nc_!("template.bpmn_customer_complaint", "Refund")),
        sequence((5, 2), (7, 1), nc_!("template.bpmn_customer_complaint", "New item")),
        sequence((6, 7), (8, 3), ""),
        sequence((7, 7), (8, 2), ""),
        sequence((8, 1), (9, 1), ""),
        sequence((9, 7), (11, 2), ""),
        message(Pool(0, 2), Element(1, 1), nc_!("template.bpmn_customer_complaint", "Complaint")),
        message(Element(4, 4), Pool(0, 6), nc_!("template.bpmn_customer_complaint", "Offer")),
        message(Element(9, 5), Pool(0, 13), nc_!("template.bpmn_customer_complaint", "Confirmation")),
        data((9, 10), (10, 2)),
    ],
};
