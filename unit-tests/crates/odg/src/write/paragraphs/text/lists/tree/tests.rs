use super::*;

/// The list `markup`, whose paragraphs are its `text:p` with no element in them.
fn tree_of(markup: &str) -> Result<ListTree, WriteError> {
    let start = markup.find("<text:list").unwrap();
    let list = Some((start, markup.len()));
    let paras: Vec<ParaAt> = markup
        .match_indices("<text:p>")
        .map(|(at, tag)| {
            let end = at + markup[at..].find("</text:p>").unwrap();
            ParaAt {
                open: (at, at + tag.len()),
                empty: false,
                close_start: end,
                end: end + "</text:p>".len(),
                scope: 0,
                lead: at,
                item: None,
                list,
                shape_scope: 0,
                around_scope: 0,
                brk: None,
                brks: (0, 0),
            }
        })
        .collect();
    let mut work = WriteWork { memory_room: 1 << 20, memory_cap: 1 << 20, ..WriteWork::default() };
    ListTree::read(markup.as_bytes(), &paras, 0, (&Limits::default(), &mut work)).map(Option::unwrap)
}

fn gap_of(tree: &ListTree, markup: &str, para: usize) -> Vec<String> {
    let shown = |piece: &Piece| match *piece {
        Piece::Open(node) => format!("open {node}"),
        Piece::Close(node) => format!("close {node}"),
        Piece::Beside(Beside { holder, from, to, item, holds }) => {
            let what = match (item, holds) {
                (true, true) => " (an item)",
                (true, false) => " (an item of nothing)",
                (false, true) => "",
                (false, false) => " (a list of nothing)",
            };
            format!("in {holder}: {}{what}", &markup[from..to])
        }
    };
    tree.gap(para).iter().map(shown).collect()
}

/// The lists and the items round each paragraph, and what stands between two of them, a list in an item with the style of the list round it.
#[test]
fn a_list_is_read_as_the_elements_round_its_paragraphs_and_what_stands_between_them() {
    let markup = r#"<text:list text:style-name="L&amp;1"><text:list-header><text:p>h</text:p></text:list-header><text:list-item/><text:list-item><text:p>a</text:p><!-- > --><text:list> <text:list-item xmlns:x="u"><text:p>b</text:p></text:list-item></text:list></text:list-item><text:list-item><text:list><text:list-item></text:list-item></text:list></text:list-item><x:n><text:list-item>c</text:list-item></x:n></text:list>"#;
    let tree = tree_of(markup).unwrap();
    assert_eq!(gap_of(&tree, markup, 0), ["open 0", "open 1"]);
    assert_eq!(gap_of(&tree, markup, 1), ["close 1", "in 0: <text:list-item/> (an item of nothing)", "open 2"]);
    assert_eq!(gap_of(&tree, markup, 2), ["in 2: <!-- > -->", "open 3", "open 4"]);
    assert_eq!(
        gap_of(&tree, markup, 3),
        [
            "close 4",
            "close 3",
            "close 2",
            "in 0: <text:list-item><text:list><text:list-item></text:list-item></text:list></text:list-item> (an item of nothing)",
            "in 0: <x:n><text:list-item>c</text:list-item></x:n>",
            "close 0"
        ]
    );
    assert_eq!([0, 1, 2].map(|para| tree.item_of(para)), [Some(1), Some(2), Some(4)]);
    assert_eq!((tree.kind(1), tree.kind(2), tree.kind(3)), (Some(Kind::Header), Some(Kind::Item), Some(Kind::List)));
    assert_eq!([0, 2, 3, 4].map(|node| tree.level(node)), [1, 1, 2, 2]);
    assert_eq!([0, 3].map(|node| tree.nodes[node].style.as_deref()), [Some("L&1"), Some("L&1")]);
    assert!(tree.declares() && tree.nodes[4].declares && !tree.nodes[3].declares);
    assert!(
        tree.is_round(0, Some(4)) && tree.is_round(4, Some(4)) && !tree.is_round(1, Some(4)) && !tree.is_round(4, Some(2)) && !tree.is_round(0, None)
    );
}

/// An item with no paragraph is told from one that holds what another program put in it, however deep.
#[test]
fn an_item_with_no_paragraph_is_told_from_one_that_holds_something() {
    let markup = "<text:list><text:list-item><text:list><text:list-item><x:n/></text:list-item></text:list></text:list-item><text:list-item><text:list/></text:list-item><text:list-item><text:list/><text:p>a</text:p></text:list-item></text:list>";
    let tree = tree_of(markup).unwrap();
    assert_eq!(
        gap_of(&tree, markup, 0),
        [
            "open 0",
            "in 0: <text:list-item><text:list><text:list-item><x:n/></text:list-item></text:list></text:list-item> (an item)",
            "in 0: <text:list-item><text:list/></text:list-item> (an item of nothing)",
            "open 1",
            "in 1: <text:list/> (a list of nothing)"
        ]
    );
}

/// A list that the walk cannot follow is refused in words: elements under another prefix round a paragraph, a paragraph that is no item's, a list that is not closed.
#[test]
fn a_list_whose_elements_cannot_be_told_is_refused_in_words() {
    for markup in [
        "<text:list><t:list-item><text:p>a</text:p></t:list-item></text:list>",
        "<text:list><text:p>a</text:p></text:list>",
        "<text:list><text:list-item><text:p>a</text:p></text:list-item>",
        "<text:list><text:list-item><text:p>a</text:p></text:list-item><!-- </text:list>",
        "<text:list><text:list-item><text:list-item><text:p>a</text:p></text:list-item></text:list-item></text:list>",
    ] {
        assert_eq!(tree_of(markup).unwrap_err(), WriteError::Unsupported(WORDS_LIST_TAGS), "{markup}");
    }
}
