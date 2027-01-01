//! The words that keep their capitals and the abbreviations that end no sentence.

use std::collections::BTreeSet;

/// Plurals of short names in capitals, which keep their two capitals. From WordCraft (`docs/provenance.md`).
const TWO_CAPITALS: [&str; 10] = ["CDs", "IDs", "PCs", "TVs", "DJs", "GBs", "KBs", "MBs", "TBs", "VMs"];

/// Names written with a small letter before capitals, which no Caps Lock key made. From WordCraft (`docs/provenance.md`).
const SMALL_BEFORE_CAPITALS: [&str; 9] = ["iOS", "mRNA", "tRNA", "rRNA", "cDNA", "eSIM", "eSATA", "iSCSI", "vCPU"];

/// Units, and names of networks and programs, that a drawing holds and either rule of capitals would spoil.
const TECHNICAL: [&str; 22] = [
    "APs", "DBs", "IPs", "IPv", "UIs", "GHz", "MHz", "THz", "GPa", "MPa", "GWh", "MWh", "dBA", "eBPF", "gRPC", "kVA", "kVAR", "vLAN", "vNIC", "vRAM",
    "vSAN", "xDSL",
];

/// Abbreviations whose full stop ends no sentence, in small letters. From WordCraft (`docs/provenance.md`).
const ABBREVIATIONS: [&str; 24] = [
    "e.g.", "i.e.", "etc.", "vs.", "cf.", "mr.", "mrs.", "ms.", "dr.", "st.", "no.", "approx.", "fig.", "p.", "pp.", "jr.", "sr.", "ca.", "inc.",
    "ltd.", "co.", "vol.", "a.m.", "p.m.",
];

/// The two exception lists: those DiaCraft carries and the person's own.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exceptions {
    initial_caps: BTreeSet<String>,
    first_letter: BTreeSet<String>,
}

impl Exceptions {
    /// The lists DiaCraft carries with the person's own entries: words that keep their capitals, and abbreviations after which no sentence begins.
    pub fn with(initial_caps: &[String], first_letter: &[String]) -> Exceptions {
        let mut lists = Exceptions::default();
        lists.initial_caps.extend(initial_caps.iter().cloned());
        lists.first_letter.extend(first_letter.iter().map(|word| word.to_lowercase()));
        lists
    }

    /// The words that keep their capitals, sorted (INitial CAps).
    pub fn initial_caps(&self) -> impl Iterator<Item = &str> {
        self.initial_caps.iter().map(String::as_str)
    }

    /// The abbreviations after which no sentence begins, sorted and in small letters (First Letter).
    pub fn first_letter(&self) -> impl Iterator<Item = &str> {
        self.first_letter.iter().map(String::as_str)
    }

    /// Whether the two rules of capitals leave `word` alone.
    pub(super) fn keeps_capitals(&self, word: &str) -> bool {
        self.initial_caps.contains(word)
    }

    /// Whether `word`, with the full stop at its end, is an abbreviation that ends no sentence. The person may have listed it without the stop.
    pub(super) fn is_abbreviation(&self, word: &str) -> bool {
        let word = word.to_lowercase();
        self.first_letter.contains(&word) || word.strip_suffix('.').is_some_and(|bare| self.first_letter.contains(bare))
    }
}

impl Default for Exceptions {
    fn default() -> Exceptions {
        let owned = |words: &[&str]| words.iter().map(|word| (*word).to_owned()).collect::<Vec<_>>();
        let initial_caps = [owned(&TWO_CAPITALS), owned(&SMALL_BEFORE_CAPITALS), owned(&TECHNICAL)].concat();
        Exceptions { initial_caps: initial_caps.into_iter().collect(), first_letter: owned(&ABBREVIATIONS).into_iter().collect() }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/proof/src/autocorrect/exceptions/tests.rs"]
mod tests;
