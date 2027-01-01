//! How members are written and how they show.

use super::{diagram, refused, texts};
use crate::ErrorKind;

const MEMBERS: [Row; 24] = [
    ("+a", "+a", false, false, false),
    ("-a", "-a", false, false, false),
    ("#a", "#a", false, false, false),
    ("~a", "~a", false, false, false),
    ("a", "a", false, false, false),
    ("+count$", "+count", false, true, false),
    ("+x*", "+x", false, false, true),
    ("+foo()$ int", "+foo() : int", true, true, false),
    ("+foo() int$", "+foo() : int", true, true, false),
    ("+foo()*", "+foo()", true, false, true),
    ("+foo() int*", "+foo() : int", true, false, true),
    ("foo(int a, int b) bool", "foo(int a, int b) : bool", true, false, false),
    ("+foo() : int", "+foo() : int", true, false, false),
    ("-idCard : IdCard", "-idCard : IdCard", false, false, false),
    ("+List~List~int~~ all", "+List<List<int>> all", false, false, false),
    ("+Map~K, V~ m()", "+Map<K, V> m()", true, false, false),
    ("Map~K, T, V~ m", "Map<K, T, V> m", false, false, false),
    ("List~int m", "List~int m", false, false, false),
    ("a~b~c~", "a<b~c>", false, false, false),
    ("foo)", "foo)", false, false, false),
    (") x", ") x", false, false, false),
    ("foo (x) y", "foo(x) : y", true, false, false),
    ("add(Item~T~ item) List~T~", "add(Item<T> item) : List<T>", true, false, false),
    ("foo(bar(x))", "foo(bar(x))", true, false, false),
];

/// A member as written, as shown, whether it is a method, static and abstract.
type Row = (&'static str, &'static str, bool, bool, bool);

#[test]
fn a_member_is_split_into_its_parts_and_shows_as_mermaid_shows_it() {
    for (written, shown, is_method, is_static, is_abstract) in MEMBERS {
        let found = diagram(&format!("class A{{\n{written}\n}}"));
        let class = &found.classes[0];
        let (members, others) = if is_method { (&class.methods, &class.attributes) } else { (&class.attributes, &class.methods) };
        assert_eq!(texts(members), [shown], "{written}");
        assert!(others.is_empty(), "{written}");
        assert_eq!((members[0].is_static, members[0].is_abstract), (is_static, is_abstract), "{written}");
    }
}

#[test]
fn a_method_with_no_name_before_its_bracket_is_refused() {
    for body in ["class A{\n(x)\n}", "class A{\n+(x)\n}", "class A{\n+() int\n}", "A : (x)"] {
        let error = refused(body);
        assert_eq!(error.kind, ErrorKind::Syntax, "{body}: {error}");
        assert!(error.words.contains("no name"), "{body}: {error}");
    }
}

#[test]
fn a_generic_type_takes_its_angle_brackets_and_keeps_the_number_of_characters() {
    let found = diagram("class A{\nList~List~List~int~~~ deep\n}");
    assert_eq!(texts(&found.classes[0].attributes), ["List<List<List<int>>> deep"]);
}
