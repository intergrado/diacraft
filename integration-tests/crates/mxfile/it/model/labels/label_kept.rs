//! The row that keeps an HTML label's own text (M-KEEP, M-WARN, vector V156): which labels have it, which never do, and what is counted. Every input is a
//! page a test writes by hand.

use crate::model::mapping_vectors::shapes_model::{S, only, read_cells, top, warning};
use crate::model::text_vectors::{labelled, text};

const RICH: &str = "<h1 style=\"margin-top:0px\">Plan</h1><hr><ul><li>one</li><li>two</li></ul><pre class=\"x\">a  b</pre>";

const STYLE: &str = "rounded=0;whiteSpace=wrap;html=1;fontSize=12;";

const NOT_KEPT: &str = "drawio_label_not_kept";

/// `value` as it stands in an attribute of the file. A line feed is a reference there: XML reads a raw one in an attribute as a space.
fn escaped(value: &str) -> String {
    value.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;").replace('\n', "&#10;")
}

/// The row of the one shape of a page whose label is `value`, styled `style`, and the count of labels not kept.
fn row_of(style: &str, value: &str) -> (Option<String>, u64) {
    let read = read_cells(&labelled("a", style, &escaped(value), 40.0, 40.0, 200.0, 160.0));
    let shape = only(&read);
    (S(&shape).user().remove("drawio_label"), warning(&read, NOT_KEPT).0)
}

#[test]
fn an_html_label_with_markup_is_kept_letter_for_letter() {
    assert_eq!(row_of(STYLE, RICH), (Some(RICH.to_owned()), 0));
    let spaced = "<div>a</div>\n\n<div>  b&nbsp;&amp;c </div>";
    assert_eq!(row_of(STYLE, spaced), (Some(spaced.to_owned()), 0));
}

#[test]
fn a_label_the_writer_would_write_to_the_same_letters_costs_nothing() {
    for value in ["A", "A&lt;B", "Two words"] {
        assert_eq!(row_of(STYLE, value), (None, 0), "{value}");
    }
    assert_eq!(row_of("rounded=0;fontSize=12;", "<hr>not markup here"), (None, 0), "a label that is not HTML");
}

#[test]
fn a_label_that_holds_what_is_never_kept_has_no_row_and_no_count() {
    for value in [
        "A <b>B</b><script>x()</script>",
        "<hr><img src=\"a.png\">A",
        "<hr><svg></svg>A",
        "<hr><math>x</math>A",
        "<hr><IFrame src=\"a\"></IFrame>A",
        "<hr><object></object>A",
        "<hr><embed>A",
        "<hr><video></video>A",
        "<hr><audio></audio>A",
        "<hr><canvas></canvas>A",
        "<hr><input value=\"1\">A",
        "<hr><form></form>A",
        "<hr><button>b</button>A",
        "<hr><select></select>A",
        "<hr><textarea>t</textarea>A",
        "<hr><style>p{}</style>A",
        "<hr><template>t</template>A",
        "<hr><noscript>n</noscript>A",
        "<hr><!-- note -->A",
        "<hr><?xml version=\"1\"?>A",
        "<a href=\"javascript:x()\">A</a><hr>",
        "<a href=\" JavaScript:x()\">A</a><hr>",
        "<a href=\"java&#x09;script:x()\">A</a><hr>",
        "<a href=\"java\tscript:x()\">A</a><hr>",
        "<a href=\"vbscript:x()\">A</a><hr>",
        "<p onclick=\"x()\">A</p>",
        "<p ONMOUSEOVER=\"x()\">A</p>",
        "<div style=\"background:url(https://example.com/a.png)\">A</div>",
        "<div style=\"background:URL (a)\">A</div>",
        "<div style=\"background:u\\72l(a)\">A</div>",
        "<p a=\"1\" b=\"1\" c=\"1\" d=\"1\" e=\"1\" f=\"1\" g=\"1\" h=\"1\" i=\"1\" j=\"1\" k=\"1\" l=\"1\" m=\"1\" n=\"1\" o=\"1\" p=\"1\" onclick=\"x()\">A</p>",
    ] {
        assert_eq!(row_of(STYLE, value), (None, 0), "{value}");
    }
}

#[test]
fn a_label_that_is_too_long_is_not_kept_and_is_counted_once() {
    let value = format!("<hr>{}", "a".repeat(70_000 - "<hr>".len()));
    assert_eq!(row_of(STYLE, &value), (None, 1));
    let two = [labelled("a", STYLE, &escaped(&value), 40.0, 40.0, 200.0, 160.0), labelled("b", STYLE, &escaped(&value), 400.0, 40.0, 200.0, 160.0)]
        .concat();
    let read = read_cells(&two);
    assert_eq!(warning(&read, NOT_KEPT).0, 2);
    assert!(top(&read).iter().all(|shape| !S(shape).user().contains_key("drawio_label")));
}

#[test]
fn a_connector_and_its_label_cell_keep_their_labels_too() {
    let cells = [
        labelled("p", "", "", 40.0, 40.0, 100.0, 50.0),
        labelled("q", "", "", 400.0, 40.0, 100.0, 50.0),
        format!(
            "<mxCell id=\"e\" value=\"{}\" style=\"html=1;\" edge=\"1\" parent=\"1\" source=\"p\" target=\"q\"><mxGeometry relative=\"1\" as=\"geometry\"/></mxCell>",
            escaped("<b>main</b><hr>line")
        ),
        format!(
            "<mxCell id=\"l\" value=\"{}\" style=\"edgeLabel;html=1;resizable=0;points=[];\" vertex=\"1\" connectable=\"0\" parent=\"e\"><mxGeometry x=\"-0.5\" y=\"10\" relative=\"1\" as=\"geometry\"/></mxCell>",
            escaped("<h3>one</h3>")
        ),
    ]
    .concat();
    let read = read_cells(&cells);
    let mut rows: Vec<String> = top(&read).iter().flat_map(|shape| S(shape).user().remove("drawio_label")).collect();
    rows.sort();
    assert_eq!(rows, ["<b>main</b><hr>line", "<h3>one</h3>"], "{:?}", top(&read).iter().map(|s| text(s)).collect::<Vec<_>>());
}
