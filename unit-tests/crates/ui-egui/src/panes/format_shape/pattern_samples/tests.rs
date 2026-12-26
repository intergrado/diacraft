//! The samples of the line patterns in the Dash type list: the 24 of Custom Line Patterns are told apart, and a longer repeat is longer on its sample.

use diacraft_engine::stencil::builtin_stencil;

use super::*;

/// The line types of Custom Line Patterns; each has a form at half its scale (`2`) and one at double (`x2`).
const LINE_TYPES: [&str; 8] = ["border", "center", "dashdot", "dashed", "divide", "dot", "hidden", "phantom"];

/// The sample of the pattern `short` of Custom Line Patterns.
fn sample(short: &str) -> Marks {
    PatternSamples::default().of(&format!("line-patterns.{short}")).unwrap_or_else(|| panic!("{short} has no sample"))
}

/// The three forms of a line type, from the shortest repeat to the longest.
fn forms(line: &str) -> [String; 3] {
    [format!("{line}2"), line.to_owned(), format!("{line}x2")]
}

/// Whether two samples look alike: as many marks, each within a point of the other's.
fn alike(one: &[(f32, f32)], other: &[(f32, f32)]) -> bool {
    one.len() == other.len() && one.iter().zip(other).all(|(a, b)| (a.0 - b.0).abs() < 1.0 && (a.1 - b.1).abs() < 1.0)
}

#[test]
fn no_two_of_the_24_custom_line_patterns_have_samples_that_look_alike() {
    let samples: Vec<(String, Marks)> = LINE_TYPES.iter().flat_map(|line| forms(line)).map(|short| (short.clone(), sample(&short))).collect();
    let patterns = builtin_stencil("line-patterns").unwrap().masters().iter().filter(|master| master.id != "line-patterns.pattern-help").count();
    assert_eq!((samples.len(), patterns), (24, 24), "every pattern of the stencil is looked at");
    let mut wrong = Vec::new();
    for (k, (name, marks)) in samples.iter().enumerate() {
        let same = samples.iter().skip(k + 1).filter(|(_, others)| alike(marks, others));
        wrong.extend(same.map(|(other, _)| format!("{name} and {other}: {marks:?}")));
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_repeat_twice_as_long_has_fewer_marks_on_its_sample_and_none_is_cut_off_it() {
    for line in LINE_TYPES {
        let [half, plain, double] = forms(line).map(|short| sample(&short));
        assert!(half.len() > plain.len() && plain.len() > double.len(), "{line}: {} {} {}", half.len(), plain.len(), double.len());
        for marks in [half, plain, double] {
            assert!(marks.len() >= 2, "{line} shows no repeat: {marks:?}");
            assert!(marks.iter().all(|(from, to)| (0.0..=SAMPLE_W).contains(from) && from <= to && *to <= SAMPLE_W), "{line}: {marks:?}");
            assert!(marks.windows(2).all(|pair| pair[1].0 - pair[0].1 >= 0.9), "{line} has a gap that is not seen: {marks:?}");
        }
    }
}

#[test]
fn a_sample_is_the_marks_of_a_line_at_one_scale() {
    // A dash of 50 thicknesses, a gap of 25, a dot and a gap of 25: 40 points a repeat, the third cut at the sample's end.
    assert_eq!(*marks(&[50.0, 25.0, 0.0, 25.0]), [(0.0, 20.0), (30.0, 30.0), (40.0, 60.0), (70.0, 70.0), (80.0, 84.0)]);
    assert!(marks(&[]).is_empty());
    assert_eq!(marks(&[1.0e-9, 1.0e-9]).len(), MOST_MARKS, "a line of specks is cut short");
}

#[test]
fn a_pattern_with_marks_across_its_line_and_a_shape_that_is_no_pattern_have_no_sample_of_dashes() {
    let mut samples = PatternSamples::default();
    for id in ["pe-instruments.pid-pneumatic", "pe-instruments.pid-heat-trace", "pe-instruments.pid-mechanical", "no.such-master"] {
        assert_eq!(samples.of(id), None, "{id}");
    }
}
