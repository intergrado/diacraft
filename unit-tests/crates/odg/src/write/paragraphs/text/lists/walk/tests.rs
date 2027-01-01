use super::super::super::ParaAt;
use super::super::place::LabelPlace;
use super::*;
use crate::limits::Limits;
use crate::write::WriteWork;

/// A list of three items `a`, `b` and `c`, and a list of `d` in the last.
const LIST: &str = "<text:list><text:list-item><text:p>a</text:p></text:list-item><text:list-item><text:p>b</text:p></text:list-item><text:list-item><text:p>c</text:p><text:list><text:list-item><text:p>d</text:p></text:list-item></text:list></text:list-item></text:list>";

fn walk() -> Walk {
    let list = Some((0, LIST.len()));
    let paragraph = |(at, tag): (usize, &str)| {
        let close_start = at + LIST[at..].find("</text:p>").unwrap();
        let (open, end) = ((at, at + tag.len()), close_start + "</text:p>".len());
        ParaAt {
            open,
            empty: false,
            close_start,
            end,
            scope: 0,
            lead: at,
            item: None,
            list,
            shape_scope: 0,
            around_scope: 0,
            brk: None,
            brks: (0, 0),
        }
    };
    let paras: Vec<ParaAt> = LIST.match_indices("<text:p>").map(paragraph).collect();
    let mut work = WriteWork { memory_room: 1 << 20, memory_cap: 1 << 20, ..WriteWork::default() };
    Walk::new(Rc::new(ListTree::read(LIST.as_bytes(), &paras, 0, (&Limits::default(), &mut work)).unwrap().unwrap()))
}

fn new_list(name: &str) -> Own {
    Own::List(Rc::new(NewList { name: name.to_owned(), levels: 1, place: LabelPlace::default() }))
}

/// The paragraphs of the file with `wants`, and what the walk puts between them, `|` for each paragraph.
fn walked(walk: &mut Walk, wants: &[Want]) -> String {
    let mut out = String::new();
    for (para, want) in wants.iter().enumerate() {
        walk.take(para, Some(want));
        walk.go_to(want);
        out.push_str(&shown(&walk.events));
        out.push('|');
        walk.written(0);
    }
    walk.finish();
    out + &shown(&walk.events)
}

fn shown(events: &[Event]) -> String {
    let one = |event: &Event| match event {
        Event::Open(node) => format!("<{node}"),
        Event::Again(node) => format!("<+{node}"),
        Event::Close(node) => format!("{node}>"),
        Event::Beside(_) => "~".to_owned(),
        Event::Moved(_) => "^".to_owned(),
        Event::OpenItem => "(".to_owned(),
        Event::CloseItem => ")".to_owned(),
        Event::OpenList(list) => format!("[{}", list.name),
        Event::CloseList(_) => "]".to_owned(),
        Event::Line(line) => line.clone(),
    };
    events.iter().map(one).collect()
}

fn stays(walk: &Walk, para: usize) -> Want {
    Want { base: walk.tree.item_of(para), own: Own::Nothing }
}

#[test]
fn lines_that_stay_leave_the_bytes_between_them() {
    let mut walk = walk();
    for para in 0..4 {
        let want = stays(&walk, para);
        walk.take(para, Some(&want));
        walk.go_to(&want);
        assert!(walk.is_as_the_file(), "before {para}: {}", shown(&walk.events));
        walk.written(0);
    }
    walk.finish();
    assert!(walk.is_as_the_file(), "behind the last: {}", shown(&walk.events));
}

#[test]
fn a_list_goes_on_after_a_line_that_leaves_it() {
    let mut w = walk();
    let wants = [stays(&w, 0), Want::default(), stays(&w, 2), stays(&w, 3)];
    assert_eq!(walked(&mut w, &wants), "<0<1|1>0>|<+0<3|<4<5|5>4>3>0>");
    // Two lines of the same new list share it, and the next list is another.
    let mut w = walk();
    let one = Want { base: None, own: new_list("A") };
    let wants = [one.clone(), one, Want { base: None, own: new_list("B") }, stays(&w, 3)];
    assert_eq!(walked(&mut w, &wants), "[A(|)(|)][B(|)]<0<3<4<5|5>4>3>0>");
    // A list in an item stays in it when the item's own line leaves, and the item is there for it alone.
    let mut w = walk();
    let wants = [stays(&w, 0), stays(&w, 1), Want::default(), stays(&w, 3)];
    assert_eq!(walked(&mut w, &wants), "<0<1|1><2|2>0>|<+0<3<4<5|5>4>3>0>");
}

/// Whatever the lines want, each list and each item that is opened is closed, the last opened first, and the file's own tag of an element is written once.
#[test]
fn every_element_opened_is_closed_in_order_whatever_the_lines_want() {
    let kinds = |w: &Walk, para: usize| {
        let list = w.tree.item_of(para).and_then(|item| w.tree.parent(item));
        [
            stays(w, para),
            Want::default(),
            Want { base: list, own: Own::Item },
            Want { base: None, own: new_list("A") },
            Want { base: None, own: new_list("B") },
        ]
    };
    for combination in 0..625usize {
        let mut w = walk();
        let mut choice = combination;
        let mut wants = Vec::new();
        for para in 0..4 {
            wants.push(kinds(&w, para)[choice % 5].clone());
            choice /= 5;
        }
        let mut open: Vec<String> = Vec::new();
        let mut first: Vec<usize> = Vec::new();
        let mut check = |events: &[Event], open: &mut Vec<String>| {
            for event in events {
                let closes = match event {
                    Event::Open(node) => {
                        assert!(!first.contains(node), "{combination}: the tag of {node} twice");
                        first.push(*node);
                        open.push(node.to_string());
                        continue;
                    }
                    Event::Again(node) => {
                        assert!(first.contains(node), "{combination}: {node} goes on before it began");
                        open.push(node.to_string());
                        continue;
                    }
                    Event::OpenItem => {
                        open.push("item".to_owned());
                        continue;
                    }
                    Event::OpenList(list) => {
                        open.push(list.name.clone());
                        continue;
                    }
                    Event::Close(node) => node.to_string(),
                    Event::CloseItem => "item".to_owned(),
                    Event::CloseList(list) => list.name.clone(),
                    Event::Beside(_) | Event::Moved(_) | Event::Line(_) => continue,
                };
                assert_eq!(open.pop(), Some(closes), "{combination}");
            }
        };
        for (para, want) in wants.iter().enumerate() {
            w.take(para, Some(want));
            w.go_to(want);
            check(&w.events, &mut open);
            let items = open.len().is_multiple_of(2);
            assert!(items, "{combination}: a paragraph stands in an item or outside every list: {open:?}");
            assert_eq!(open.is_empty(), want.base.is_none() && matches!(want.own, Own::Nothing), "{combination}");
            w.written(0);
        }
        w.finish();
        check(&w.events, &mut open);
        assert_eq!(open, Vec::<String>::new(), "{combination}");
    }
}
