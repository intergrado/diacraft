//! The class diagrams the fuzzer's bytes stand for.

/// The words a byte below their number stands for: the syntax's own, and values of every kind.
pub const WORDS: &[&str] = &[
    "A",
    "B",
    "é1 ",
    "oB",
    "a.b",
    "-",
    ".",
    "\n",
    ";",
    " ",
    "\r\n",
    "--",
    "..",
    "<|",
    "|>",
    "*",
    "o",
    "<",
    ">",
    "()",
    "\"",
    "\"1\"",
    "`",
    "~",
    "~T~",
    "~K, V~",
    ":",
    ":::",
    ",",
    "{",
    "}",
    "[",
    "]",
    "(",
    ")",
    "$",
    "<<",
    ">>",
    "<<interface>>",
    "+",
    "#",
    "\nclass ",
    "\nnamespace ",
    "\nnote ",
    "for ",
    "\ndirection LR\n",
    "\nstyle ",
    "\nclassDef ",
    "\ncssClass ",
    "default ",
    "hot ",
    "\nclick ",
    "\naccTitle: ",
    "\naccDescr { ",
    "fill:#f9f",
    "stroke:none",
    "color:rgb(1\\,2\\,3)",
    "#quot;",
    "#9829;",
    "<br>",
    "<b>x</b>",
    "%%",
    "\n%% c\n",
    "\n%%{init: {}}%%\n",
    "\u{202e}",
    "\0",
    "&lt;",
    "&#39;",
    "&#x110000;",
    "<span a='",
    "<p>",
    "</i>",
];

/// The text `data` stands for: a word for a byte below their number, else the byte.
pub fn spelled(data: &[u8]) -> Vec<u8> {
    let mut text = Vec::new();
    for byte in data.iter().take(4_096) {
        match WORDS.get(usize::from(*byte)) {
            Some(word) => text.extend_from_slice(word.as_bytes()),
            None => text.push(*byte),
        }
    }
    text
}

/// The class diagram `data` stands for: a header, and the words as its statements.
pub fn diagram(data: &[u8]) -> Vec<u8> {
    let Some((first, rest)) = data.split_first() else { return Vec::new() };
    let header = match first % 5 {
        0 => "classDiagram\n",
        1 => "---\ntitle: T\n---\nclassDiagram-v2\n",
        2 => "classDiagram\nclass A{\n",
        3 => "classDiagram\nnamespace N {\n",
        _ => "classDiagram;",
    };
    [header.as_bytes(), &spelled(rest)].concat()
}
