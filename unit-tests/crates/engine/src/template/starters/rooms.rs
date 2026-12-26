//! The column "Room" of the tables: how wide a name below a shape and a flow's text may be in any language, in inches, and how many lines a name may take.

/// For each process: its template, then for each element the width and the lines of the name below it, and for each flow the width of its text. No lines and no width where there is no such text.
pub(super) const ROOMS: [Rooms; 5] = [
    Rooms {
        id: "bpmn_purchase_request",
        names: &[(0.9, 2.0), (0.0, 0.0), (0.0, 0.0), (1.1, 1.0), (1.1, 2.0), (0.0, 0.0), (0.0, 0.0), (1.1, 2.0), (0.0, 0.0), (0.0, 0.0), (1.1, 2.0)],
        texts: &[0.0, 0.0, 0.0, 0.7, 1.25, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    },
    Rooms {
        id: "bpmn_employee_onboarding",
        names: &[
            (0.9, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.1, 2.0),
            (1.1, 2.0),
            (0.0, 0.0),
            (1.1, 2.0),
        ],
        texts: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0],
    },
    Rooms {
        id: "bpmn_help_desk_ticket",
        names: &[
            (1.0, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.5, 2.0),
            (1.1, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.1, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.1, 2.0),
        ],
        texts: &[0.0, 0.0, 0.0, 0.45, 0.65, 0.0, 0.0, 0.0, 0.9, 0.0, 1.5, 1.5, 0.0],
    },
    Rooms {
        id: "bpmn_leave_request",
        names: &[
            (0.8, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.1, 2.0),
            (0.0, 0.0),
            (1.1, 2.0),
            (0.0, 0.0),
            (1.1, 2.0),
            (0.0, 0.0),
            (1.1, 2.0),
            (1.1, 2.0),
            (1.0, 2.0),
            (0.0, 0.0),
            (0.0, 0.0),
            (1.1, 2.0),
        ],
        texts: &[0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.4, 0.0, 0.5, 0.0, 0.0, 0.0, 1.45, 1.15],
    },
    Rooms {
        id: "bpmn_customer_complaint",
        names: &[(1.1, 2.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (0.0, 0.0), (1.1, 1.0), (0.8, 2.0)],
        texts: &[0.0, 0.0, 0.0, 0.0, 0.65, 1.5, 0.0, 0.0, 0.0, 0.0, 1.35, 1.05, 1.05, 0.0],
    },
];

/// The room of the texts of one process.
pub(super) struct Rooms {
    pub(super) id: &'static str,
    pub(super) names: &'static [(f64, f64)],
    pub(super) texts: &'static [f64],
}
