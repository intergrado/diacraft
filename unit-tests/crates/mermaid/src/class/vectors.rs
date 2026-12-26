//! The test vectors, one test each, as far as they end in values.

use super::{class_of, diagram, labels, names, noted, refused, texts, whole};
use crate::header::Direction;
use crate::notes::class;
use crate::{ClassMark, ErrorKind, Kind, Paint, kind_of, read_class};

#[test]
fn a_class_with_a_body_holds_its_attributes_and_methods_apart() {
    let found = diagram("class Duck{\n+String beakColor\n+swim()\n+quack() bool\n}");
    assert_eq!(labels(&found), ["Duck"]);
    let duck = &found.classes[0];
    assert_eq!(duck.name, "Duck");
    assert_eq!(texts(&duck.attributes), ["+String beakColor"]);
    assert_eq!(texts(&duck.methods), ["+swim()", "+quack() : bool"]);
    assert!(found.notes.iter().next().is_none(), "{:?}", found.notes);
    assert_eq!(found.direction, Direction::TopToBottom);
    assert!(found.relations.is_empty() && found.namespaces.is_empty() && found.remarks.is_empty());
}

#[test]
fn member_statements_add_to_a_class_and_may_hold_a_colon_of_their_own() {
    let found = diagram("class A\nA : +int age\nA: -x : int\nB : run()");
    assert_eq!(names(&found), ["A", "B"]);
    assert_eq!(texts(&found.classes[0].attributes), ["+int age", "-x : int"]);
    assert!(found.classes[1].attributes.is_empty());
    assert_eq!(texts(&found.classes[1].methods), ["run()"]);
}

#[test]
fn generic_types_show_angle_brackets_in_the_name_and_in_members() {
    let found = diagram("class Square~Shape~{\nList~int~ position\nsetPoints(List~int~ points)\n+getMatrix() List~List~int~~\n~Map~K, V~ m\n}");
    let square = &found.classes[0];
    assert_eq!((square.name.as_str(), square.label.as_str()), ("Square", "Square<Shape>"));
    assert_eq!(texts(&square.attributes), ["List<int> position", "~Map<K, V> m"]);
    assert_eq!(texts(&square.methods), ["setPoints(List<int> points)", "+getMatrix() : List<List<int>>"]);
    assert!(found.notes.get(class::LABEL_MARKUP_AS_TEXT).is_none(), "the brackets of a type are no tags");
}

#[test]
fn a_classifier_makes_a_member_static_or_abstract_and_is_not_shown() {
    let found = diagram("class A{\n+count$\n+draw()*\n+make()$ A\n}");
    let a = &found.classes[0];
    assert_eq!(texts(&a.attributes), ["+count"]);
    assert_eq!(texts(&a.methods), ["+draw()", "+make() : A"]);
    let flags = |members: &[crate::Member]| members.iter().map(|member| (member.is_static, member.is_abstract)).collect::<Vec<_>>();
    assert_eq!(flags(&a.attributes), [(true, false)]);
    assert_eq!(flags(&a.methods), [(false, true), (true, false)]);
}

#[test]
fn annotations_stand_in_the_statement_the_body_or_on_a_line_after_the_class() {
    let found = diagram("class S <<interface>>\nclass C{\n<<enumeration>>\nRED\n}\nclass V\n<<Service>> V");
    assert_eq!(class_of(&found, "S").keywords, ["interface"]);
    assert_eq!(class_of(&found, "C").keywords, ["enumeration"]);
    assert_eq!(texts(&class_of(&found, "C").attributes), ["RED"]);
    assert_eq!(class_of(&found, "V").keywords, ["Service"]);
    let error = refused("<<x>> Z");
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(2)), "{}", error.words);
}

#[test]
fn a_label_and_a_name_in_backticks_are_what_a_class_shows() {
    let found = diagram("class A[\"Animal, with *!\"]\nclass `Car Class`\n`Car Class` --> A : has");
    assert_eq!(names(&found), ["A", "Car Class"]);
    assert_eq!(labels(&found), ["Animal, with *!", "Car Class"]);
    let relation = &found.relations[0];
    assert_eq!((relation.left.class, relation.right.class, relation.label.as_str()), (1, 0, "has"));
    assert_eq!((relation.left.mark, relation.right.mark, relation.is_dotted), (None, Some(ClassMark::Arrow), false));
}

/// The documentation's eight kinds, and each with its mark at the other end.
#[test]
fn the_eight_kinds_of_relation_put_their_marks_at_the_class_they_stand_beside() {
    use ClassMark::{Arrow, FilledDiamond, HollowDiamond, Triangle};
    for (written, left, right, is_dotted) in [
        ("<|--", Some(Triangle), None, false),
        ("*--", Some(FilledDiamond), None, false),
        ("o--", Some(HollowDiamond), None, false),
        ("-->", None, Some(Arrow), false),
        ("--", None, None, false),
        ("..>", None, Some(Arrow), true),
        ("..|>", None, Some(Triangle), true),
        ("..", None, None, true),
        ("--|>", None, Some(Triangle), false),
        ("--*", None, Some(FilledDiamond), false),
        ("--o", None, Some(HollowDiamond), false),
        ("<--", Some(Arrow), None, false),
        ("<..", Some(Arrow), None, true),
        ("<|..", Some(Triangle), None, true),
    ] {
        let found = diagram(&format!("A {written} B"));
        assert_eq!(names(&found), ["A", "B"], "{written}");
        let relation = &found.relations[0];
        assert_eq!((relation.left.class, relation.right.class), (0, 1), "{written}");
        assert_eq!((relation.left.mark, relation.right.mark, relation.is_dotted), (left, right, is_dotted), "{written}");
    }
}

#[test]
fn a_relation_may_have_a_mark_at_both_ends_and_no_blank_round_its_line() {
    use ClassMark::{Arrow, FilledDiamond, HollowDiamond, Triangle};
    let marks = |body: &str| {
        let relation = diagram(body).relations.remove(0);
        (relation.left.mark, relation.right.mark)
    };
    assert_eq!(marks("A <|--|> B"), (Some(Triangle), Some(Triangle)));
    assert_eq!(marks("A o--> B"), (Some(HollowDiamond), Some(Arrow)));
    assert_eq!(marks("A *--* B"), (Some(FilledDiamond), Some(FilledDiamond)));
    let found = diagram("Foo--Bar");
    assert_eq!(names(&found), ["Foo", "Bar"]);
    assert_eq!((found.relations[0].left.mark, found.relations[0].right.mark), (None, None));
}

#[test]
fn the_classes_of_a_namespace_are_in_it_and_the_relations_stand_outside() {
    let found = diagram("namespace Shapes {\nclass Triangle\nclass Square\n}\nclass Main\nMain --> Square");
    assert_eq!(names(&found), ["Triangle", "Square", "Main"]);
    assert_eq!(found.relations.len(), 1);
    assert_eq!(found.namespaces.len(), 1);
    let shapes = &found.namespaces[0];
    assert_eq!((shapes.label.as_str(), shapes.parent, shapes.is_written), ("Shapes", None, true));
    assert_eq!(found.classes.iter().map(|class| class.namespace).collect::<Vec<_>>(), [Some(0), Some(0), None]);
}

#[test]
fn a_dotted_name_of_a_namespace_makes_its_parents_and_the_label_goes_to_the_last() {
    let found = diagram("namespace A.B[\"Deep\"] {\nclass X\n}");
    let spaces: Vec<_> = found.namespaces.iter().map(|space| (space.label.as_str(), space.parent, space.is_written)).collect();
    assert_eq!(spaces, [("A", None, false), ("Deep", Some(0), true)]);
    assert_eq!(found.classes[0].namespace, Some(1));
}

#[test]
fn a_note_stands_alone_or_is_for_a_class_that_may_come_later() {
    let found = diagram("note \"General\"\nnote for A \"of A\"\nclass A\nnote for Z \"lost\"");
    let remarks: Vec<_> = found.remarks.iter().map(|remark| (remark.text.as_str(), remark.class, remark.is_lost)).collect();
    assert_eq!(remarks, [("General", None, false), ("of A", Some(0), false), ("lost", None, true)]);
    assert_eq!(names(&found), ["A"]);
}

#[test]
fn styles_are_read_and_attached_in_the_order_they_apply() {
    let found = diagram("class A:::hot\nclassDef hot fill:#f96,stroke:#333\nstyle A color:red");
    assert_eq!(found.classes[0].styles, [0, 1]);
    assert_eq!(found.styles[0].fill, Some(Paint::Colour("#f96".to_owned())));
    assert_eq!(found.styles[0].stroke, Some(Paint::Colour("#333".to_owned())));
    assert_eq!(found.styles[1].colour.as_deref(), Some("red"));
    let found = diagram("classDef default fill:red\nclassDef hot stroke:blue\nclass A\nclass B\ncssClass \"A, B\" hot\nstyle B fill:lime");
    let styles = |name: &str| class_of(&found, name).styles.clone();
    assert_eq!((styles("A"), styles("B")), (vec![0, 1], vec![0, 1, 2]));
    let found = diagram("class A:::nothing\ncssClass \"Ghost\" hot\nclassDef hot fill:red\nstyle Ghost fill:red");
    assert_eq!(noted(&found, class::STYLE_UNSUPPORTED).0, 3);
    assert!(found.classes[0].styles.is_empty());
}

#[test]
fn a_lollipop_is_an_interface_of_its_own_each_time() {
    let found = diagram("Class01 --() bar\nClass02 --() bar");
    assert_eq!(names(&found), ["Class01", "bar", "Class02", "bar"]);
    assert_eq!(found.classes.iter().map(|class| class.is_lollipop).collect::<Vec<_>>(), [false, true, false, true]);
    let ends: Vec<_> = found.relations.iter().map(|relation| (relation.left.class, relation.right.class, relation.right.mark)).collect();
    assert_eq!(ends, [(0, 1, None), (2, 3, None)]);
    let found = diagram("bar ()-- foo\nx ()--() y");
    assert_eq!(found.classes.iter().map(|class| class.is_lollipop).collect::<Vec<_>>(), [true, false, true, true]);
}

#[test]
fn an_interaction_is_counted_by_its_class_and_nothing_of_it_is_kept() {
    let found = diagram("class A\nlink A \"https://example.com\" \"tip\"\nclick A call run()\ncallback A \"go\"");
    assert_eq!(noted(&found, class::CLICK_IGNORED), (3, vec!["A".to_owned()]));
    assert!(!format!("{found:?}").contains("example.com"));
    assert_eq!(names(&found), ["A"]);
}

#[test]
fn a_comment_may_follow_a_statement_and_what_is_no_statement_is_refused_on_its_line() {
    let error = refused("class A{\n+x");
    assert_eq!((error.kind.clone(), error.line), (ErrorKind::Syntax, Some(2)), "{}", error.words);
    assert!(error.words.contains("brace"), "{}", error.words);
    let error = refused("A -- ");
    assert_eq!((error.kind.clone(), error.line), (ErrorKind::Syntax, Some(2)), "{}", error.words);
    assert_eq!(names(&diagram("class A %% a comment")), ["A"]);
    let error = refused("A => B");
    assert_eq!((error.kind.clone(), error.line), (ErrorKind::Syntax, Some(2)), "{}", error.words);
}

#[test]
fn only_the_header_alone_claims_a_paste_and_another_letter_case_is_a_mistake_of_the_header() {
    assert_eq!(kind_of("classDiagram of the shop"), None);
    assert_eq!(kind_of("classDiagram\nA <|-- B"), Some(Kind::Class));
    assert_eq!(kind_of("classDiagram-v2\nclass A"), Some(Kind::Class));
    let error = read_class(b"classdiagram\nclass A").unwrap_err();
    assert_eq!((error.kind, error.line), (ErrorKind::Syntax, Some(1)), "{}", error.words);
    assert!(error.words.contains("classDiagram"), "{}", error.words);
    assert_eq!(names(&whole("classDiagram-v2\nclass A")), ["A"]);
}

#[test]
fn two_relations_between_the_same_classes_are_two_and_a_class_may_relate_to_itself() {
    let found = diagram("A --> B : one<br>two #9829;\nA --> B\nA --> A");
    assert_eq!(names(&found), ["A", "B"]);
    let relations: Vec<_> = found.relations.iter().map(|relation| (relation.left.class, relation.right.class, relation.label.as_str())).collect();
    assert_eq!(relations, [(0, 1, "one\ntwo ♥"), (0, 1, ""), (0, 0, "")]);
}

#[test]
fn a_member_named_direction_is_a_member_and_the_last_direction_counts() {
    let found = diagram("A : direction TB\ndirection LR\nA --> B");
    assert_eq!(texts(&class_of(&found, "A").attributes), ["direction TB"]);
    assert_eq!(found.direction, Direction::LeftToRight);
    assert_eq!(diagram("direction BT\ndirection RL").direction, Direction::RightToLeft);
    assert_eq!(names(&diagram("direction --> B")), ["direction", "B"]);
    assert_eq!(refused("direction TD").line, Some(2));
}

#[test]
fn accessible_texts_are_kept_and_front_matter_is_counted() {
    let found = diagram("accTitle: T\naccDescr {\none\ntwo\n}\nclass A");
    assert_eq!(found.title.as_deref(), Some("T"));
    assert_eq!(found.description.as_deref(), Some("one\ntwo"));
    let found = whole("---\nconfig:\n  class:\n    hideEmptyMembersBox: true\n---\nclassDiagram\nclass A");
    assert_eq!(noted(&found, class::CONFIG_IGNORED), (1, vec!["config".to_owned()]));
    assert_eq!(diagram("accDescr: short").description.as_deref(), Some("short"));
}

/// A header alone is an empty diagram, and the first generic type counts.
#[test]
fn a_header_alone_is_empty_and_the_first_generic_type_and_the_last_label_count() {
    let found = diagram("");
    assert!(found.classes.is_empty() && found.relations.is_empty());
    assert_eq!(labels(&diagram("class A~T~\nclass A~U~")), ["A<T>"]);
    assert_eq!(labels(&diagram("class A[\"one\"]\nclass A[\"two\"]")), ["two"]);
    assert_eq!(labels(&diagram("class Map~K, V~")), ["Map<K, V>"]);
    assert_eq!(labels(&diagram("A~List~int~~ --> B~T~")), ["A<List<int>>", "B<T>"]);
    assert_eq!(names(&diagram("Alone\nclass B")), ["B"], "a name alone does nothing");
}

/// Multiplicities, and an `o` that touches a letter is part of a name.
#[test]
fn multiplicities_stand_between_their_class_and_the_line_and_an_o_beside_a_letter_is_a_name() {
    let found = diagram("Customer \"1\" --> \"0..*\" Ticket : buys");
    let relation = &found.relations[0];
    assert_eq!((relation.left.count.as_str(), relation.right.count.as_str(), relation.label.as_str()), ("1", "0..*", "buys"));
    assert_eq!(names(&found), ["Customer", "Ticket"]);
    assert_eq!(names(&diagram("A o-- B")), ["A", "B"]);
    assert_eq!(names(&diagram("A --oB")), ["A", "oB"]);
    assert_eq!(diagram("A --oB").relations[0].right.mark, None);
    assert_eq!(diagram("A --o B").relations[0].right.mark, Some(ClassMark::HollowDiamond));
    assert_eq!(names(&diagram("Ao-- B")), ["Ao", "B"]);
    assert_eq!(names(&diagram("A-B --> C.D")), ["A-B", "C.D"]);
    assert_eq!(names(&diagram("A..>B")), ["A", "B"]);
    assert_eq!(diagram("`A`o--`B`").relations[0].left.mark, Some(ClassMark::HollowDiamond));
}

/// A `;` at the end of a statement goes, but not the one of an entity code, and a comment does not stand inside quotes.
#[test]
fn a_semicolon_and_a_comment_end_a_statement_outside_quotes() {
    let found = diagram("class A; %% c\nA : name; %% d\nA : say \"%%\" now\nA : #9829;\nA --> B : x;");
    assert_eq!(texts(&class_of(&found, "A").attributes), ["name", "say \"%%\" now", "♥"]);
    assert_eq!(found.relations[0].label, "x");
    let found = diagram("class B {\n+a; %% c\n+\"%%\" b\n}");
    assert_eq!(texts(&found.classes[0].attributes), ["+a", "+\"%%\" b"]);
    let found = diagram("class A { +x }");
    assert_eq!(texts(&found.classes[0].attributes), ["+x"]);
    assert!(diagram("class A {}").classes[0].attributes.is_empty());
}

/// A Markdown string's marks are not shown, in a label and in a relation's label.
#[test]
fn a_markdown_string_shows_its_words() {
    let found = diagram("class A[\"`**bold** one`\"]\nA --> B : \"`_two_`\"\nnote \"`*three*`\"");
    assert_eq!(found.classes[0].label, "bold one");
    assert_eq!(found.relations[0].label, "two");
    assert_eq!(found.remarks[0].text, "three");
}
