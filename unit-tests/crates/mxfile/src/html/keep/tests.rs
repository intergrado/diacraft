use super::{Keep, addresses_of, keep_of, placeholder_in_tag};

#[test]
fn a_tag_of_either_kind_is_markup_and_words_are_not() {
    assert_eq!(keep_of("<hr>a"), Keep::Markup);
    assert_eq!(keep_of("a</b>"), Keep::Markup);
    assert_eq!(keep_of("a &amp; b < 3"), Keep::Bare);
    assert_eq!(keep_of(""), Keep::Bare);
}

#[test]
fn a_tag_with_no_end_and_a_comment_keep_the_label_out() {
    for label in ["<hr", "a<!-- b -->", "<!DOCTYPE x>a", "<![CDATA[x]]>", "</ >", "<a href=\"x>a"] {
        assert_eq!(keep_of(label), Keep::Never, "{label}");
    }
}

#[test]
fn an_element_that_a_browser_reads_otherwise_than_this_tokenizer_keeps_the_label_out() {
    for label in [
        "<noembed><a title=\"</noembed><img src=x onerror=1>\">a</noembed>",
        "<xmp>a</xmp>",
        "<title>a</title>",
        "<image src=a>",
        "<applet></applet>",
        "<frameset></frameset>",
        "<meta http-equiv=refresh content=\"0;url=a\">",
        "<base href=a>",
        "<link rel=stylesheet href=a>",
    ] {
        assert_eq!(keep_of(label), Keep::Never, "{label}");
    }
}

#[test]
fn a_numeric_reference_that_a_browser_reads_and_the_decoder_does_not_keeps_the_label_out() {
    for value in ["&#106avascript:x", "javascript&#58a;x", "&#x6a avascript:x", "&#00000000000000000000000000000000106;avascript:x", "&#106"] {
        let label = format!("<a href=\"{value}\">a</a>");
        assert_eq!(keep_of(&label), Keep::Never, "{label}");
    }
    assert_eq!(keep_of("<a title=\"a&#10;b\" href=\"https://a/?q=&#x41;\">a</a>"), Keep::Markup);
}

#[test]
fn a_tag_with_more_attributes_than_are_read_keeps_the_label_out() {
    let mut label = String::from("<p");
    (0..16).for_each(|n| label.push_str(&format!(" a{n}=1")));
    assert_eq!(keep_of(&format!("{label}>a</p>")), Keep::Markup);
    assert_eq!(keep_of(&format!("{label} b=1>a</p>")), Keep::Never);
}

#[test]
fn markup_that_a_browser_would_cut_otherwise_keeps_the_label_out() {
    for label in [
        // An end tag with an attribute: a browser reads the quoted value over the next tag, and the image after it is live.
        "</p a=\"><b x='\"><img src=y onerror=z()>'>",
        "</p a=\"1\">",
        // A name that a browser reads longer than a tokenizer of names does.
        "<a\"><hr>",
        "<b<i>x",
        // A stray `=` or quote before an attribute, and attributes with nothing between them.
        "<p =x>a</p>",
        "<p a=\"1\"b=\"2\">a</p>",
        "<p a=\"<hr>\">a</p>",
        "<p a=b\"c>a</p>",
        "<br / >",
    ] {
        assert_eq!(keep_of(label), Keep::Never, "{label}");
    }
}

#[test]
fn an_attribute_or_a_style_that_loads_something_keeps_the_label_out() {
    for label in [
        "<table background=\"a\"></table>",
        "<a ping=\"b\" href=\"https://a\">a</a>",
        "<div style=\"background:image-set('a' 1x)\">a</div>",
        "<div style=\"x:expression(1)\">a</div>",
        "<div style=\"a:&lpar;\\75rl\">a</div>",
    ] {
        assert_eq!(keep_of(label), Keep::Never, "{label}");
    }
    assert_eq!(keep_of("<o:p></o:p><br /><hr/><font color=red data-x=1>a</font>"), Keep::Markup);
}

#[test]
fn a_character_that_the_reader_drops_keeps_the_label_out() {
    for label in ["<b>a\u{202e}b</b>", "<b>a&#x202E;b</b>", "<b>a&#8294;b</b>", "<b title=\"&#x2066;\">a</b>", "<b>a&#8238 b</b>", "<b>a&#1;b</b>"] {
        assert_eq!(keep_of(label), Keep::Never, "{label}");
    }
    assert_eq!(keep_of("<b>a&#10;b</b>"), Keep::Markup);
}

#[test]
fn the_addresses_of_a_label_are_read_as_a_browser_reads_them() {
    let label = "<a href=\"https://a.example/?x=1&amp;y=2\">a</a><A HREF=' mailto:b@c.example '>b</A>";
    assert_eq!(addresses_of(label), ["https://a.example/?x=1&y=2", "mailto:b@c.example"]);
    assert!(addresses_of("<b>a</b>").is_empty());
}

#[test]
fn a_placeholder_that_could_write_into_a_tag_is_found() {
    for label in ["<p style=\"%x%\">a</p>", "<p %x%>a</p>", "<b>%date{'<img>'}%</b>"] {
        assert!(placeholder_in_tag(label), "{label}");
    }
    assert!(!placeholder_in_tag("<b>50% and %name%</b>"));
}
