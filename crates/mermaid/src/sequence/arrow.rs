//! The 26 arrows of a message, and where the first one of a statement starts.

use super::{Head, Line};

/// Every arrow of the table, in the order of its rows.
pub(crate) static ARROWS: [Arrow; 26] = [
    exact("->>", Line::Call, Head::None, Head::Filled),
    exact("-->>", Line::Reply, Head::None, Head::Open),
    exact("->", Line::Call, Head::None, Head::None),
    exact("-->", Line::Reply, Head::None, Head::None),
    exact("-)", Line::Signal, Head::None, Head::Open),
    exact("--)", Line::Reply, Head::None, Head::Open),
    near("-x", Line::Call, Head::None, Head::Cross),
    near("--x", Line::Reply, Head::None, Head::Cross),
    exact("<<->>", Line::Call, Head::Filled, Head::Filled),
    exact("<<-->>", Line::Reply, Head::Open, Head::Open),
    near(r"-|\", Line::Call, Head::None, Head::Filled),
    near("-|/", Line::Call, Head::None, Head::Filled),
    near(r"-\\", Line::Signal, Head::None, Head::Open),
    near("-//", Line::Signal, Head::None, Head::Open),
    near("/|-", Line::Call, Head::Filled, Head::None),
    near(r"\|-", Line::Call, Head::Filled, Head::None),
    near("//-", Line::Signal, Head::Open, Head::None),
    near(r"\\-", Line::Signal, Head::Open, Head::None),
    near(r"--|\", Line::Reply, Head::None, Head::Open),
    near("--|/", Line::Reply, Head::None, Head::Open),
    near(r"--\\", Line::Reply, Head::None, Head::Open),
    near("--//", Line::Reply, Head::None, Head::Open),
    near("/|--", Line::Reply, Head::Open, Head::None),
    near(r"\|--", Line::Reply, Head::Open, Head::None),
    near("//--", Line::Reply, Head::Open, Head::None),
    near(r"\\--", Line::Reply, Head::Open, Head::None),
];

/// An arrow as it is written, and the line it draws.
#[derive(Debug)]
pub(crate) struct Arrow {
    pub(crate) written: &'static str,
    pub(crate) line: Line,
    pub(crate) begin: Head,
    pub(crate) end: Head,
    /// Whether the drawing only comes near what the arrow asks for, which is counted.
    pub(crate) is_approximate: bool,
}

/// The longest arrow that `text` starts with.
pub(crate) fn starting(text: &[u8]) -> Option<&'static Arrow> {
    ARROWS.iter().filter(|arrow| text.starts_with(arrow.written.as_bytes())).max_by_key(|arrow| arrow.written.len())
}

/// The first arrow of `text` and the byte it starts at: the longest one at the first place where any starts.
pub(crate) fn find(text: &str) -> Option<(usize, &'static Arrow)> {
    let bytes = text.as_bytes();
    (0..bytes.len()).filter(|at| matches!(bytes.get(*at), Some(b'-' | b'<' | b'/' | b'\\'))).find_map(|at| {
        let arrow = starting(bytes.get(at..)?)?;
        Some((at, arrow))
    })
}

const fn exact(written: &'static str, line: Line, begin: Head, end: Head) -> Arrow {
    Arrow { written, line, begin, end, is_approximate: false }
}

const fn near(written: &'static str, line: Line, begin: Head, end: Head) -> Arrow {
    Arrow { written, line, begin, end, is_approximate: true }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/mermaid/src/sequence/arrow/tests.rs"]
mod tests;
