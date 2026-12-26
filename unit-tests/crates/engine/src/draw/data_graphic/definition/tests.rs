use diacraft_doc::Document;

use super::{Definition, Item, ItemType, Member, put, saved_members};
use crate::draw::data_graphic::style_master;

#[test]
fn an_item_moves_among_the_items_that_draw_and_a_color_by_value_item_neither_moves_nor_is_passed() {
    let mut list = Definition::new("Moves");
    list.items = vec![
        Item::new(ItemType::ColorByValue, "{D}"),
        Item::new(ItemType::Text, "{A}"),
        Item::new(ItemType::DataBar, "{B}"),
        Item::new(ItemType::IconSet, "{C}"),
    ];
    let order = |d: &Definition| d.items.iter().map(|i| i.field.clone()).collect::<Vec<_>>();
    assert!(list.move_item(3, 1));
    assert_eq!(order(&list), ["{D}", "{C}", "{A}", "{B}"]);
    assert!(list.move_item(1, 2));
    assert_eq!(order(&list), ["{D}", "{A}", "{C}", "{B}"]);
    // Past the colour item, from it, to the same place and out of the list change nothing.
    for (from, to) in [(1, 0), (0, 2), (0, 0), (2, 2), (9, 1), (1, 9)] {
        assert!(!list.move_item(from, to), "{from} to {to}");
        assert_eq!(order(&list), ["{D}", "{A}", "{C}", "{B}"]);
    }
}

/// A draft of Edit Data Graphic, where a new item stands where it was added: a Color by Value item between two that draw.
#[test]
fn an_item_that_draws_does_not_take_the_place_of_a_color_by_value_item_added_before_it() {
    let mut draft = Definition::new("Draft");
    draft.items = vec![Item::new(ItemType::IconSet, "{A}"), Item::new(ItemType::ColorByValue, "{B}"), Item::new(ItemType::IconSet, "{C}")];
    let order = |d: &Definition| d.items.iter().map(|i| i.field.clone()).collect::<Vec<_>>();
    for (from, to) in [(0, 1), (1, 0), (1, 2), (2, 1)] {
        assert!(!draft.move_item(from, to), "{from} to {to}");
        assert_eq!(order(&draft), ["{A}", "{B}", "{C}"]);
    }
    // A move from one to the other is made: both draw.
    assert!(draft.move_item(0, 2));
    assert_eq!(order(&draft), ["{B}", "{C}", "{A}"]);
}

#[test]
fn saved_members_are_the_border_and_then_the_items_that_draw_in_the_reverse_of_the_list() {
    let mut d = Document::new_blank();
    let mut definition = Definition::new("Data Graphic");
    definition.show_border = true;
    definition.items =
        vec![Item::new(ItemType::Text, "{Name}"), Item::new(ItemType::ColorByValue, "{Cost}"), Item::new(ItemType::DataBar, "{Progress}")];
    assert!(put(&mut d, definition).is_ok());
    let (text, bar) = (style_master::find(&d, "Text callout"), style_master::find(&d, "Progress bar"));
    assert!(text.is_some() && bar.is_some() && text != bar);
    // The list is Cost, Name, Progress: the Color by Value item stands first and has no member.
    assert_eq!(
        saved_members(&d, "data graphic"),
        Some(vec![
            Member { item: None, style_master: None, offset: None },
            Member { item: Some(2), style_master: bar, offset: None },
            Member { item: Some(1), style_master: text, offset: None },
        ])
    );
    assert_eq!(saved_members(&d, "No such"), None);
}

#[test]
fn saved_members_without_a_border_are_the_items_alone_and_a_definition_of_colours_has_none() {
    let mut d = Document::new_blank();
    let mut definition = Definition::new("Colours");
    definition.items = vec![Item::new(ItemType::ColorByValue, "{Cost}")];
    assert!(put(&mut d, definition).is_ok());
    assert_eq!(saved_members(&d, "Colours"), Some(Vec::new()));
}
