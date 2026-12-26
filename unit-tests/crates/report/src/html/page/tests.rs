use super::*;

/// The relative luminance of an `#rgb` or `#rrggbb` colour, as WCAG computes it.
fn luminance(hex: &str) -> f64 {
    let digits = hex.trim_start_matches('#');
    let short = digits.len() == 3;
    let channel = |at: usize| {
        let pair = if short { digits[at..=at].repeat(2) } else { digits[2 * at..=2 * at + 1].to_owned() };
        let value = f64::from(u8::from_str_radix(&pair, 16).unwrap()) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(0) + 0.7152 * channel(1) + 0.0722 * channel(2)
}

/// The colours of every `property:` in the rules.
fn colours(property: &str) -> Vec<&'static str> {
    let marks = [format!("{{{property}:"), format!(";{property}:")];
    marks
        .iter()
        .flat_map(|mark| STYLE.match_indices(mark.as_str()).map(move |(at, _)| &STYLE[at + mark.len()..]))
        .map(|rest| rest.split([';', '}']).next().unwrap())
        .filter(|value| value.starts_with('#'))
        .collect()
}

#[test]
fn every_text_colour_has_a_contrast_of_at_least_4_5_to_1_on_every_background() {
    let text = colours("color");
    let backgrounds = colours("background");
    assert!(text.len() >= 2 && !backgrounds.is_empty(), "the rules name colours: {text:?} on {backgrounds:?}");
    for fore in &text {
        for back in backgrounds.iter().chain([&"#fff"]) {
            let (a, b) = (luminance(fore), luminance(back));
            let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
            assert!(ratio >= 4.5, "{fore} on {back}: {ratio:.2}");
        }
    }
}

#[test]
fn a_print_starts_a_page_at_each_level_1_heading_and_keeps_headings_with_what_follows() {
    for rule in [
        "section{break-before:page}",
        "h2,h3,h4,h5,h6{break-after:avoid}",
        "thead{display:table-header-group}",
        ".wide{page:wide}",
        "@page wide{size:landscape}",
    ] {
        assert!(STYLE.contains(rule), "{rule}");
    }
}
