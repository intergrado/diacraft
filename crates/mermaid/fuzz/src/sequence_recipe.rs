//! The sequence diagrams the fuzzer's bytes stand for.

/// The words a byte below their number stands for: the syntax's own, and values of every kind.
pub const WORDS: &[&str] = &[
    "A",
    "B",
    "é1 ",
    "Alice Smith",
    "\n",
    ";",
    " ",
    "\r\n",
    ": ",
    "->>",
    "-->>",
    "-)",
    "-x",
    "<<->>",
    "-|\\",
    "\\\\--",
    "/|-",
    "->",
    "+",
    "-",
    "()",
    ",",
    "@{ ",
    " }",
    "type: ",
    "alias: ",
    "database, ",
    "\"x\"",
    "\nparticipant ",
    "\nactor ",
    " as ",
    "\ncreate participant ",
    "\ndestroy ",
    "\nbox Aqua ",
    "\nbox rgb(1,2,3) ",
    "\nbox transparent ",
    "\nactivate ",
    "\ndeactivate ",
    "\nnote over ",
    "\nnote left of ",
    "\nloop ",
    "\nalt ",
    "\nelse ",
    "\npar ",
    "\nand ",
    "\ncritical ",
    "\noption ",
    "\nrect ",
    "\nopt ",
    "\nbreak ",
    "\nend",
    "\nautonumber ",
    "off",
    "10 ",
    ".5 ",
    "1000000000 ",
    "\ntitle ",
    "\naccTitle: ",
    "\naccDescr { ",
    "\nlink A: ",
    "link",
    "#9829;",
    "#59;",
    "# ",
    "#",
    "wrap:",
    "<br>",
    "<b>x</b>",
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

/// The sequence diagram `data` stands for: a header, and the words as its statements.
pub fn sequence(data: &[u8]) -> Vec<u8> {
    let Some((first, rest)) = data.split_first() else { return Vec::new() };
    let header = match first % 4 {
        0 => "sequenceDiagram\n",
        1 => "---\ntitle: T\n---\nsequenceDiagram\n",
        2 => "sequenceDiagram\nA->>B: x\n",
        _ => "sequenceDiagram ;",
    };
    [header.as_bytes(), &spelled(rest)].concat()
}
