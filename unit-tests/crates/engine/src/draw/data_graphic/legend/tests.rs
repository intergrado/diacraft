use super::*;
use crate::draw::data_graphic::definition::{Assignment, OperandKind, Operator};

fn operand(text: &str) -> Option<Operand> {
    Some(Operand { kind: OperandKind::Value, text: text.to_owned() })
}

fn rule(operator: Operator, first: Option<Operand>, second: Option<Operand>) -> Rule {
    Rule { operator, first, second }
}

#[test]
fn a_rule_is_said_by_its_operator_and_its_operands() {
    assert_eq!(rule_label(&rule(Operator::GreaterThan, operand("50"), None)), "greater than 50");
    assert_eq!(rule_label(&rule(Operator::Between, operand("10"), operand("20"))), "between 10 and 20");
    assert_eq!(rule_label(&rule(Operator::NotBetween, operand(" 1 "), operand("2"))), "not between 1 and 2");
    // A rule with an operand missing says its operator and what it has.
    assert_eq!(rule_label(&rule(Operator::Between, operand("10"), None)), "between 10");
    assert_eq!(rule_label(&rule(Operator::Equals, None, None)), "equals");
}

#[test]
fn an_assignment_is_said_by_its_value_or_its_range_as_typed() {
    assert_eq!(matches_label(&Matches::Value(" On ".to_owned())), "On");
    assert_eq!(matches_label(&Matches::Range { from: "75".to_owned(), to: "100".to_owned() }), "75 to 100");
    // A reversed range is said as it was typed.
    assert_eq!(matches_label(&Matches::Range { from: "100".to_owned(), to: "75".to_owned() }), "100 to 75");
}

#[test]
fn a_data_bar_gives_a_sample_and_the_other_types_give_theirs() {
    let bar = Item::new(ItemType::DataBar, "{Progress}");
    assert_eq!(entries_of(&bar), [EntryPlan { mark: Mark::Bar, label: "75".to_owned() }], "a data bar gives a sample that reads 75");
    let text = Item::new(ItemType::Text, "{Status}");
    assert!(entries_of(&text).is_empty(), "a Text item gives no entry");
    let mut colours = Item::new(ItemType::ColorByValue, "{Status}");
    colours.assignments = vec![Assignment { matches: Matches::Value("On".to_owned()), fill: "#00aa00".to_owned(), text_color: None }];
    assert_eq!(entries_of(&colours), [EntryPlan { mark: Mark::Swatch("#00aa00".to_owned()), label: "On".to_owned() }]);
    let mut icons = Item::new(ItemType::IconSet, "{Progress}");
    icons.rules = vec![Rule::default(); 5];
    assert!(entries_of(&icons).is_empty(), "five unused rules give no entry");
    icons.rules[1] = rule(Operator::LessThan, operand("5"), None);
    assert_eq!(entries_of(&icons), [EntryPlan { mark: Mark::Icon, label: "less than 5".to_owned() }]);
}

fn need(heading: f64, entries: &[(f64, f64)]) -> Need {
    Need { heading, entries: entries.to_vec() }
}

#[test]
fn horizontal_puts_the_containers_side_by_side_as_tall_as_the_tallest() {
    let needs = [need(0.5, &[(0.9, 0.2), (0.9, 0.2)]), need(0.5, &[(1.2, 0.2)]), need(0.5, &[])];
    let laid = lay_out(Direction::Horizontal, &needs, (10.0, 8.0), 1.0);
    let boxes: Vec<Box4> = laid.fields.iter().map(|f| f.container).collect();
    // Side by side, touching, with one top and one height.
    assert!((boxes[0].left - 10.0).abs() < 1.0e-9);
    for pair in boxes.windows(2) {
        assert!((pair[1].left - (pair[0].left + pair[0].width)).abs() < 1.0e-9, "{pair:?}");
    }
    assert!(boxes.iter().all(|b| (b.top() - (8.0 - BAND)).abs() < 1.0e-9 && (b.height - boxes[0].height).abs() < 1.0e-9), "under the title band");
    // The outer list is the box of the containers and its title band.
    assert!((laid.outer.left - 10.0).abs() < 1.0e-9 && (laid.outer.top() - 8.0).abs() < 1.0e-9);
    let last = boxes[2];
    assert!((laid.outer.left + laid.outer.width - (last.left + last.width)).abs() < 1.0e-9);
    assert!((laid.outer.height - boxes[0].height - BAND).abs() < 1.0e-9);
}

#[test]
fn vertical_puts_the_containers_one_under_the_next_as_wide_as_the_widest() {
    let needs = [need(0.5, &[(0.9, 0.2), (0.9, 0.2)]), need(0.5, &[(1.2, 0.2)])];
    let laid = lay_out(Direction::Vertical, &needs, (10.0, 8.0), 1.0);
    let boxes: Vec<Box4> = laid.fields.iter().map(|f| f.container).collect();
    assert!((boxes[0].top() - (8.0 - BAND)).abs() < 1.0e-9, "under the title band");
    assert!((boxes[1].top() - boxes[0].bottom).abs() < 1.0e-9, "touching, one under the next");
    assert!(boxes.iter().all(|b| (b.left - 10.0).abs() < 1.0e-9 && (b.width - boxes[0].width).abs() < 1.0e-9));
    assert!((laid.outer.bottom - boxes[1].bottom).abs() < 1.0e-9 && (laid.outer.width - boxes[0].width).abs() < 1.0e-9);
}

#[test]
fn the_entries_lie_one_under_the_next_in_the_inner_list_and_the_list_inside_the_container() {
    let needs = [need(0.5, &[(0.9, 0.2), (0.9, 0.3), (0.9, 0.2)])];
    let laid = lay_out(Direction::Vertical, &needs, (0.0, 5.0), 2.0);
    let field = &laid.fields[0];
    let (c, i) = (field.container, field.inner);
    // The list is inside the container, under the heading band and the margin.
    assert!(i.left > c.left && i.left + i.width < c.left + c.width && i.bottom > c.bottom && i.top() < c.top());
    assert!((c.top() - i.top() - (MARGIN + BAND) * 2.0).abs() < 1.0e-9, "the band and one margin over the list");
    // The first entry is at the top of the list, each next one under it by the spacing, and each as wide as the list.
    assert!((field.entries[0].top() - i.top()).abs() < 1.0e-9);
    for pair in field.entries.windows(2) {
        assert!((pair[0].bottom - pair[1].top() - SPACING * 2.0).abs() < 1.0e-9, "{pair:?}");
    }
    assert!(field.entries.iter().all(|e| (e.left - i.left).abs() < 1.0e-9 && (e.width - i.width).abs() < 1.0e-9));
    assert!(field.entries.last().is_some_and(|e| e.bottom >= i.bottom - 1.0e-9));
}

#[test]
fn a_field_with_no_entry_keeps_a_small_empty_list() {
    let laid = lay_out(Direction::Horizontal, &[need(0.2, &[])], (0.0, 1.0), 1.0);
    let field = &laid.fields[0];
    assert!(field.entries.is_empty());
    assert!(field.inner.height >= EMPTY_LIST - 1.0e-9 && field.inner.width >= MIN_LIST - 1.0e-9);
}

#[test]
fn a_label_longer_than_the_stencil_entry_makes_the_entry_wider_and_a_short_one_does_not() {
    let long = EntryPlan { mark: Mark::Icon, label: "greater than or equal to 1,000,000".to_owned() };
    let short = EntryPlan { mark: Mark::Icon, label: "On".to_owned() };
    assert!(entry_width(&long, 0.7, 1.0) > 0.7);
    assert!((entry_width(&short, 0.7, 1.0) - 0.7).abs() < 1.0e-9);
    assert!(entry_width(&long, 0.7, 2.0) > entry_width(&long, 0.7, 1.0), "a page at a scale takes more drawing units");
}
