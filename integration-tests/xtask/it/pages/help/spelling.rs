//! American spelling in Help: what `cargo xtask help check` refuses, what it lets through, and what the search finds for a word typed in British spelling.

use super::help::{clean, has, problems, real_topics, search_of, topic};

const TOPIC: &str = "help/topics/start/beta.md";

/// What the check says of a topic with this header line and body, in a tree with no other fault.
fn found(extra: &str, body: &str) -> Vec<String> {
    let dir = clean();
    dir.write(TOPIC, &topic("beta", extra, body));
    problems(&dir)
}

#[test]
fn a_topic_with_a_british_word_is_refused_with_its_file_its_line_and_the_word_to_write() {
    let refused = found("", "fine\n\nGive the page a colour.\n");
    assert_eq!(refused, ["help/topics/start/beta.md:10: \"colour\" is British spelling: write \"color\""]);
    for (body, write) in [
        ("## Greyed controls {#not-yet}\n", "Grayed"),
        ("- **Save is greyed:** wait.\n", "grayed"),
        ("[the centre](topic:alpha) of the page\n", "center"),
        ("| Kind | Notes |\n|---|---|\n| Fill | Labelled |\n", "Labeled"),
        ("![A labelled shape](site:x)\n", "labeled"),
    ] {
        let refused = found("", body);
        assert!(has(&refused, &["help/topics/start/beta.md:", &format!("write \"{write}\"")]), "{body}: {refused:?}");
    }
    assert!(has(&found("h1: *Choose* a colour\n", "Text.\n"), &["beta.md:7:", "write \"color\""]), "a line of the header that a reader sees");
}

#[test]
fn keywords_code_anchors_addresses_and_names_pass_in_british_spelling() {
    let dir = clean();
    dir.write(TOPIC, &topic("beta", "", "Text.\n").replace("keywords: beta", "keywords: color, colour, grey"));
    assert_eq!(problems(&dir), Vec::<String>::new(), "a person may type either spelling");
    for body in [
        "Set `colour` to `grey`, or send:\n\n```json\n{\"colour\": \"grey\"}\n```\n",
        "## Colors {#colour}\n\nSee [the colors](#colour).\n",
        "Open **Field and Fibre Crops** in More Shapes.\n",
        "See [the notes](https://github.com/intergrado/diacraft/blob/main/docs/grey-colours.md).\n",
        "Otherwise, exercise care: raise a precise promise. The analyses are metric.\n",
    ] {
        assert_eq!(found("", body), Vec::<String>::new(), "{body}");
    }
    let refused = found("", "A fibre of **Field and Fibre Crops**.\n");
    assert_eq!(refused.len(), 1, "a name lets through itself alone: {refused:?}");
}

#[test]
fn the_tables_and_the_page_for_writers_are_held_to_it_and_the_keywords_of_a_tip_are_not() {
    let dir = clean();
    dir.write("help/tips.tsv", "# a colour\nAlpha\tGives a colour.\\nGreyed at first.\tcolor colour\nview.fit\tFits.\tcentre\n");
    dir.write("help/sections.tsv", "# colour\nFavourites\talpha\nFavourites\tbeta\n");
    dir.write("help/README.md", "# How to write\n\nCall it `colour` or a colour.\n");
    let mut refused: Vec<String> = problems(&dir);
    refused.sort();
    assert_eq!(
        refused,
        [
            "help/README.md:3: \"colour\" is British spelling: write \"color\"",
            "help/sections.tsv:2: \"Favourites\" is British spelling: write \"Favorites\"",
            "help/sections.tsv:3: \"Favourites\" is British spelling: write \"Favorites\"",
            "help/tips.tsv:2: \"Greyed\" is British spelling: write \"Grayed\"",
            "help/tips.tsv:2: \"colour\" is British spelling: write \"color\"",
        ]
    );
}

/// The words of a built-in shape that drawings hold stay as they are in the topic that names them, and in no other.
#[test]
fn the_menu_item_of_a_shape_passes_in_its_own_topic_alone() {
    let body = "Choose **Labelled/Unlabelled**.\n";
    let dir = clean();
    dir.write("help/topics/shapes/kubernetes.md", &topic("kubernetes", "unlisted: yes\n", body));
    assert_eq!(problems(&dir), Vec::<String>::new());
    assert_eq!(found("", body).len(), 2);
}

/// Help is written in American spelling, and a person may type a word in British spelling.
#[test]
fn the_search_finds_a_topic_by_either_spelling() {
    let topics = real_topics();
    let index = search_of(&topics);
    let first = |query: &str| index.search(query).first().map(|hit| topics[hit.index].header.id.as_str());
    for (british, american) in [
        ("colour", "color"),
        ("theme colour set", "theme color set"),
        ("fill colour", "fill color"),
        ("greyed", "grayed"),
        ("centre", "center"),
        ("licence", "license"),
        ("favourites", "favorites"),
        ("neighbour", "neighbor"),
        ("millimetres", "millimeters"),
        ("minimise", "minimize"),
        ("organisation chart", "organization chart"),
    ] {
        let found = first(american);
        assert!(found.is_some(), "\"{american}\" finds nothing");
        assert_eq!(first(british), found, "\"{british}\" and \"{american}\"");
    }
    assert_eq!(first("colour"), Some("theme-color-sets"));
}
