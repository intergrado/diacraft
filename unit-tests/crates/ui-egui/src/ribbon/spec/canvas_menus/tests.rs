use super::*;

use crate::ribbon::spec::{Ctl, Kind};

fn row<'a>(menu: &'a [Ctl], id: &str) -> &'a Ctl {
    menu.iter().find(|c| c.id == id).unwrap_or_else(|| panic!("{id} is not in the menu"))
}

#[test]
fn the_container_menu_begins_with_add_to_new_container() {
    let container = row(CANVAS_MENU, "CanvasContainer");
    let first = container.items.first().expect("the Container submenu has rows");
    assert_eq!(first.id, "ContainerAddToNew", "the first row adds a new container");
    assert_eq!(first.command, Some("window.containerAdd"));
    assert_eq!(first.label, "Add to New Container", "a person does not read Container, then Container");
    assert_eq!(
        container.items.iter().map(|c| c.id).collect::<Vec<_>>(),
        ["ContainerAddToNew", "ContainerAddToUnderlying", "ContainerRemoveFromContainer"]
    );
}

#[test]
fn the_data_menu_holds_data_graphic_fields_and_remove_data_graphic() {
    let data = row(CANVAS_MENU, "CanvasData");
    let ids: Vec<&str> = data.items.iter().map(|c| c.id).collect();
    assert_eq!(
        ids,
        [
            "CanvasShapeData",
            "CanvasDefineShapeData",
            "CanvasDataGraphicFields",
            "CanvasEditDataGraphic",
            "CanvasRemoveDataGraphic",
            "CanvasShowLinkedRow",
            "CanvasUnlinkRow"
        ]
    );
    let fields = row(data.items, "CanvasDataGraphicFields");
    assert_eq!(
        (fields.label, fields.kind, fields.command, fields.args),
        ("Data Graphic Fields", Kind::Check, Some("window.pane"), r#"{"pane":"data_graphic_fields"}"#)
    );
    let remove = row(data.items, "CanvasRemoveDataGraphic");
    assert_eq!(
        (remove.label, remove.command),
        ("Remove Data Graphic", Some("data_graphic.remove")),
        "a command of a menu, not the word of the gallery's tile"
    );
}

#[test]
fn the_text_menu_has_spelling_among_the_text_rows() {
    let ids: Vec<&str> = TEXT_MENU.iter().map(|c| c.id).collect();
    let at = ids.iter().position(|id| *id == "TextSpelling").unwrap_or_else(|| panic!("the text menu has no Spelling row: {ids:?}"));
    assert_eq!((TEXT_MENU[at].label, TEXT_MENU[at].command), ("Spelling", Some("window.spelling")));
    let field = ids.iter().position(|id| *id == "TextInsertField").unwrap_or_else(|| panic!("no Insert Field row: {ids:?}"));
    let ruler = ids.iter().position(|id| *id == "TextRuler").unwrap_or_else(|| panic!("no Text Ruler row: {ids:?}"));
    assert!(at > field && at < ruler, "Spelling stands after Insert Field and before Text Ruler: {ids:?}");
}

#[test]
fn the_connector_menu_has_the_shape_rows_in_their_order() {
    let ids: Vec<&str> = CONNECTOR_MENU.iter().map(|c| c.id).collect();
    assert_eq!(
        ids,
        [
            "ConnectorCut",
            "ConnectorCopy",
            "ConnectorPaste",
            "ConnectorCopyDrawio",
            "ConnectorCopyExcalidraw",
            "ConnectorCopyMermaid",
            "ConnectorDelete",
            "ConnectorGroupMenu",
            "ConnectorContainer",
            "ConnectorHyperlink",
            "ConnectorAddComment",
            "ConnectorEditText",
            "ConnectorData",
            "ConnectorFormatShape",
            "ConnectorBringToFront",
            "ConnectorSendToBack",
            "ConnectorRightAngleConnector",
            "ConnectorStraightConnector",
            "ConnectorCurvedConnector",
            "ConnectorReverseEnds",
            "ConnectorResetConnector",
            "ConnectorReroute"
        ]
    );
}

#[test]
fn the_new_connector_rows_have_the_shape_menus_captions_commands_and_submenus() {
    for (shape_id, connector_id) in [
        ("CanvasGroupMenu", "ConnectorGroupMenu"),
        ("CanvasContainer", "ConnectorContainer"),
        ("CanvasHyperlink", "ConnectorHyperlink"),
        ("CanvasAddComment", "ConnectorAddComment"),
        ("CanvasData", "ConnectorData"),
        ("CanvasFormatShape", "ConnectorFormatShape"),
    ] {
        let shape = row(CANVAS_MENU, shape_id);
        let connector = row(CONNECTOR_MENU, connector_id);
        assert_eq!(connector.label, shape.label, "{connector_id} caption");
        assert_eq!(connector.command, shape.command, "{connector_id} command");
        assert_eq!(connector.args, shape.args, "{connector_id} args");
        let shape_items: Vec<&str> = shape.items.iter().map(|c| c.id).collect();
        let connector_items: Vec<&str> = connector.items.iter().map(|c| c.id).collect();
        assert_eq!(connector_items, shape_items, "{connector_id} submenu");
    }
}
