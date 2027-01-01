use super::*;

/// A cell `name` of the value `value`, with the attributes `more` beside.
fn cell(name: &str, value: &str, more: &[(&str, &str)]) -> Node {
    let mut attrs = vec![("N".to_owned(), name.to_owned()), ("V".to_owned(), value.to_owned())];
    attrs.extend(more.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())));
    Node::El(El { name: "diacraft:Cell".to_owned(), attrs, children: Vec::new() })
}

/// The entry of a group whose sheet holds `cells`, with `more` attributes beside its key.
fn entry(cells: Vec<Node>, more: &[(&str, &str)]) -> El {
    let mut attrs = vec![("page".to_owned(), "page1".to_owned())];
    attrs.extend(more.iter().map(|(key, value)| ((*key).to_owned(), (*value).to_owned())));
    let sheet = El { name: "diacraft:sheet".to_owned(), attrs: Vec::new(), children: cells };
    El { name: "diacraft:group".to_owned(), attrs, children: vec![Node::El(sheet)] }
}

/// The names of the cells in the sheet of `entry`, and `None` for an entry with no sheet.
fn names(entry: &El) -> Option<Vec<&str>> {
    let Some(Node::El(sheet)) = entry.children.first() else { return None };
    let names = sheet.children.iter().filter_map(|node| if let Node::El(cell) = node { cell.attr("N") } else { None });
    Some(names.collect())
}

/// A gate that found the groups `worded` with words on their faces.
fn gate(worded: &[u32]) -> Gate<'static> {
    let mut gate = Gate::empty();
    gate.worded = worded.iter().copied().collect();
    gate
}

/// The margins and the place up and down leave the entry of a group with words, a sheet with nothing else goes with them, and the entry of a group with none keeps them.
#[test]
fn what_a_face_says_leaves_the_entry_of_a_group_with_words_alone() {
    let block = || {
        let margins = ["BottomMargin", "LeftMargin", "RightMargin", "TopMargin"].map(|name| cell(name, "0.05", &[("U", "CM")]));
        margins.into_iter().chain([cell("VerticalAlign", "1", &[])]).collect::<Vec<Node>>()
    };
    let with_more = block().into_iter().chain([cell("NoObjHandles", "1", &[])]).collect();
    let mut made = vec![(1, entry(block(), &[])), (2, entry(with_more, &[])), (3, entry(block(), &[]))];
    let mut gate = gate(&[1, 2]);
    assert_eq!(left_out(&mut made, &mut gate), HashSet::from([1, 2]));
    assert!(gate.worded.is_empty(), "the next page's groups are found anew");
    assert_eq!(names(&made[0].1), None);
    assert_eq!(names(&made[1].1), Some(vec!["NoObjHandles"]));
    assert_eq!(names(&made[2].1).map(|names| names.len()), Some(5));
}

/// A formula, an error, a text and a place that is none of the three stay data, since the style of a face says none of them.
#[test]
fn a_cell_the_style_of_a_face_cannot_say_stays_in_the_entry() {
    let cells = [
        cell("LeftMargin", "0.05", &[("F", "Height*0.1")]),
        cell("RightMargin", "0.05", &[("E", "#REF!")]),
        cell("TopMargin", "wide", &[]),
        cell("BottomMargin", "inf", &[]),
        cell("VerticalAlign", "3", &[]),
        cell("TxtWidth", "1", &[]),
    ];
    let mut made = vec![(1, entry(cells.to_vec(), &[]))];
    left_out(&mut made, &mut gate(&[1]));
    assert_eq!(names(&made[0].1).map(|names| names.len()), Some(6));
}

/// The entry of the file is compared without what a face says when the group has words now, and whole when it lost them, and never with an entry whose attributes say another thing.
#[test]
fn the_entry_of_the_file_is_read_as_the_group_stands_now() {
    let read = entry(vec![cell("LeftMargin", "0.05", &[])], &[("name", "g")]);
    // (The key is no data: a group of another name is the same group to a flat drawing.)
    let now = entry(Vec::new(), &[("name", "h")]);
    assert_eq!(read_beside(&read, &now, true).as_deref().map(names), Some(None));
    assert_eq!(read_beside(&read, &now, false).as_deref().map(names), Some(Some(vec!["LeftMargin"])));
    let linked = entry(Vec::new(), &[("master", "3")]);
    assert_eq!(read_beside(&read, &linked, true), None);
}

/// The margins of a face that goes with the save go out of the entry of the file with it, and the rest of the entry stays.
#[test]
fn the_margins_of_a_face_that_goes_are_none_of_the_files() {
    let read = entry(vec![cell("LeftMargin", "0.2", &[]), cell("VerticalAlign", "0", &[]), cell("NoObjHandles", "1", &[])], &[("name", "g")]);
    assert_eq!(names(&without_a_lost_face(&read, true)), Some(vec!["NoObjHandles"]));
    assert_eq!(*without_a_lost_face(&read, false), read);
    assert!(without_a_lost_face(&entry(vec![cell("LeftMargin", "0.2", &[])], &[]), true).children.is_empty());
}

/// The entry of the file is compared without the margins that a face says and the model has none of, and only for a group with a face that holds words, or held some.
#[test]
fn the_entry_of_the_file_is_compared_without_the_margins_that_the_model_has_none_of() {
    let read = entry(vec![cell("LeftMargin", "0.05", &[]), cell("TopMargin", "0.05", &[]), cell("NoObjHandles", "1", &[])], &[]);
    let saved = entry(vec![cell("NoObjHandles", "1", &[])], &[]);
    assert_eq!(names(&beside_the_model(&read, &saved, true)), Some(vec!["NoObjHandles"]));
    assert_eq!(*beside_the_model(&read, &saved, false), read, "a group with no words has no face that says them");
    // A margin that the model holds is compared, the file's own or another.
    let typed = entry(vec![cell("LeftMargin", "0.2", &[]), cell("NoObjHandles", "1", &[])], &[]);
    assert_eq!(names(&beside_the_model(&read, &typed, true)), Some(vec!["LeftMargin", "NoObjHandles"]));
    // A group whose words are all it had is as one that holds nothing.
    let words_alone = entry(vec![cell("LeftMargin", "0.05", &[])], &[]);
    assert!(beside_the_model(&words_alone, &entry(Vec::new(), &[]), true).children.is_empty());
}

/// The group 1 of a page of a blank drawing, whose root gives the words of every shape the margins of 0.05555556 and the middle of their block.
fn blank_with_a_group() -> diacraft_doc::Document {
    let member = diacraft_doc::Shape { id: 2, ..diacraft_doc::Shape::default() };
    let group = diacraft_doc::Shape { id: 1, children: std::iter::once(std::sync::Arc::new(member)).collect(), ..diacraft_doc::Shape::default() };
    let mut page = diacraft_doc::Page::new(0, "page1");
    page.shapes.push(std::sync::Arc::new(group));
    let mut doc = diacraft_doc::Document::new_blank();
    doc.pages = std::iter::once(std::sync::Arc::new(page)).collect();
    doc
}

/// The margins a group has without a cell of its own are left out where the file has none, and another margin, one the file has and a cell that no face says stay.
#[test]
fn the_margins_a_group_has_anyway_are_no_data_of_it() {
    let doc = blank_with_a_group();
    let resolver = diacraft_doc::Resolver::new(&doc);
    let usual = UsualBlock::new(&resolver, doc.pages.get(0).expect("the page"));
    let mut steps = Steps::new(1_000);
    let nothing = entry(Vec::new(), &[]);
    let block = [("LeftMargin", "0.055555560000000004"), ("RightMargin", "0.2"), ("TopMargin", "0.05555556"), ("VerticalAlign", "1")];
    let now = entry(block.iter().map(|(name, value)| cell(name, value, &[])).chain([cell("NoObjHandles", "1", &[])]).collect(), &[]);
    assert_eq!(names(&without_the_usual(&now, &nothing, (1, &usual), &mut steps)), Some(vec!["RightMargin", "NoObjHandles"]));
    // The file has the top margin, so the two are compared by it.
    let read = entry(vec![cell("TopMargin", "0.05555556", &[])], &[]);
    assert_eq!(names(&without_the_usual(&now, &read, (1, &usual), &mut steps)), Some(vec!["RightMargin", "TopMargin", "NoObjHandles"]));
    // A formula is a person's, whatever it comes to, and a sheet that is left with nothing goes too.
    let formula = entry(vec![cell("LeftMargin", "0.05555556", &[("F", "Height*0.1")])], &[]);
    assert_eq!(*without_the_usual(&formula, &nothing, (1, &usual), &mut steps), formula);
    let margin_alone = entry(vec![cell("LeftMargin", "0.05555556", &[])], &[]);
    assert!(without_the_usual(&margin_alone, &nothing, (1, &usual), &mut steps).children.is_empty());
    // Nobody can say what a shape that is no group of the page has.
    assert_eq!(*without_the_usual(&margin_alone, &nothing, (7, &usual), &mut steps), margin_alone);
}
