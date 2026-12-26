//! The version of XPDL a file is written in.

/// The namespace of version 1.0, whose elements the later versions still allow.
pub(super) const FIRST: &str = "http://www.wfmc.org/2002/XPDL1.0";

/// Each version with the namespace of its root and its number.
const VERSIONS: [(Version, &str, &str); 4] = [
    (Version::One, FIRST, "1.0"),
    (Version::Two, "http://www.wfmc.org/2004/XPDL2.0alpha", "2.0"),
    (Version::TwoOne, "http://www.wfmc.org/2008/XPDL2.1", "2.1"),
    (Version::TwoTwo, "http://www.wfmc.org/2009/XPDL2.2", "2.2"),
];

/// The version of XPDL a file is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Version {
    One,
    Two,
    TwoOne,
    TwoTwo,
}

impl Version {
    /// The version whose root has the namespace `uri`.
    pub(super) fn of_namespace(uri: &str) -> Option<Version> {
        VERSIONS.iter().find(|(_, namespace, _)| *namespace == uri).map(|(version, ..)| *version)
    }

    /// The version a header calls `number`.
    pub(super) fn of_number(number: &str) -> Option<Version> {
        VERSIONS.iter().find(|(.., known)| *known == number).map(|(version, ..)| *version)
    }

    pub(super) fn number(self) -> &'static str {
        VERSIONS.iter().find(|(version, ..)| *version == self).map_or("", |(.., number)| number)
    }
}
