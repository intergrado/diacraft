//! Keyed children whose order is content (`Keyed::ordered`): they are compared by their key, and another order of those both sides have is one difference of their parent, however many
//! moved. A child on one side only is no other order. The lists are this file's own: `c` and `e` say that their order is content, and `d` does not.

use diacraft_container::canon::{ContentDiff, Definition, Difference, Entry, Found, FreeNames, KeyFold, Keyed, Name, Rules, compare_entries};
use diacraft_container::{Work, XmlLimits};

const NAME_N: &[Name] = &[n("n")];

const RULES: Rules = Rules {
    keyed: &[
        Keyed { child: n("c"), key: NAME_N, fold: KeyFold::Exact, ordered: true },
        Keyed { child: n("d"), key: NAME_N, fold: KeyFold::Exact, ordered: false },
        Keyed { child: n("e"), key: NAME_N, fold: KeyFold::Exact, ordered: true },
    ],
    ..Rules::NONE
};

/// [`RULES`] with free names: the definitions `Def` of the container `Autos`.
const FREE: Rules = Rules {
    free_names: &[FreeNames {
        container: n("Autos"),
        definitions: &[Definition { element: n("Def"), family: None }],
        name: n("name"),
        references: &[],
        definition_references: &[],
        scopes: &[],
    }],
    ..RULES
};

const fn n(local: &'static str) -> Name {
    Name { ns: "", local }
}

fn counted(a: &str, b: &str, rules: &Rules) -> (ContentDiff, Work) {
    let mut work = Work::default();
    let (ea, eb) = ([Entry { name: "/p.xml", xml: true, bytes: a.as_bytes() }], [Entry { name: "/p.xml", xml: true, bytes: b.as_bytes() }]);
    let diff = compare_entries(&ea, &eb, true, rules, &XmlLimits::default(), &mut work).unwrap();
    (diff, work)
}

/// The differences as `(kind, path)` and how many of them are keyed children in another order, the same whichever side is first.
fn found(a: &str, b: &str) -> (Vec<(Found, String)>, u64) {
    let (ab, ba) = (counted(a, b, &RULES).0, counted(b, a, &RULES).0);
    assert_eq!((ab.count, ab.keyed_orders), (ba.count, ba.keyed_orders), "the counts are symmetric: {a} against {b}");
    assert_eq!(ab.count, ab.shown.len() as u64);
    (ab.shown.into_iter().map(|d| (d.found, d.path)).collect(), ab.keyed_orders)
}

/// The `c` children of these names, each with a value that is its own.
fn list(names: &[&str]) -> String {
    names.iter().map(|name| format!("<c n=\"{name}\" v=\"{name}\"/>")).collect()
}

fn r(inner: &str) -> String {
    format!("<r>{inner}</r>")
}

fn one_order(path: &str) -> (Vec<(Found, String)>, u64) {
    (vec![(Found::Order, path.to_owned())], 1)
}

fn no_order(kind: Found, path: &str) -> (Vec<(Found, String)>, u64) {
    (vec![(kind, path.to_owned())], 0)
}

#[test]
fn two_children_exchanged_are_one_order_of_their_parent() {
    assert_eq!(found(&r(&list(&["A", "B", "C"])), &r(&list(&["A", "C", "B"]))), one_order("/r[0]"));
    let deeper = |names: &[&str]| r(&format!("<s><t>{}</t></s>", list(names)));
    assert_eq!(found(&deeper(&["A", "B"]), &deeper(&["B", "A"])), one_order("/r[0]/s[0]/t[0]"));
    // The same order is no difference, and each parent is told for itself.
    assert_eq!(found(&deeper(&["B", "A"]), &deeper(&["B", "A"])), (Vec::new(), 0));
    let two = |names: &[&str]| r(&format!("<s>{0}</s><t>{0}</t>", list(names)));
    assert_eq!(found(&two(&["A", "B"]), &two(&["B", "A"])).1, 2);
}

#[test]
fn ten_children_exchanged_are_one_order() {
    let names = ["A", "B", "C", "D", "E", "F", "G", "H", "I", "J"];
    let mut backwards = names;
    backwards.reverse();
    assert_eq!(found(&r(&list(&names)), &r(&list(&backwards))), one_order("/r[0]"));
}

#[test]
fn a_child_put_in_or_taken_out_is_no_other_order() {
    let (before, after) = (r(&list(&["A", "C", "D"])), r(&list(&["A", "B", "C", "D"])));
    assert_eq!(found(&before, &after), no_order(Found::Element, "/r[0]/c#1"));
    // At the front, where every place after it is another one.
    assert_eq!(found(&before, &r(&list(&["Z", "A", "C", "D"]))), no_order(Found::Element, "/r[0]/c#3"));
    // Put in, and two of the others exchanged: both are told.
    let (both, orders) = found(&before, &r(&list(&["A", "B", "D", "C"])));
    assert_eq!((both, orders), (vec![(Found::Element, "/r[0]/c#1".to_owned()), (Found::Order, "/r[0]".to_owned())], 1));
}

#[test]
fn a_changed_child_that_moved_is_told_by_its_key_and_by_the_order() {
    let after = r(&list(&["A", "C", "B"]).replace("v=\"C\"", "v=\"changed\""));
    let (told, orders) = found(&r(&list(&["A", "B", "C"])), &after);
    assert_eq!((told, orders), (vec![(Found::Value, "/r[0]/c#2/@v".to_owned()), (Found::Order, "/r[0]".to_owned())], 1));
}

#[test]
fn of_two_children_of_one_key_the_first_is_matched_with_the_first() {
    // The second `K` taken out: one child less, and the two others stand as they stood.
    assert_eq!(found(&r(&list(&["K", "X", "K"])), &r(&list(&["K", "X"]))), no_order(Found::Element, "/r[0]/c#1"));
    // The first taken out: the `K` a reader finds stands after `X` now.
    let (told, orders) = found(&r(&list(&["K", "X", "K"])), &r(&list(&["X", "K"])));
    assert_eq!((told, orders), (vec![(Found::Element, "/r[0]/c#1".to_owned()), (Found::Order, "/r[0]".to_owned())], 1));
    // Two of one key and one name between them, moved behind both.
    assert_eq!(found(&r(&list(&["K", "X", "K"])), &r(&list(&["K", "K", "X"]))), one_order("/r[0]"));
}

#[test]
fn only_the_entries_that_say_so_are_in_the_order() {
    let d = |names: &[&str]| list(names).replace("<c ", "<d ");
    let e = |names: &[&str]| list(names).replace("<c ", "<e ");
    // `d` is a set, and it may stand anywhere among the others.
    assert_eq!(found(&r(&d(&["A", "B"])), &r(&d(&["B", "A"]))), (Vec::new(), 0));
    let (a, b) = (r(&(list(&["A"]) + &d(&["M"]) + &list(&["B"]))), r(&(d(&["M"]) + &list(&["A", "B"]))));
    assert_eq!(found(&a, &b), (Vec::new(), 0));
    // The children of `c` and `e` are one order together.
    assert_eq!(found(&r(&(list(&["A"]) + &e(&["A"]))), &r(&(e(&["A"]) + &list(&["A"])))), one_order("/r[0]"));
    // Without the rule the order is as it is for every keyed list.
    const PLAIN: Rules = Rules { keyed: &[Keyed { child: n("c"), key: NAME_N, fold: KeyFold::Exact, ordered: false }], ..Rules::NONE };
    assert!(counted(&r(&list(&["A", "B"])), &r(&list(&["B", "A"])), &PLAIN).0.same());
}

#[test]
fn a_parent_whose_children_moved_is_still_set_beside_its_own() {
    // Two rows with nothing that names them, the same but for the order: one is taken out, and the other is the one it was.
    let row = |names: &[&str]| format!("<row>{}</row>", list(names));
    let (ab, ba) = (row(&["A", "B"]), row(&["B", "A"]));
    assert_eq!(found(&r(&format!("{ab}{ba}")), &r(&ba)), no_order(Found::Element, "/r[0]/row[0]"));
    // Exchanged, they are the same rows in another order: one difference of `r`, and not a keyed one.
    assert_eq!(found(&r(&format!("{ab}{ba}")), &r(&format!("{ba}{ab}"))), no_order(Found::Order, "/r[0]"));
}

#[test]
fn a_definition_whose_children_moved_is_another_definition() {
    let doc = |names: &[&str]| format!("<r><Autos><Def name=\"P1\">{}</Def></Autos></r>", list(names));
    let (d, _) = counted(&doc(&["A", "B"]), &doc(&["B", "A"]), &FREE);
    assert_eq!(d.shown, [Difference { part: "/p.xml".to_owned(), path: "/r[0]/Autos[0]/Def[0]".to_owned(), found: Found::Order }]);
    // Under another name it is no longer the same definition; with its children in their order it is.
    let renamed = |names: &[&str]| doc(names).replace("P1", "P2");
    assert!(counted(&doc(&["A", "B"]), &renamed(&["A", "B"]), &FREE).0.same());
    assert!(!counted(&doc(&["A", "B"]), &renamed(&["B", "A"]), &FREE).0.same());
}

/// The order costs a step for each child at the most, and nothing where every child has the place it had.
#[test]
fn the_order_takes_no_more_steps_than_the_list_is_long() {
    let many = 2_000usize;
    let names: Vec<String> = (0..many).map(|k| format!("K{k:05}")).collect();
    let of = |names: &[String]| r(&names.iter().map(|name| format!("<c n=\"{name}\"/>")).collect::<String>());
    let mut moved = names.clone();
    moved.rotate_left(1);
    const PLAIN: Rules = Rules { keyed: &[Keyed { child: n("c"), key: NAME_N, fold: KeyFold::Exact, ordered: false }], ..Rules::NONE };
    let steps = |a: &[String], b: &[String], rules: &Rules| counted(&of(a), &of(b), rules).1.canon_steps;
    // A space makes the bytes of two equal lists different, so that they are compared.
    let spaced = of(&names).replace("<c ", "<c  ");
    assert_eq!(counted(&of(&names), &spaced, &RULES).1.canon_steps, counted(&of(&names), &spaced, &PLAIN).1.canon_steps);
    let (with, without) = (steps(&names, &moved, &RULES), steps(&names, &moved, &PLAIN));
    assert_eq!(counted(&of(&names), &of(&moved), &RULES).0.count, 1);
    assert_eq!(with - without, many as u64);
}
