use std::sync::Arc;

use diacraft_bpmn::write::model::{Key, Role, RoleKind};
use diacraft_doc::{Cell, CellAddr, Document, RowKey, Value};

use super::Roles;

fn drawing(rows: &[(&str, &str)]) -> Document {
    let mut doc = Document::new_blank();
    let sheet = Arc::make_mut(&mut doc.sheet);
    for (row, value) in rows {
        let cell = Cell::constant(Value::from_text(value)).with_unit("STR");
        sheet.set_cell(&CellAddr::in_row("User", None, RowKey::name(row), "Value"), cell).unwrap();
    }
    doc
}

fn clerk_and_printer() -> Document {
    drawing(&[("BpmnResources", "Clerk;Printer"), ("BpmnResource_1", "Clerk"), ("BpmnResource_3", "Printer"), ("BpmnResource_3_Kind", "Entity")])
}

fn who(responsible: &str, informed: &str) -> [String; 4] {
    [responsible.to_owned(), String::new(), String::new(), informed.to_owned()]
}

fn role(kind: RoleKind, resource: Key) -> Role {
    Role { kind, resource }
}

#[test]
fn the_roles_come_in_their_order_and_a_name_counts_once() {
    let doc = clerk_and_printer();
    let mut roles = Roles::new(&doc, &[]);
    let found = roles.of(1, 7, &who("Clerk;clerk", "Printer; Boss"));
    assert_eq!(
        found,
        [role(RoleKind::Responsible, Key::Resource(1)), role(RoleKind::Informed, Key::Resource(3)), role(RoleKind::Informed, Key::OtherResource(1)),]
    );
    let resources = roles.resources();
    let named: Vec<(Key, &str, bool)> = resources.iter().map(|r| (r.key, &*r.name, r.is_entity)).collect();
    assert_eq!(named, [(Key::Resource(1), "Clerk", false), (Key::Resource(3), "Printer", true), (Key::OtherResource(1), "Boss", false)]);
}

#[test]
fn the_simulation_adds_a_role_for_each_resource_that_is_not_responsible_already() {
    let doc = clerk_and_printer();
    let mut roles = Roles::new(&doc, &[(1, 7, 3), (1, 7, 1), (1, 7, 3), (1, 7, 9), (1, 8, 1)]);
    let found = roles.of(1, 7, &who("Clerk", ""));
    assert_eq!(found, [role(RoleKind::Responsible, Key::Resource(1)), role(RoleKind::Simulation, Key::Resource(3))]);
}

#[test]
fn a_name_the_list_lacks_is_one_resource_however_often_it_is_named() {
    let doc = drawing(&[]);
    let mut roles = Roles::new(&doc, &[]);
    roles.of(1, 7, &who("Boss", ""));
    roles.of(1, 8, &who("boss", "Boss"));
    assert_eq!(roles.resources().len(), 1);
}

#[test]
fn a_name_in_the_joined_row_alone_is_a_role_and_a_name_that_is_none_is_left_out() {
    let doc = drawing(&[("BpmnResources", "Ghost;Kept"), ("BpmnResource_2", "Kept"), ("BpmnResource_4", "A;B"), ("BpmnResource_1000001", "Far")]);
    let resources = Roles::new(&doc, &[]).resources();
    let named: Vec<(Key, &str)> = resources.iter().map(|r| (r.key, &*r.name)).collect();
    assert_eq!(named, [(Key::OtherResource(1), "Ghost"), (Key::Resource(2), "Kept")]);
}
