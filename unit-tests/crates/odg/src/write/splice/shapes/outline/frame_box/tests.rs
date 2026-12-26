use super::*;

fn both(text: &str) -> Option<String> {
    named_by_the_box(text, (true, true))
}

#[test]
fn the_size_of_the_frame_is_named_as_the_side_of_the_box() {
    for (text, wanted) in [
        ("logwidth", "width"),
        ("logwidth/2", "width/2"),
        ("min(logwidth,logheight)*$0/100000", "min(width,height)*$0/100000"),
        ("0-logwidth*-logheight", "0-width*-height"),
        ("( logheight )", "( height )"),
        ("M 0 0 L logwidth 0 ?a logheight Z N", "M 0 0 L width 0 ?a height Z N"),
        ("M0 0Llogwidth,logheight N", "M0 0Lwidth,height N"),
        ("M0 0Llogwidth 0L0 logheight", "M0 0Lwidth 0L0 height"),
        ("M0 0.5Llogwidth 0L0Llogheight 1e2Llogheight", "M0 0.5Lwidth 0L0Lheight 1e2Lheight"),
        ("M$0 $0Llogwidth 0ZN", "M$0 $0Lwidth 0ZN"),
        ("logwidth+?logwidth", "width+?logwidth"),
        ("é logwidth é", "é width é"),
    ] {
        assert_eq!(both(text).as_deref(), Some(wanted), "{text}");
    }
}

#[test]
fn an_equation_of_that_name_and_a_longer_word_stay() {
    for text in [
        "",
        "width/2",
        "?logwidth",
        "?Flogwidth",
        "logwidths",
        "xlogwidth",
        "logwidth_1",
        "logwidth.a",
        "2logwidth",
        "0.5logwidth",
        "?f1Llogwidth",
        "$0+?f1",
        "é?ü",
    ] {
        assert_eq!(both(text), None, "{text}");
    }
}

#[test]
fn a_side_that_is_not_the_frames_keeps_the_size_of_the_frame() {
    assert_eq!(named_by_the_box("logwidth/logheight", (true, false)).as_deref(), Some("width/logheight"));
    assert_eq!(named_by_the_box("logwidth/logheight", (false, true)).as_deref(), Some("logwidth/height"));
    assert_eq!(named_by_the_box("logwidth/logheight", (false, false)), None);
}
