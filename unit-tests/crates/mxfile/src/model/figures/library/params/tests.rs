use super::*;

const LAYERED: &str = "mxgraph.basic.layered_rect";

/// The row's text that a shape named `shape` keeps of `style`, and whether a setting of it did not pass.
fn kept(shape: &str, style: &str) -> (Option<String>, bool) {
    let params = Params::of(shape, style.split(';').filter_map(|pair| pair.split_once('=')), false);
    (params.text(), params.has_lost())
}

/// What a library shape keeps of `style`, all of which passes.
#[track_caller]
fn whole(shape: &str, style: &str) -> String {
    let (text, lost) = kept(shape, style);
    assert!(!lost, "{shape} {style}: nothing is lost");
    text.unwrap_or_default()
}

fn written<'k>(shape: &str, text: &'k str) -> Vec<(&'k str, &'k str)> {
    params_of(shape, text).iter().collect()
}

#[test]
fn a_library_shape_keeps_the_settings_the_reader_does_not_read() {
    let style = "fillColor=#fff;dx=10;outlineConnect=0;html=1;mainText=Main menu;strokeColor2=none;";
    assert_eq!(whole(LAYERED, style), "dx=10;outlineConnect=0;mainText=Main menu;strokeColor2=none");
    for other in ["cloud", "process", "label", "", "Mxgraph.basic.rect", "stencil(mxgraph.basic.rect)"] {
        assert_eq!(kept(other, style), (None, false), "{other:?} is no library shape");
    }
    assert_eq!(kept(LAYERED, ""), (None, false));
    assert_eq!(kept(LAYERED, "html=1;rounded=1;arcSize=10;fillColor=none;"), (None, false), "all of it is in the cells");
}

/// A key that the reader reads for its own outlines alone is a setting of a library shape: draw.io's rectangle of the basic library is drawn by `size` and by the sides it shows.
#[test]
fn a_measure_of_the_readers_own_outlines_is_a_setting_of_a_library_shape() {
    assert_eq!(whole("mxgraph.basic.rect", "size=20;indent=5;top=0;tabWidth=4;rounded=1;arcSize=10;"), "size=20;indent=5;top=0;tabWidth=4");
}

#[test]
fn a_key_said_twice_has_its_last_value() {
    assert_eq!(whole(LAYERED, "dx=1;dy=2;dx=3;"), "dx=3;dy=2");
    assert_eq!(kept(LAYERED, "dx=1;dx=<b>;"), (None, true), "the last value may not stand, and draw.io does not draw by the first");
    assert_eq!(kept(LAYERED, "dx=<b>;dx=1;").0.as_deref(), Some("dx=1"));
}

#[test]
fn a_key_or_a_value_that_may_not_stand_in_a_style_is_not_kept() {
    let long_key = format!("{}=1", "k".repeat(41));
    let long_value = format!("a={}", "é".repeat(201));
    let bad: [&str; 16] = [
        &long_key,
        "1a=1",
        "a-b=1",
        "a b=1",
        "ä=1",
        "=1",
        "a=",
        "a=b=c",
        "a=<b>",
        "a=x>y",
        "a=x\"y",
        "a=x&amp",
        "a=x\ny",
        "a=x\u{7f}",
        "a=x\u{fffe}",
        &long_value,
    ];
    for pair in bad {
        assert_eq!(kept(LAYERED, pair), (None, true), "{pair:?}");
        assert_eq!(written(LAYERED, pair), [], "{pair:?} is not written either");
    }
    let good = [format!("{}=1", "k".repeat(40)), format!("a={}", "é".repeat(200)), "_a9=x y.z,#%/:'".to_owned()];
    for pair in &good {
        assert_eq!(whole(LAYERED, pair), *pair);
    }
}

/// draw.io opens or fetches what these keys name, so neither an open nor a save takes one from a file that anyone may have written.
#[test]
fn an_address_that_draw_io_would_fetch_is_neither_kept_nor_written() {
    for pair in ["link=https://example.com", "fontSource=https%3A%2F%2Fexample.com%2Fa.css", "indicatorImage=https://example.com/a.png"] {
        assert_eq!(kept(LAYERED, &format!("{pair};dx=1;")), (Some("dx=1".to_owned()), true), "{pair}");
        assert_eq!(written(LAYERED, &format!("{pair};dx=1")), [("dx", "1")], "{pair}");
    }
    assert_eq!(whole("mxgraph.mockup.containers.browserWindow", "mainText=https://example.com;"), "mainText=https://example.com", "words to show");
}

/// A picture, an icon and the shape's name are in rows and cells of their own.
#[test]
fn a_key_that_names_something_else_is_never_kept() {
    let named = "shape=mxgraph.basic.x;image=data:image/png,AA;resIcon=mxgraph.aws4.lambda;prIcon=pod;grIcon=mxgraph.aws4.group_vpc;";
    assert_eq!(kept("mxgraph.aws4.resourceIcon", named), (None, false));
    assert_eq!(written("mxgraph.aws4.resourceIcon", named.trim_end_matches(';')), []);
}

#[test]
fn a_key_that_another_row_keeps_is_not_kept_twice() {
    assert_eq!(whole("mxgraph.arrows2.arrow", "direction=south;dy=0.4;notch=20;dx=40;"), "dx=40");
    assert_eq!(whole("mxgraph.arrows2.arrow", "dy=deep;notch=none;dx=40;"), "dy=deep;notch=none;dx=40", "a value the other row has no place for");
    assert_eq!(whole("mxgraph.arrows2.arrow", "dy=deep;dy=0.4;"), "", "the last value is the other row's");
    assert_eq!(
        whole("mxgraph.bpmn.task2", "taskMarker=user;outline=none;symbol=a b;isLoopStandard=1;outlineConnect=0;"),
        "symbol=a b;outlineConnect=0",
        "the loop is a word of the other row"
    );
    assert_eq!(whole("mxgraph.basic.rect", "dy=0.4;symbol=general;"), "dy=0.4;symbol=general", "no other row of this library's");
    assert_eq!(whole(KUBERNETES_ICON, "kubernetesLabel=1;prIcon=pod;dx=1;"), "dx=1");
    assert_eq!(whole("mxgraph.kubernetes.icon", "kubernetesLabel=1;"), "kubernetesLabel=1");
}

#[test]
fn a_shape_keeps_forty_settings_at_the_most() {
    let style: String = (0..45).map(|i| format!("k{i}=1;")).collect();
    let (text, lost) = kept(LAYERED, &style);
    let want: Vec<String> = (0..40).map(|i| format!("k{i}=1")).collect();
    assert_eq!((text, lost), (Some(want.join(";")), true));
    let last = format!("{}k3=2;", (0..40).map(|i| format!("k{i}=1;")).collect::<String>());
    assert_eq!(whole(LAYERED, &last).split(';').nth(3), Some("k3=2"), "a new value of a key that is there takes no more room");
    let many: String = (0..200_000).map(|i| format!("k{i}=1;")).collect();
    assert_eq!(kept(LAYERED, &many), (Some(want.join(";")), true));
}

#[test]
fn a_shape_keeps_two_thousand_bytes_at_the_most() {
    let nine: String = (0..9).map(|i| format!("k{i}={};", "x".repeat(200))).collect();
    let full = format!("{nine}kx={}", "x".repeat(161));
    assert_eq!((full.len(), whole(LAYERED, &full)), (2_000, full.clone()));
    let (text, lost) = kept(LAYERED, &format!("{nine}kx={};z=1;", "x".repeat(162)));
    assert_eq!((text, lost), (Some(format!("{nine}z=1")), true), "the one that has no room is left out, and a short one after it is kept");
}

/// A drawing's file holds the row's text, and anyone may have written it.
#[test]
fn the_text_of_a_row_is_checked_again() {
    assert_eq!(written(LAYERED, "a=1;shape=x;html=<b>"), [("a", "1")]);
    assert_eq!(written(LAYERED, "fillColor=red;link=x;dx=1;dx=2;;junk"), [("dx", "2")]);
    assert_eq!(written("cloud", "a=1"), [], "no library shape");
    assert_eq!(written("mxgraph.arrows2.arrow", "dy=0.3;dx=40"), [("dx", "40")], "the shaft has a row of its own");
    // Only the pairs within the row's most bytes are looked at.
    assert_eq!(written(LAYERED, &format!("a=1;b={}", "x".repeat(3_000))), [("a", "1")]);
    assert_eq!(written(LAYERED, &format!("a=1;b=2{}", "é".repeat(1_500))), [("a", "1")]);
    assert_eq!(written(LAYERED, &"é".repeat(1_500)), []);
}

#[test]
fn what_an_open_keeps_a_save_may_write() {
    let long: String = (0..9).map(|i| format!("k{i}={};", "x".repeat(200))).collect();
    for style in ["dx=10;outlineConnect=0;", "mainText=Ünïcode, ok;a=none;", &long] {
        let text = whole(LAYERED, style);
        let params = params_of(LAYERED, &text);
        assert!(!params.is_empty() && !params.has_lost(), "{style}");
        assert_eq!(params.text().as_deref(), Some(text.as_str()), "{style}");
    }
}

#[test]
fn the_keys_of_a_fill_are_settings_like_any_other_but_where_the_fill_is_one_of_marks() {
    let style = "fillStyle=hatch;hachureGap=4;dx=2";
    let pairs = || style.split(';').filter_map(|pair| pair.split_once('='));
    assert_eq!(Params::of(LAYERED, pairs(), false).text().as_deref(), Some("fillStyle=hatch;hachureGap=4;dx=2"));
    assert_eq!(Params::of(LAYERED, pairs(), true).text().as_deref(), Some("dx=2"));
}
