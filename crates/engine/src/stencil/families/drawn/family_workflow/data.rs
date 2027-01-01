//! The masters of the twelve workflow stencils as data: what the fields M1 to M15 and M18 of `/{department,department-3d,work-flow-objects,
//! work-flow-objects-3d,work-flow-steps,work-flow-steps-3d,workflow-actions,workflow-actions-classic,workflow-conditions,workflow-conditions-classic,
//! workflow-stages-and-steps,workflow-terminators-classic}.md` give of each, one entry a master in the spec's own order (DiaCraft's). **Written from the specs by a script and read through by hand**;
//! the vectors of M20 are a second reading of the same files, held by the tests.

use super::glyphs::Glyph;
use super::pictures::Art;
use super::spec::{Def, Kind, Mark, MenuRow, menu};
use crate::stencil::{Point, pt};

static P1: [Point; 4] = [pt(0.0, 0.5, 1.0, 0.0), pt(0.5, 0.0, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0), pt(0.5, 1.0, 0.0, -1.0)];
static P2: [Point; 4] = [pt(0.0, 0.5, 1.0, 0.0), pt(0.595, 0.0, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0), pt(0.595, 1.0, 0.0, -1.0)];
static P3: [Point; 4] = [pt(0.0, 0.5, 1.0, 0.0), pt(1.0, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, 1.0), pt(0.5, 1.0, 0.0, -1.0)];
static P4: [Point; 4] = [pt(0.0, 0.5, 1.0, 0.0), pt(0.0, 0.5, 1.0, 0.0), pt(0.5, 0.0, 0.0, 1.0), pt(0.5, 1.0, 0.0, -1.0)];
static P5: [Point; 4] = [pt(0.0, 0.5, 1.0, 0.0), pt(0.581, 0.0, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0), pt(0.581, 1.0, 0.0, -1.0)];
static P6: [Point; 4] = [pt(0.0, 0.5, 1.0, 0.0), pt(1.0, 0.5, -1.0, 0.0), pt(0.5, 1.0, 0.0, -1.0), pt(0.5, 0.0, 0.0, 1.0)];
static P7: [Point; 2] = [pt(0.0, 0.5, 1.0, 0.0), pt(1.0, 0.5, -1.0, 0.0)];
static P8: [Point; 4] = [pt(0.739, 0.939, 0.0, -1.0), pt(0.0, 0.5, 1.0, 0.0), pt(0.739, 0.061, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0)];
static P9: [Point; 4] = [pt(0.261, 0.939, 0.0, -1.0), pt(0.0, 0.5, 1.0, 0.0), pt(0.261, 0.061, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0)];
static P10: [Point; 3] = [pt(0.0, 0.5, 1.0, 0.0), pt(0.5, 0.5, 0.0, 1.0), pt(1.0, 0.5, -1.0, 0.0)];
static P11: [Point; 4] = [pt(0.5, 0.0, 0.0, 1.0), pt(0.5, 1.0, 0.0, -1.0), pt(0.0, 0.5, 1.0, 0.0), pt(1.0, 0.5, -1.0, 0.0)];

static M1: [MenuRow; 4] = [
    menu("Row_1", "Task Settings", false, false, true),
    menu("Row_2", "Task Outcome", false, false, true),
    menu("Row_3", "Task Item ID", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M2: [MenuRow; 3] = [
    menu("Row_1", "Process Settings", false, false, true),
    menu("Row_2", "Process Outcome", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M3: [MenuRow; 2] = [menu("Row_1", "Email", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M4: [MenuRow; 2] = [menu("Row_1", "Comment", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M5: [MenuRow; 2] = [menu("Row_1", "Message", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M6: [MenuRow; 3] = [
    menu("Row_1", "Item", false, false, true),
    menu("Row_2", "Output Variable", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M7: [MenuRow; 2] = [menu("Row_1", "Item", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M8: [MenuRow; 3] =
    [menu("Row_1", "Field", false, false, true), menu("Row_2", "Value", false, false, true), menu("Row_3", "Properties...", true, true, true)];
static M9: [MenuRow; 3] =
    [menu("Row_1", "Document", false, false, true), menu("Row_2", "Library", false, false, true), menu("Row_3", "Properties...", true, true, true)];
static M10: [MenuRow; 3] =
    [menu("Row_1", "Item", false, false, true), menu("Row_2", "Comment", false, false, true), menu("Row_3", "Properties...", true, true, true)];
static M11: [MenuRow; 2] = [menu("Row_1", "Status", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M12: [MenuRow; 3] =
    [menu("Row_1", "Variable", false, false, true), menu("Row_2", "Value", false, false, true), menu("Row_3", "Properties...", true, true, true)];
static M13: [MenuRow; 4] = [
    menu("Row_1", "Association Name", false, false, true),
    menu("Row_2", "Inputs", false, false, true),
    menu("Row_3", "Item", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M14: [MenuRow; 3] = [
    menu("Row_1", "Association Name", false, false, true),
    menu("Row_2", "Parameters", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M15: [MenuRow; 4] = [
    menu("Row_1", "Days", false, false, true),
    menu("Row_2", "Hours", false, false, true),
    menu("Row_3", "Minutes", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M16: [MenuRow; 2] = [menu("Row_1", "Date", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M17: [MenuRow; 3] =
    [menu("Row_1", "Event", false, false, true), menu("Row_2", "Related Item", false, false, true), menu("Row_3", "Properties...", true, true, true)];
static M18: [MenuRow; 5] = [
    menu("Row_1", "Value", false, false, true),
    menu("Row_2", "Units", false, false, true),
    menu("Row_3", "Date", false, false, true),
    menu("Row_4", "Output", false, false, true),
    menu("Row_5", "Properties...", true, true, true),
];
static M19: [MenuRow; 5] = [
    menu("Row_1", "Unit", false, false, true),
    menu("Row_2", "Start Date", false, false, true),
    menu("Row_3", "End Date", false, false, true),
    menu("Row_4", "Output", false, false, true),
    menu("Row_5", "Properties...", true, true, true),
];
static M20: [MenuRow; 5] = [
    menu("Row_1", "Hours", false, false, true),
    menu("Row_2", "Minutes", false, false, true),
    menu("Row_3", "Date", false, false, true),
    menu("Row_4", "Output", false, false, true),
    menu("Row_5", "Properties...", true, true, true),
];
static M21: [MenuRow; 5] = [
    menu("Row_1", "LeftOperand", false, false, true),
    menu("Row_2", "Operator", false, false, true),
    menu("Row_3", "RightOperand", false, false, true),
    menu("Row_4", "To", false, false, true),
    menu("Row_5", "Properties...", true, true, true),
];
static M22: [MenuRow; 4] = [
    menu("Row_1", "Number of Characters", false, false, true),
    menu("Row_2", "String", false, false, true),
    menu("Row_3", "Output", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M23: [MenuRow; 4] = [
    menu("Row_1", "String", false, false, true),
    menu("Row_2", "Index", false, false, true),
    menu("Row_3", "Output", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M24: [MenuRow; 5] = [
    menu("Row_1", "String", false, false, true),
    menu("Row_2", "Index", false, false, true),
    menu("Row_3", "Number of Characters", false, false, true),
    menu("Row_4", "Output", false, false, true),
    menu("Row_5", "Properties...", true, true, true),
];
static M25: [MenuRow; 4] = [
    menu("Row_1", "Substring", false, false, true),
    menu("Row_2", "String", false, false, true),
    menu("Row_3", "Output", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M26: [MenuRow; 5] = [
    menu("Row_1", "Search String", false, false, true),
    menu("Row_2", "Replace String", false, false, true),
    menu("Row_3", "String", false, false, true),
    menu("Row_4", "Output", false, false, true),
    menu("Row_5", "Properties...", true, true, true),
];
static M27: [MenuRow; 3] =
    [menu("Row_1", "String", false, false, true), menu("Row_2", "Output", false, false, true), menu("Row_3", "Properties...", true, true, true)];
static M28: [MenuRow; 3] = [
    menu("Row_1", "Properties", false, false, true),
    menu("Row_2", "Output Variable", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M29: [MenuRow; 4] = [
    menu("Row_1", "Item Name or Path", false, false, true),
    menu("Row_2", "Dictionary", false, false, true),
    menu("Row_3", "Output Variable", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M30: [MenuRow; 3] = [
    menu("Row_1", "Dictionary", false, false, true),
    menu("Row_2", "Output Variable", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M31: [MenuRow; 6] = [
    menu("Row_1", "Http Request", false, false, true),
    menu("Row_2", "Parameters", false, false, true),
    menu("Row_3", "Response Content Variable", false, false, true),
    menu("Row_4", "Response Header Variable", false, false, true),
    menu("Row_5", "Response Code Variable", false, false, true),
    menu("Row_6", "Properties...", true, true, true),
];
static M32: [MenuRow; 2] = [menu("Row_1", "Enterprise Project Type", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M33: [MenuRow; 3] = [
    menu("Row_1", "Stage Status", false, false, true),
    menu("Row_2", "Status Information", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M34: [MenuRow; 2] = [menu("Row_1", "Event Name", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M35: [MenuRow; 4] = [
    menu("Row_1", "Document", false, false, true),
    menu("Row_2", "Language", false, false, true),
    menu("Row_3", "Document Library", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M36: [MenuRow; 1] = [menu("Row_1", "Properties...", true, true, true)];
static M37: [MenuRow; 1] = [menu("Row_1", "Properties", false, true, false)];
static M38: [MenuRow; 4] = [
    menu("Row_1", "Value", false, false, true),
    menu("Row_2", "Operator", false, false, true),
    menu("Row_3", "Value", false, false, true),
    menu("Row_4", "Properties...", true, true, true),
];
static M39: [MenuRow; 2] = [menu("Row_1", "User", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M40: [MenuRow; 3] = [
    menu("Row_1", "Start Date", false, false, true),
    menu("Row_2", "End Date", false, false, true),
    menu("Row_3", "Properties...", true, true, true),
];
static M41: [MenuRow; 2] = [menu("Row_1", "Keywords", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M42: [MenuRow; 1] = [menu("Row_4", "Properties...", true, true, true)];
static M43: [MenuRow; 2] = [menu("Row_1", "Loop Condition", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M44: [MenuRow; 2] = [menu("Row_1", "Loop Count", false, false, true), menu("Row_2", "Properties...", true, true, true)];
static M45: [MenuRow; 1] = [menu("Row_1", "Properties", false, false, true)];

#[rustfmt::skip]
pub(super) static DEPARTMENTS: [Def; 43] = [
    Def { at: 1, id: "workflow-departments.accounting", name: "Accounting", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Accounting), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 2, id: "workflow-departments.accounts-payable", name: "Accounts Payable", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::AccountsPayable), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 3, id: "workflow-departments.accounts-receivable", name: "Accounts Receivable", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::AccountsReceivable), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 4, id: "workflow-departments.auditing", name: "Auditing", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Auditing), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 5, id: "workflow-departments.bank", name: "Bank", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Bank), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 6, id: "workflow-departments.finance", name: "Finance", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Finance), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 7, id: "workflow-departments.payroll", name: "Payroll", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Payroll), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 8, id: "workflow-departments.treasurer", name: "Treasurer", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Treasurer), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 9, id: "workflow-departments.board-of-directors", name: "Board of Directors", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Board), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 10, id: "workflow-departments.headquarters", name: "Headquarters", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Headquarters), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 11, id: "workflow-departments.management", name: "Management", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Management), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 12, id: "workflow-departments.international-division", name: "International Division", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::International), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 13, id: "workflow-departments.subsidiary", name: "Subsidiary", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Subsidiary), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 14, id: "workflow-departments.human-resources", name: "Human Resources", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::HumanResources), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 15, id: "workflow-departments.customer-service", name: "Customer Service", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::CustomerService), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 16, id: "workflow-departments.reception", name: "Reception", hidden: false, mm: (25.0, 17.0), kind: Kind::Picture(Art::Reception), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 17, id: "workflow-departments.security", name: "Security", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Security), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 18, id: "workflow-departments.legal-department", name: "Legal Department", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Legal), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 19, id: "workflow-departments.cafeteria", name: "Cafeteria", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Cafeteria), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 20, id: "workflow-departments.mail-service", name: "Mail Service", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::MailService), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 21, id: "workflow-departments.copy-center", name: "Copy Center", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::CopyCenter), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 22, id: "workflow-departments.facilities", name: "Facilities", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Facilities), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 23, id: "workflow-departments.operations", name: "Operations", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Operations), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 24, id: "workflow-departments.manufacturing", name: "Manufacturing", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Manufacturing), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 25, id: "workflow-departments.quality-assurance", name: "Quality Assurance", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::QualityAssurance), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 26, id: "workflow-departments.purchasing", name: "Purchasing", hidden: false, mm: (25.0, 9.0), kind: Kind::Picture(Art::Purchasing), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 27, id: "workflow-departments.suppliers", name: "Suppliers", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Suppliers), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 28, id: "workflow-departments.receiving", name: "Receiving", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Receiving), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 29, id: "workflow-departments.inventory", name: "Inventory", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Inventory), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 30, id: "workflow-departments.warehouse", name: "Warehouse", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Warehouse), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 31, id: "workflow-departments.packaging", name: "Packaging", hidden: false, mm: (17.0, 25.0), kind: Kind::Picture(Art::Packaging), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 32, id: "workflow-departments.shipping", name: "Shipping", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Shipping), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 33, id: "workflow-departments.motor-pool", name: "Motor Pool", hidden: false, mm: (25.0, 9.0), kind: Kind::Picture(Art::MotorPool), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 34, id: "workflow-departments.information-services", name: "Information Services", hidden: false, mm: (25.0, 24.0), kind: Kind::Picture(Art::InformationServices), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 35, id: "workflow-departments.data-center", name: "Data Center", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::DataCenter), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 36, id: "workflow-departments.telecommunications", name: "Telecommunications", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Telecommunications), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 37, id: "workflow-departments.engineering", name: "Engineering", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Engineering), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 38, id: "workflow-departments.research-and-development", name: "Research and Development", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Research), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 39, id: "workflow-departments.design", name: "Design", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Design), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 40, id: "workflow-departments.publications", name: "Publications", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Publications), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 41, id: "workflow-departments.marketing", name: "Marketing", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Marketing), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 42, id: "workflow-departments.sales", name: "Sales", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Sales), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 43, id: "workflow-departments.department", name: "Department", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Department), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
];

#[rustfmt::skip]
pub(super) static DEPARTMENTS_3D: [Def; 43] = [
    Def { at: 1, id: "workflow-departments-3d.accounting", name: "Accounting", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Accounting), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 2, id: "workflow-departments-3d.accounts-payable", name: "Accounts payable", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::AccountsPayable), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 3, id: "workflow-departments-3d.accounts-receivable", name: "Accounts receivable", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::AccountsReceivable), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 4, id: "workflow-departments-3d.auditing", name: "Auditing", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Auditing), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 5, id: "workflow-departments-3d.bank", name: "Bank", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::Bank), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 6, id: "workflow-departments-3d.finance", name: "Finance", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Finance), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 7, id: "workflow-departments-3d.payroll", name: "Payroll", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Payroll), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 8, id: "workflow-departments-3d.treasurer", name: "Treasurer", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::Treasurer), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 9, id: "workflow-departments-3d.board-of-directors", name: "Board of directors", hidden: false, mm: (40.0, 40.0), kind: Kind::Relief(Art::Board), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 10, id: "workflow-departments-3d.headquarters", name: "Headquarters", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Headquarters), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 11, id: "workflow-departments-3d.management", name: "Management", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Management), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 12, id: "workflow-departments-3d.international-division", name: "International division", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::International), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 13, id: "workflow-departments-3d.subsidiary", name: "Subsidiary", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Subsidiary), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 14, id: "workflow-departments-3d.human-resources", name: "Human resources", hidden: false, mm: (30.0, 20.0), kind: Kind::Relief(Art::HumanResources), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 15, id: "workflow-departments-3d.customer-service", name: "Customer service", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::CustomerService), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 16, id: "workflow-departments-3d.reception", name: "Reception", hidden: false, mm: (35.0, 30.0), kind: Kind::Relief(Art::Reception), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 17, id: "workflow-departments-3d.security", name: "Security", hidden: false, mm: (15.0, 30.0), kind: Kind::Relief(Art::Security), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 18, id: "workflow-departments-3d.legal-department", name: "Legal department", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Legal), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 19, id: "workflow-departments-3d.cafeteria", name: "Cafeteria", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Cafeteria), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 20, id: "workflow-departments-3d.mail-service", name: "Mail service", hidden: false, mm: (30.0, 40.0), kind: Kind::Relief(Art::MailService), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 21, id: "workflow-departments-3d.copy-center", name: "Copy center", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::CopyCenter), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 22, id: "workflow-departments-3d.facilities", name: "Facilities", hidden: false, mm: (20.0, 30.0), kind: Kind::Relief(Art::Facilities), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 23, id: "workflow-departments-3d.operations", name: "Operations", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Operations), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 24, id: "workflow-departments-3d.manufacturing", name: "Manufacturing", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Manufacturing), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 25, id: "workflow-departments-3d.quality-assurance", name: "Quality assurance", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::QualityAssurance), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 26, id: "workflow-departments-3d.purchasing", name: "Purchasing", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Purchasing), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 27, id: "workflow-departments-3d.suppliers", name: "Suppliers", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Suppliers), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 28, id: "workflow-departments-3d.receiving", name: "Receiving", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Receiving), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 29, id: "workflow-departments-3d.inventory", name: "Inventory", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Inventory), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 30, id: "workflow-departments-3d.warehouse", name: "Warehouse", hidden: false, mm: (30.0, 35.0), kind: Kind::Relief(Art::Warehouse), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 31, id: "workflow-departments-3d.packaging", name: "Packaging", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Packaging), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 32, id: "workflow-departments-3d.shipping", name: "Shipping", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Shipping), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 33, id: "workflow-departments-3d.motorpool", name: "Motorpool", hidden: false, mm: (30.0, 15.0), kind: Kind::Relief(Art::MotorPool), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 34, id: "workflow-departments-3d.information-services", name: "Information services", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::InformationServices), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 35, id: "workflow-departments-3d.data-center", name: "Data center", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::DataCenter), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 36, id: "workflow-departments-3d.telecommunications", name: "Telecommunications", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Telecommunications), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 37, id: "workflow-departments-3d.engineering", name: "Engineering", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Engineering), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 38, id: "workflow-departments-3d.research-and-development", name: "Research and development", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Research), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 39, id: "workflow-departments-3d.design", name: "Design", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Design), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 40, id: "workflow-departments-3d.publications", name: "Publications", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Publications), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 41, id: "workflow-departments-3d.marketing", name: "Marketing", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::Marketing), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 42, id: "workflow-departments-3d.sales", name: "Sales", hidden: false, mm: (15.0, 30.0), kind: Kind::Relief(Art::Sales), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 43, id: "workflow-departments-3d.dynamic-connector", name: "Dynamic connector", hidden: false, mm: (42.43, 0.0), kind: Kind::Connector, points: &[], point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 2, glue: 2, layers: &["Connector"], text: "", menu: &[] },
];

#[rustfmt::skip]
pub(super) static OBJECTS: [Def; 25] = [
    Def { at: 1, id: "workflow-objects.person", name: "Person", hidden: false, mm: (12.0, 25.0), kind: Kind::Picture(Art::Person), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 2, id: "workflow-objects.customer", name: "Customer", hidden: false, mm: (25.0, 19.0), kind: Kind::Picture(Art::Customer), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 3, id: "workflow-objects.customer-segment", name: "Customer Segment", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::CustomerSegment), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 4, id: "workflow-objects.user", name: "User", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::User), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 5, id: "workflow-objects.employee", name: "Employee", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Employee), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 6, id: "workflow-objects.manager", name: "Manager", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Manager), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 7, id: "workflow-objects.executive", name: "Executive", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Executive), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 8, id: "workflow-objects.team", name: "Team", hidden: false, mm: (22.0, 25.0), kind: Kind::Picture(Art::Team), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 9, id: "workflow-objects.competitor", name: "Competitor", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Competitor), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 10, id: "workflow-objects.vendor", name: "Vendor", hidden: false, mm: (25.0, 17.0), kind: Kind::Picture(Art::Vendor), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 11, id: "workflow-objects.document", name: "Document", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Document), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 12, id: "workflow-objects.document-collection", name: "Document Collection", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::DocumentCollection), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 13, id: "workflow-objects.contract", name: "Contract", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Contract), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 14, id: "workflow-objects.spreadsheet", name: "Spreadsheet", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Spreadsheet), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 15, id: "workflow-objects.presentation", name: "Presentation", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Presentation), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 16, id: "workflow-objects.web-page", name: "Web Page", hidden: false, mm: (25.0, 23.0), kind: Kind::Picture(Art::WebPage), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 17, id: "workflow-objects.mail", name: "Mail", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Mail), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 18, id: "workflow-objects.data", name: "Data", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Data), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 19, id: "workflow-objects.closed-folder", name: "Closed Folder", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::ClosedFolder), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 20, id: "workflow-objects.open-folder", name: "Open Folder", hidden: false, mm: (25.0, 17.0), kind: Kind::Picture(Art::OpenFolder), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 21, id: "workflow-objects.product", name: "Product", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Product), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 22, id: "workflow-objects.box", name: "Box", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Carton), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 23, id: "workflow-objects.assets", name: "Assets", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Assets), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 24, id: "workflow-objects.income", name: "Income", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Income), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 25, id: "workflow-objects.expense", name: "Expense", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Expense), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
];

#[rustfmt::skip]
pub(super) static OBJECTS_3D: [Def; 26] = [
    Def { at: 1, id: "workflow-objects-3d.person", name: "Person", hidden: false, mm: (15.0, 30.0), kind: Kind::Relief(Art::Person), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 2, id: "workflow-objects-3d.person-torso", name: "Person - torso", hidden: false, mm: (15.0, 30.0), kind: Kind::Relief(Art::Torso), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 3, id: "workflow-objects-3d.customer", name: "Customer", hidden: false, mm: (30.0, 35.0), kind: Kind::Relief(Art::Customer), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 4, id: "workflow-objects-3d.user", name: "User", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::User), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 5, id: "workflow-objects-3d.chief-executive-officer", name: "Chief executive officer", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::ChiefExecutive), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 6, id: "workflow-objects-3d.chief-finance-officer", name: "Chief finance officer", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::ChiefFinance), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 7, id: "workflow-objects-3d.chief-information-officer", name: "Chief information officer", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::ChiefInformation), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 8, id: "workflow-objects-3d.chief-operation-officer", name: "Chief operation officer", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::ChiefOperation), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 9, id: "workflow-objects-3d.competitor", name: "Competitor", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Competitor), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 10, id: "workflow-objects-3d.vendor", name: "Vendor", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Vendor), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 11, id: "workflow-objects-3d.document", name: "Document", hidden: false, mm: (20.0, 25.0), kind: Kind::Relief(Art::Document), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 12, id: "workflow-objects-3d.document-collection", name: "Document collection", hidden: false, mm: (30.0, 20.0), kind: Kind::Relief(Art::DocumentCollection), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 13, id: "workflow-objects-3d.folder-closed", name: "Folder - closed", hidden: false, mm: (25.0, 20.0), kind: Kind::Relief(Art::ClosedFolder), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 14, id: "workflow-objects-3d.folder-open", name: "Folder - open", hidden: false, mm: (25.0, 20.0), kind: Kind::Relief(Art::OpenFolder), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 15, id: "workflow-objects-3d.mail", name: "Mail", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Mail), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 16, id: "workflow-objects-3d.presentation", name: "Presentation", hidden: false, mm: (20.0, 25.0), kind: Kind::Relief(Art::Presentation), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 17, id: "workflow-objects-3d.spreadsheet", name: "Spreadsheet", hidden: false, mm: (20.0, 25.0), kind: Kind::Relief(Art::Spreadsheet), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 18, id: "workflow-objects-3d.web-page", name: "Web page", hidden: false, mm: (25.0, 20.0), kind: Kind::Relief(Art::WebPage), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 19, id: "workflow-objects-3d.product", name: "Product", hidden: false, mm: (15.0, 30.0), kind: Kind::Relief(Art::Product), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 20, id: "workflow-objects-3d.box", name: "Box", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::Carton), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 21, id: "workflow-objects-3d.crate", name: "Crate", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::Crate), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 22, id: "workflow-objects-3d.cd-rom", name: "CD ROM", hidden: false, mm: (20.0, 20.0), kind: Kind::Relief(Art::Disc), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 23, id: "workflow-objects-3d.data-cartridge", name: "Data cartridge", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Cartridge), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 24, id: "workflow-objects-3d.floppy-disk", name: "Floppy disk", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Floppy), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 25, id: "workflow-objects-3d.usb-key", name: "USB key", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::UsbKey), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 26, id: "workflow-objects-3d.dynamic-connector", name: "Dynamic connector", hidden: false, mm: (42.43, 0.0), kind: Kind::Connector, points: &[], point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 2, glue: 2, layers: &["Connector"], text: "", menu: &[] },
];

#[rustfmt::skip]
pub(super) static STEPS: [Def; 22] = [
    Def { at: 1, id: "workflow-steps.start", name: "Start", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Start), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 2, id: "workflow-steps.task", name: "Task", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Task), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 3, id: "workflow-steps.process", name: "Process", hidden: false, mm: (26.0, 15.0), kind: Kind::Picture(Art::Process), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 4, id: "workflow-steps.assign", name: "Assign", hidden: false, mm: (25.0, 21.0), kind: Kind::Picture(Art::Assign), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 5, id: "workflow-steps.submit", name: "Submit", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Submit), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 6, id: "workflow-steps.request", name: "Request", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Request), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 7, id: "workflow-steps.review", name: "Review", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Review), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 8, id: "workflow-steps.approve", name: "Approve", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Approve), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 9, id: "workflow-steps.reject", name: "Reject", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Reject), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 10, id: "workflow-steps.issue", name: "Issue", hidden: false, mm: (18.0, 25.0), kind: Kind::Picture(Art::Issue), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 11, id: "workflow-steps.analyze", name: "Analyze", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Analyze), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 12, id: "workflow-steps.research", name: "Research", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::BookResearch), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 13, id: "workflow-steps.brainstorm", name: "Brainstorm", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Brainstorm), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 14, id: "workflow-steps.author", name: "Author", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Author), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 15, id: "workflow-steps.interview", name: "Interview", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::Interview), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 16, id: "workflow-steps.meeting", name: "Meeting", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::Meeting), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 17, id: "workflow-steps.virtual-meeting", name: "Virtual Meeting", hidden: false, mm: (25.0, 18.0), kind: Kind::Picture(Art::VirtualMeeting), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 18, id: "workflow-steps.phone-call", name: "Phone Call", hidden: false, mm: (21.0, 25.0), kind: Kind::Picture(Art::PhoneCall), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 19, id: "workflow-steps.present", name: "Present", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Present), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 20, id: "workflow-steps.agreement", name: "Agreement", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Agreement), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 21, id: "workflow-steps.transaction", name: "Transaction", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::Transaction), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 22, id: "workflow-steps.end", name: "End", hidden: false, mm: (25.0, 25.0), kind: Kind::Picture(Art::End), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
];

#[rustfmt::skip]
pub(super) static STEPS_3D: [Def; 15] = [
    Def { at: 1, id: "workflow-steps-3d.task", name: "Task", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Task), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 2, id: "workflow-steps-3d.submit", name: "Submit", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::Submit), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 3, id: "workflow-steps-3d.request", name: "Request", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Request), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockAspect"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 4, id: "workflow-steps-3d.approve", name: "Approve", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Approve), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 5, id: "workflow-steps-3d.reject", name: "Reject", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Reject), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 6, id: "workflow-steps-3d.issue", name: "Issue", hidden: false, mm: (15.0, 30.0), kind: Kind::Relief(Art::Issue), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 7, id: "workflow-steps-3d.analyze", name: "Analyze", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Analyze), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 8, id: "workflow-steps-3d.research", name: "Research", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::BookResearch), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 9, id: "workflow-steps-3d.author", name: "Author", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Author), points: &[], point_names: &[], line_pt: 0.75, locks: &[], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 10, id: "workflow-steps-3d.interview", name: "Interview", hidden: false, mm: (25.0, 25.0), kind: Kind::Relief(Art::Interview), points: &[], point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 0, glue: 0, layers: &[], text: "", menu: &[] },
    Def { at: 11, id: "workflow-steps-3d.meeting", name: "Meeting", hidden: false, mm: (30.0, 35.0), kind: Kind::Relief(Art::Meeting), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 12, id: "workflow-steps-3d.phone-call", name: "Phone call", hidden: false, mm: (30.0, 30.0), kind: Kind::Relief(Art::PhoneCall), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 13, id: "workflow-steps-3d.presentation", name: "Presentation", hidden: false, mm: (25.0, 40.0), kind: Kind::Relief(Art::Presentation), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 14, id: "workflow-steps-3d.agreement", name: "Agreement", hidden: false, mm: (25.0, 30.0), kind: Kind::Relief(Art::Agreement), points: &[], point_names: &[], line_pt: 0.72, locks: &[], obj: 0, glue: 2, layers: &[], text: "", menu: &[] },
    Def { at: 15, id: "workflow-steps-3d.dynamic-connector", name: "Dynamic connector", hidden: false, mm: (42.43, 0.0), kind: Kind::Connector, points: &[], point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 2, glue: 2, layers: &["Connector"], text: "", menu: &[] },
];

#[rustfmt::skip]
pub(super) static ACTIONS: [Def; 43] = [
    Def { at: 1, id: "workflow-actions.assign-a-task", name: "Assign a task", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::TickBox), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Assign a task", menu: &M1 },
    Def { at: 2, id: "workflow-actions.start-a-task-process", name: "Start a task process", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::TickBox), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Start a task process", menu: &M2 },
    Def { at: 3, id: "workflow-actions.send-an-email", name: "Send an email", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Envelope), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Send an email", menu: &M3 },
    Def { at: 4, id: "workflow-actions.add-a-comment", name: "Add a comment", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bubble), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Add a comment", menu: &M4 },
    Def { at: 5, id: "workflow-actions.log-to-history-list", name: "Log to history list", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bubble), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Log to history list", menu: &M5 },
    Def { at: 6, id: "workflow-actions.create-list-item", name: "Create list item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Create list item", menu: &M6 },
    Def { at: 7, id: "workflow-actions.update-list-item", name: "Update list item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Update list item", menu: &M7 },
    Def { at: 8, id: "workflow-actions.set-field-in-current-item", name: "Set field in current item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set field in current item", menu: &M8 },
    Def { at: 9, id: "workflow-actions.delete-item", name: "Delete item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Delete item", menu: &M7 },
    Def { at: 10, id: "workflow-actions.copy-document", name: "Copy document", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Page), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Copy document", menu: &M9 },
    Def { at: 11, id: "workflow-actions.check-in-item", name: "Check in item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Check in item", menu: &M10 },
    Def { at: 12, id: "workflow-actions.check-out-item", name: "Check out item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Check out item", menu: &M7 },
    Def { at: 13, id: "workflow-actions.discard-check-out-item", name: "Discard check out item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Rows), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Discard check out item", menu: &M7 },
    Def { at: 14, id: "workflow-actions.set-workflow-status", name: "Set workflow status", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Tag), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set workflow status", menu: &M11 },
    Def { at: 15, id: "workflow-actions.set-workflow-variable", name: "Set workflow variable", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Tag), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set workflow variable", menu: &M12 },
    Def { at: 16, id: "workflow-actions.start-a-list-workflow", name: "Start a list workflow", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Play), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Start a list workflow", menu: &M13 },
    Def { at: 17, id: "workflow-actions.start-a-site-workflow", name: "Start a site workflow", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Play), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Start a site workflow", menu: &M14 },
    Def { at: 18, id: "workflow-actions.pause-for-duration", name: "Pause for duration", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Hourglass), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Pause for duration", menu: &M15 },
    Def { at: 19, id: "workflow-actions.pause-until-date", name: "Pause until date", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Hourglass), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Pause until date", menu: &M16 },
    Def { at: 20, id: "workflow-actions.wait-for-event-in-list-item", name: "Wait for event in list item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Hourglass), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Wait for event in list item", menu: &M17 },
    Def { at: 21, id: "workflow-actions.wait-for-field-change", name: "Wait for field change", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Hourglass), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Wait for field change", menu: &M8 },
    Def { at: 22, id: "workflow-actions.add-time-to-date", name: "Add time to date", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Clock), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Add time to date", menu: &M18 },
    Def { at: 23, id: "workflow-actions.find-interval-between-dates", name: "Find interval between dates", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Clock), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Find interval between dates", menu: &M19 },
    Def { at: 24, id: "workflow-actions.set-time-portion-of-date-time-field", name: "Set time portion of date/time field", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Clock), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set time portion of date/time field", menu: &M20 },
    Def { at: 25, id: "workflow-actions.do-calculation", name: "Do calculation", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::PlusMinus), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Do calculation", menu: &M21 },
    Def { at: 26, id: "workflow-actions.extract-substring-from-start-of-string", name: "Extract substring from start of string", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Extract substring from start of string", menu: &M22 },
    Def { at: 27, id: "workflow-actions.extract-substring-from-end-of-string", name: "Extract substring from end of string", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Extract substring from end of string", menu: &M22 },
    Def { at: 28, id: "workflow-actions.extract-substring-from-index-of-string", name: "Extract substring from index of string", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Extract substring from index of string", menu: &M23 },
    Def { at: 29, id: "workflow-actions.extract-substring-of-string-from-index-with-length", name: "Extract substring of string from index with length", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Extract substring of string from index with length", menu: &M24 },
    Def { at: 30, id: "workflow-actions.find-substring-in-string", name: "Find substring in string", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Find substring in string", menu: &M25 },
    Def { at: 31, id: "workflow-actions.replace-substring-in-string", name: "Replace substring in string", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Replace substring in string", menu: &M26 },
    Def { at: 32, id: "workflow-actions.trim-string", name: "Trim string", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Letters), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Trim string", menu: &M27 },
    Def { at: 33, id: "workflow-actions.build-dictionary", name: "Build dictionary", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Braces), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Build dictionary", menu: &M28 },
    Def { at: 34, id: "workflow-actions.get-item-from-dictionary", name: "Get item from dictionary", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Braces), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Get item from dictionary", menu: &M29 },
    Def { at: 35, id: "workflow-actions.count-items-in-dictionary", name: "Count items in dictionary", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Braces), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Count items in dictionary", menu: &M30 },
    Def { at: 36, id: "workflow-actions.call-http-web-service", name: "Call HTTP web service", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Globe), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Call HTTP web service", menu: &M31 },
    Def { at: 37, id: "workflow-actions.create-a-project-from-current-item", name: "Create a project from current item", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bars), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Create a project from current item", menu: &M32 },
    Def { at: 38, id: "workflow-actions.set-project-field", name: "Set project field", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bars), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set project field", menu: &M8 },
    Def { at: 39, id: "workflow-actions.set-project-stage-status", name: "Set project stage status", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bars), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set project stage status", menu: &M33 },
    Def { at: 40, id: "workflow-actions.wait-for-project-event", name: "Wait for project event", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bars), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Wait for project event", menu: &M34 },
    Def { at: 41, id: "workflow-actions.set-status-field-in-idea-list", name: "Set status field in idea list", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Bars), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set status field in idea list", menu: &M11 },
    Def { at: 42, id: "workflow-actions.translate-document", name: "Translate document", hidden: false, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Translate), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Translate document", menu: &M35 },
    Def { at: 43, id: "workflow-actions.custom-action", name: "Custom action", hidden: true, mm: (47.0, 25.0), kind: Kind::Action(Glyph::Gear), points: &P2, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Custom action", menu: &M36 },
];

#[rustfmt::skip]
pub(super) static ACTIONS_CLASSIC: [Def; 37] = [
    Def { at: 1, id: "workflow-actions-classic.assign-a-to-do-item", name: "Assign a to-do item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::TickBox), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Assign a to-do item", menu: &M37 },
    Def { at: 2, id: "workflow-actions-classic.collect-data-from-a-user", name: "Collect data from a user", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Form), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Collect data from a user", menu: &M37 },
    Def { at: 3, id: "workflow-actions-classic.start-approval-process", name: "Start approval process", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::TickBox), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Start approval process", menu: &M37 },
    Def { at: 4, id: "workflow-actions-classic.start-custom-task-process", name: "Start custom task process", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::TickBox), points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Start custom task process", menu: &M37 },
    Def { at: 5, id: "workflow-actions-classic.start-feedback-process", name: "Start feedback process", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::TickBox), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Start feedback process", menu: &M37 },
    Def { at: 6, id: "workflow-actions-classic.send-approval-for-document-set", name: "Send approval for document set", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::TickBox), points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Send approval for document set", menu: &M37 },
    Def { at: 7, id: "workflow-actions-classic.assign-a-form-to-a-group", name: "Assign a form to a group", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Form), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Assign a form to a group", menu: &M37 },
    Def { at: 8, id: "workflow-actions-classic.lookup-manager-of-a-user", name: "Lookup manager of a user", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Figure), points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Lookup manager of a user", menu: &M37 },
    Def { at: 9, id: "workflow-actions-classic.send-an-email", name: "Send an email", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Envelope), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Send an email", menu: &M37 },
    Def { at: 10, id: "workflow-actions-classic.add-a-comment", name: "Add a comment", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Bubble), points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Add a comment", menu: &M37 },
    Def { at: 11, id: "workflow-actions-classic.log-to-history-list", name: "Log to history list", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Bubble), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Log to history list", menu: &M37 },
    Def { at: 12, id: "workflow-actions-classic.create-list-item", name: "Create list item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Create list item", menu: &M37 },
    Def { at: 13, id: "workflow-actions-classic.copy-list-item", name: "Copy list item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Copy list item", menu: &M37 },
    Def { at: 14, id: "workflow-actions-classic.update-list-item", name: "Update list item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Update list item", menu: &M37 },
    Def { at: 15, id: "workflow-actions-classic.set-field", name: "Set field", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set field in current item", menu: &M37 },
    Def { at: 16, id: "workflow-actions-classic.delete-item", name: "Delete item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Delete item", menu: &M37 },
    Def { at: 17, id: "workflow-actions-classic.check-in-item", name: "Check in item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Check in item", menu: &M37 },
    Def { at: 18, id: "workflow-actions-classic.check-out-item", name: "Check out item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Check out item", menu: &M37 },
    Def { at: 19, id: "workflow-actions-classic.discard-check-out-item", name: "Discard check out item", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Rows), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Discard check out item", menu: &M37 },
    Def { at: 20, id: "workflow-actions-classic.add-list-item-permissions", name: "Add list item permissions", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Key), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Add list item permissions", menu: &M37 },
    Def { at: 21, id: "workflow-actions-classic.inherit-list-item-permissions", name: "Inherit list item permissions", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Key), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Inherit list item permissions", menu: &M37 },
    Def { at: 22, id: "workflow-actions-classic.remove-list-item-permissions", name: "Remove list item permissions", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Key), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Remove list item permissions", menu: &M37 },
    Def { at: 23, id: "workflow-actions-classic.replace-list-item-permissions", name: "Replace list item permissions", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Key), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Replace list item permissions", menu: &M37 },
    Def { at: 24, id: "workflow-actions-classic.send-document-to-repository", name: "Send document to repository", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Page), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Send document to repository", menu: &M37 },
    Def { at: 25, id: "workflow-actions-classic.send-document-set-to-repository", name: "Send document set to repository", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Page), points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Send document set to repository", menu: &M37 },
    Def { at: 26, id: "workflow-actions-classic.set-content-approval-status", name: "Set content approval status", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Tag), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set content approval status", menu: &M37 },
    Def { at: 27, id: "workflow-actions-classic.set-content-approval-status-for-document-set", name: "Set content approval status for document set", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Tag), points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set content approval status for document set", menu: &M37 },
    Def { at: 28, id: "workflow-actions-classic.set-workflow-status", name: "Set workflow status", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Tag), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set workflow status", menu: &M37 },
    Def { at: 29, id: "workflow-actions-classic.set-workflow-variable", name: "Set workflow variable", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Tag), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set workflow variable", menu: &M37 },
    Def { at: 30, id: "workflow-actions-classic.add-time-to-date", name: "Add time to date", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Clock), points: &P4, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Add time to date", menu: &M37 },
    Def { at: 31, id: "workflow-actions-classic.set-time", name: "Set time", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Clock), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Set time portion of date/time field", menu: &M37 },
    Def { at: 32, id: "workflow-actions-classic.do-calculation", name: "Do calculation", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::PlusMinus), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Do calculation", menu: &M37 },
    Def { at: 33, id: "workflow-actions-classic.pause-for-duration", name: "Pause for duration", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Hourglass), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Pause for duration", menu: &M37 },
    Def { at: 34, id: "workflow-actions-classic.pause-until-date", name: "Pause until date", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Hourglass), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Pause until date", menu: &M37 },
    Def { at: 35, id: "workflow-actions-classic.wait-for-field-change", name: "Wait for field change", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Hourglass), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Wait for field change in current item", menu: &M37 },
    Def { at: 36, id: "workflow-actions-classic.stop-workflow", name: "Stop workflow", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Square), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Stop workflow", menu: &M37 },
    Def { at: 37, id: "workflow-actions-classic.custom-action", name: "Custom action", hidden: true, mm: (30.0, 20.0), kind: Kind::ClassicAction(Glyph::Gear), points: &P3, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Custom action", menu: &M37 },
];

#[rustfmt::skip]
pub(super) static CONDITIONS: [Def; 9] = [
    Def { at: 1, id: "workflow-conditions.if-any-value-equals-value", name: "If any value equals value", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "If any value equals value", menu: &M38 },
    Def { at: 2, id: "workflow-conditions.created-by-a-specific-person", name: "Created by a specific person", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Created by a specific person", menu: &M39 },
    Def { at: 3, id: "workflow-conditions.created-in-a-specific-date-span", name: "Created in a specific date span", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Created in a specific date span", menu: &M40 },
    Def { at: 4, id: "workflow-conditions.modified-by-a-specific-person", name: "Modified by a specific person", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Modified by a specific person", menu: &M39 },
    Def { at: 5, id: "workflow-conditions.modified-in-a-specific-date-span", name: "Modified in a specific date span", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Modified in a specific date span", menu: &M40 },
    Def { at: 6, id: "workflow-conditions.title-field-contains-keywords", name: "Title field contains keywords", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Title field contains keywords", menu: &M41 },
    Def { at: 7, id: "workflow-conditions.person-is-a-valid-site-user", name: "Person is a valid site user", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Person is a valid site user", menu: &M39 },
    Def { at: 8, id: "workflow-conditions.skip-project-stage", name: "Skip project stage", hidden: false, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Skip project stage", menu: &M36 },
    Def { at: 9, id: "workflow-conditions.custom-condition", name: "Custom condition", hidden: true, mm: (55.0, 30.0), kind: Kind::Condition, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Custom condition", menu: &M36 },
];

#[rustfmt::skip]
pub(super) static CONDITIONS_CLASSIC: [Def; 13] = [
    Def { at: 1, id: "workflow-conditions-classic.compare-data-source", name: "Compare data source", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Compare data source", menu: &M37 },
    Def { at: 2, id: "workflow-conditions-classic.compare-document-field", name: "Compare document field", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Compare document field", menu: &M37 },
    Def { at: 3, id: "workflow-conditions-classic.title-contains-keywords", name: "Title contains keywords", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Title field contains keywords", menu: &M37 },
    Def { at: 4, id: "workflow-conditions-classic.created-by", name: "Created by", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Created by a specified person", menu: &M37 },
    Def { at: 5, id: "workflow-conditions-classic.created-in-date-span", name: "Created in date span", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Created in specific date span", menu: &M37 },
    Def { at: 6, id: "workflow-conditions-classic.modified-by", name: "Modified by", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Modified by a specific person", menu: &M37 },
    Def { at: 7, id: "workflow-conditions-classic.modified-in-date-span", name: "Modified in date span", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Modified in a specific date span", menu: &M37 },
    Def { at: 8, id: "workflow-conditions-classic.file-size", name: "File size", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "File size is in a specific range", menu: &M37 },
    Def { at: 9, id: "workflow-conditions-classic.file-type", name: "File type", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "File is a specific type", menu: &M37 },
    Def { at: 10, id: "workflow-conditions-classic.check-user-permission", name: "Check user permission", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Check user permission", menu: &M37 },
    Def { at: 11, id: "workflow-conditions-classic.check-exact-user-permissions", name: "Check exact user permissions", hidden: false, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Check exact user permissions", menu: &M37 },
    Def { at: 12, id: "workflow-conditions-classic.compound-condition", name: "Compound condition", hidden: true, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Compound condition", menu: &M37 },
    Def { at: 13, id: "workflow-conditions-classic.custom-condition", name: "Custom condition", hidden: true, mm: (30.0, 20.0), kind: Kind::ClassicCondition, points: &P6, point_names: &[], line_pt: 0.24, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Custom condition", menu: &M37 },
];

#[rustfmt::skip]
pub(super) static STAGES: [Def; 12] = [
    Def { at: 1, id: "workflow-stages-steps.stage", name: "Stage", hidden: false, mm: (178.0, 115.0), kind: Kind::Frame(Mark::None), points: &P7, point_names: &["Enter", "Exit"], line_pt: 0.75, locks: &["LockGroup"], obj: 4, glue: 8, layers: &["Container"], text: "Title", menu: &M36 },
    Def { at: 2, id: "workflow-stages-steps.simple-stage", name: "Simple stage", hidden: false, mm: (25.0, 18.0), kind: Kind::SimpleStage, points: &P3, point_names: &[], line_pt: 0.75, locks: &["LockCalcWH"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &M42 },
    Def { at: 3, id: "workflow-stages-steps.step", name: "Step", hidden: false, mm: (125.0, 90.0), kind: Kind::Frame(Mark::Thin), points: &P7, point_names: &["Enter", "Exit"], line_pt: 0.75, locks: &["LockGroup"], obj: 4, glue: 8, layers: &["Container"], text: "Title", menu: &[] },
    Def { at: 4, id: "workflow-stages-steps.app-step", name: "App step", hidden: false, mm: (125.0, 90.0), kind: Kind::Frame(Mark::Shield), points: &P7, point_names: &["Enter", "Exit"], line_pt: 0.75, locks: &["LockGroup"], obj: 4, glue: 8, layers: &["Container"], text: "Title", menu: &[] },
    Def { at: 5, id: "workflow-stages-steps.loop-with-condition", name: "Loop with condition", hidden: false, mm: (125.0, 90.0), kind: Kind::Frame(Mark::Loop), points: &P7, point_names: &["Enter", "Exit"], line_pt: 0.75, locks: &["LockGroup"], obj: 4, glue: 8, layers: &["Container"], text: "Title", menu: &M43 },
    Def { at: 6, id: "workflow-stages-steps.loop-n-times", name: "Loop n times", hidden: false, mm: (125.0, 90.0), kind: Kind::Frame(Mark::LoopCount), points: &P7, point_names: &["Enter", "Exit"], line_pt: 0.75, locks: &["LockGroup"], obj: 4, glue: 8, layers: &["Container"], text: "Title", menu: &M44 },
    Def { at: 7, id: "workflow-stages-steps.start-parallel-process", name: "Start parallel process", hidden: false, mm: (18.0, 18.0), kind: Kind::Parallel(true), points: &P8, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 0, glue: 0, layers: &["Flowchart"], text: "", menu: &M45 },
    Def { at: 8, id: "workflow-stages-steps.end-parallel-process", name: "End parallel process", hidden: false, mm: (18.0, 18.0), kind: Kind::Parallel(false), points: &P9, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 0, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 9, id: "workflow-stages-steps.start", name: "Start", hidden: false, mm: (25.0, 25.0), kind: Kind::Start, points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 0, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 10, id: "workflow-stages-steps.enter", name: "Enter", hidden: true, mm: (12.0, 12.0), kind: Kind::Endpoint(true), points: &P10, point_names: &["Left", "Mid", "Right"], line_pt: 0.75, locks: &["LockFormat", "LockTextEdit"], obj: 0, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 11, id: "workflow-stages-steps.exit", name: "Exit", hidden: true, mm: (12.0, 12.0), kind: Kind::Endpoint(false), points: &P10, point_names: &["Left", "Mid", "Right"], line_pt: 0.75, locks: &["LockFormat", "LockTextEdit"], obj: 0, glue: 0, layers: &["Flowchart"], text: "", menu: &[] },
    Def { at: 12, id: "workflow-stages-steps.compound-condition", name: "Compound condition", hidden: true, mm: (55.0, 30.0), kind: Kind::Compound, points: &P5, point_names: &[], line_pt: 0.75, locks: &["LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "Compound condition", menu: &M36 },
];

#[rustfmt::skip]
pub(super) static TERMINATORS: [Def; 2] = [
    Def { at: 1, id: "workflow-terminators-classic.start", name: "Start", hidden: false, mm: (10.0, 10.0), kind: Kind::Terminator(Glyph::Play), points: &P1, point_names: &[], line_pt: 0.75, locks: &["LockAspect", "LockGroup"], obj: 8, glue: 0, layers: &["Flowchart"], text: "", menu: &M37 },
    Def { at: 2, id: "workflow-terminators-classic.terminate", name: "Terminate", hidden: false, mm: (10.0, 10.0), kind: Kind::Terminator(Glyph::Square), points: &P11, point_names: &[], line_pt: 0.24, locks: &["LockAspect", "LockGroup"], obj: 1, glue: 0, layers: &["Flowchart"], text: "", menu: &M37 },
];
