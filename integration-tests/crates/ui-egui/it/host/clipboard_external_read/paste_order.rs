//! Words or a picture: the program that copied says by the order in which it lists its formats. The lists are those that programs offer, with
//! words and bytes of the tests' own.

use diacraft_clipboard::Format;
use diacraft_engine::external::Content;
use diacraft_ui_egui::system_clipboard::{Platform, cf_html};

use crate::host::clipboard_external::png;
use crate::host::clipboard_external_read::{Clip, dib, emf, external, picture, svg, words};

const RICH: &str = "Rich Text Format";
const HTML: &str = "HTML Format";
const PLAIN: &str = "CF_UNICODETEXT";
const METAFILE: &str = "CF_ENHMETAFILE";

/// Rich text of one word.
fn rtf(word: &str) -> Vec<u8> {
    format!(r"{{\rtf1 {{\b {word}}}}}").into_bytes()
}

/// Pastes what a clipboard of Windows that lists `list` holds: the word `word` of one of its formats.
fn gives_the_words(case: &str, list: &[(&str, &[u8])], word: &str) {
    let mut clip = Clip::new(Platform::Windows, list);
    assert_eq!(words(&mut clip).trim_end(), word, "{case}: {:?}", clip.asked);
}

/// The lists of the programs whose words are pasted, each with the word of the format that gives it.
#[test]
fn a_list_with_words_before_its_first_picture_gives_the_words() {
    let (e, rich, html) = (emf(), rtf("rich"), cf_html("<p>marked</p>"));
    gives_the_words("a word processor, a mail", &[(RICH, &rich), (HTML, &html), (PLAIN, b"plain"), (METAFILE, &e)], "rich");
    gives_the_words("the same with the HTML first", &[(HTML, &html), (RICH, &rich), (PLAIN, b"plain"), (METAFILE, &e)], "rich");
    gives_the_words("a web page", &[(HTML, &html), (PLAIN, b"plain")], "marked");
    gives_the_words("an open text of a drawing program", &[(RICH, &rich), (PLAIN, b"plain")], "rich");
    gives_the_words("rich text first, HTML after the picture", &[(RICH, &rich), (METAFILE, &e), (HTML, &html)], "rich");
    gives_the_words("HTML first, rich text after the picture", &[(HTML, &html), (METAFILE, &e), (RICH, &rich)], "rich");
}

/// The words that come before a picture come with the formats of the rich text.
#[test]
fn the_words_before_a_picture_keep_their_formats() {
    let (e, rich, html) = (emf(), rtf("rich"), cf_html("<p>marked</p>"));
    let mut clip = Clip::new(Platform::Windows, &[(RICH, &rich), (HTML, &html), (METAFILE, &e)]);
    let read = external(&mut clip);
    assert!(format!("{read:?}").contains("bold: Some(true)"), "{read:?}");
}

/// Where a picture is listed first, a picture is pasted, also where one is a form that is not read; plain text beside it is not taken.
#[test]
fn a_list_with_a_picture_first_gives_a_picture() {
    let (e, p, d, rich, html) = (emf(), png(2, 2), dib(), rtf("rich"), cf_html("<p>marked</p>"));
    let none: &[u8] = b"?";
    let cells: &[(&str, &[u8])] = &[
        (METAFILE, &e),
        ("CF_BITMAP", none),
        ("Biff12", none),
        ("Biff8", none),
        ("Biff5", none),
        ("XML Spreadsheet", none),
        (HTML, &html),
        (PLAIN, b"plain"),
        ("Csv", none),
        (RICH, &rich),
    ];
    let shape: &[(&str, &[u8])] = &[("Shapes Of Another Program", none), (PLAIN, b"plain"), (METAFILE, &e)];
    let unnamed: &[(&str, &[u8])] = &[(METAFILE, &e), (HTML, &html), (RICH, &rich)];
    for (case, list) in [("nine cells of a spreadsheet", cells), ("a shape with words", shape), ("no names of a spreadsheet", unnamed)] {
        let mut clip = Clip::new(Platform::Windows, list);
        assert_eq!(picture(&mut clip), e, "{case}: {:?}", clip.asked);
    }
    for unread in ["format 2", "CF_BITMAP", "format 3", "format 6"] {
        let mut clip = Clip::new(Platform::Windows, &[(unread, none), (RICH, &rich), ("CF_DIB", &d)]);
        // The bitmap is the one asked for, and it is kept as the PNG it is read into.
        assert!(picture(&mut clip).starts_with(b"\x89PNG"), "{unread}: {:?}", clip.asked);
        assert_eq!(clip.asked, [Format::Dib], "{unread}");
    }
    for (platform, image, markup) in [(Platform::Mac, "public.png", "public.html"), (Platform::Unix, "image/png", "text/html")] {
        let mut clip = Clip::new(platform, &[(image, &p), (markup, b"<p>marked</p>")]);
        assert_eq!(picture(&mut clip), p, "{platform:?}: {:?}", clip.asked);
        let mut clip = Clip::new(platform, &[(markup, b"<p>marked</p>"), (image, &p)]);
        assert_eq!(words(&mut clip), "marked", "{platform:?}: {:?}", clip.asked);
    }
}

/// A shape of a presentation program, a chart and a picture copied in a word processor offer no words: the order of the pictures decides.
#[test]
fn a_list_with_no_words_at_all_goes_by_the_order_of_the_pictures() {
    let (e, p) = (emf(), png(2, 2));
    let shapes = svg("<rect width='96' height='48' fill='#f80'/>");
    let mut clip = Clip::new(Platform::Windows, &[("image/svg+xml", &shapes), ("PNG", &p), (METAFILE, &e)]);
    assert!(matches!(external(&mut clip).content, Content::Shapes(_)), "a shape of a presentation program: {:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[("image/svg+xml", &shapes), (METAFILE, &e)]);
    assert!(matches!(external(&mut clip).content, Content::Shapes(_)), "a chart, a picture: {:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[("PNG", &p), (METAFILE, &e)]);
    assert_eq!(picture(&mut clip), e, "a chart, a picture: {:?}", clip.asked);
}

/// HTML that is only a picture, or a link to one, holds no words: the next format of the list is looked at.
#[test]
fn html_that_is_only_a_picture_holds_no_words() {
    let (e, p, rich) = (emf(), png(2, 2), rtf("rich"));
    let linked = cf_html("<img src=http://x.test/a.png>");
    let inside =
        cf_html("<img src='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='>");
    let mut clip = Clip::new(Platform::Windows, &[(HTML, &linked), (PLAIN, b"plain"), (METAFILE, &e)]);
    assert_eq!(picture(&mut clip), e, "{:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[(HTML, &linked), (METAFILE, &e), (RICH, &rich)]);
    assert_eq!(picture(&mut clip), e, "the rich text stands after the picture: {:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[(HTML, &linked), (RICH, &rich), (METAFILE, &e)]);
    assert_eq!(words(&mut clip), "rich", "{:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[(HTML, &inside), (RICH, &rich), (METAFILE, &e)]);
    assert_eq!(words(&mut clip), "rich", "{:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[(HTML, &inside), (METAFILE, &e)]);
    assert_eq!(picture(&mut clip), e, "{:?}", clip.asked);
    // A rich text that is broken gives way to the HTML beside it.
    let cf = cf_html("<p>marked</p>");
    let mut clip = Clip::new(Platform::Windows, &[("PNG", &p), (HTML, &cf), (RICH, b"{\\rtf1 never closed")]);
    assert_eq!(picture(&mut clip), p, "{:?}", clip.asked);
    let mut clip = Clip::new(Platform::Windows, &[(RICH, b"{\\rtf1 never closed"), (HTML, &cf), ("PNG", &p)]);
    assert_eq!(words(&mut clip), "marked", "{:?}", clip.asked);
}

/// Rich text as a word processor writes it: a font table, a color table, a style sheet, list tables, a theme, the color scheme, the latent styles and a data
/// store, each in a destination that a reader passes over, tens of kilobytes of them round one sentence (RTF 1.9.1, "Destinations").
fn processor_rtf(sentence: &str) -> Vec<u8> {
    let styles: String = (1..=200)
        .map(|n| {
            format!(
                r"{{\s{n}\ql \li0\ri0\sa160\sl259\slmult1\widctlpar\wrapdefault\aspalpha\aspnum\faauto\adjustright\rin0\lin0\itap0 \rtlch\fcs1 \af31507\afs22 \ltrch\fcs0 \fs22\lang1033\cgrid \sbasedon0 \snext{n} \sqformat Heading {n};}}"
            )
        })
        .collect();
    let lists: String = (1..=40)
        .map(|n| {
            format!(
                r"{{\list\listtemplateid{n}\listhybrid{{\listlevel\levelnfc23\levelnfcn23\leveljc0\levelfollow0\levelstartat1{{\leveltext\'01\u8226 ?;}}{{\levelnumbers;}}\f1\fbias0 \fi-360\li720}}{{\listname ;}}\listid{n}}}"
            )
        })
        .collect();
    let theme = "504b0304140006000800".repeat(2_000);
    let head = r"{\rtf1\adeflang1025\ansi\ansicpg1252\uc1\adeff31507\deff0\stshfdbch31506\stshfloch31506";
    let fonts = r"{\fonttbl{\f0\fbidi \froman\fcharset0\fprq2{\*\panose 02020603050405020304}Times New Roman;}{\f1\fbidi \froman\fcharset2\fprq2{\*\panose 05050102010706020507}Symbol;}}{\colortbl;\red0\green0\blue0;\red200\green30\blue30;}";
    let tables = format!(
        r"{{\*\defchp \fs22 }}{{\*\defpap \ql \li0\ri0\sa160\sl259\slmult1 }}{{\stylesheet{styles}}}{{\*\listtable{lists}}}{{\*\listoverridetable{{\listoverride\listid1\listoverridecount0\ls1}}}}{{\*\rsidtbl \rsid1\rsid2}}{{\info{{\author a}}}}"
    );
    let body = format!(
        r"\paperw12240\paperh15840{{\*\pnseclvl1\pnucrm\pnstart1{{\pntxta .}}}}\pard\plain \ltrpar\ql \li0\ri0\sa160\sl259\slmult1\widctlpar\itap0 \rtlch\fcs1 \af31507 \ltrch\fcs0 \f0\fs22 {{\rtlch\fcs1 \af31507 \ltrch\fcs0 \insrsid1 {sentence}}}{{\rtlch\fcs1 \af31507 \ltrch\fcs0 \insrsid1 \par }}"
    );
    let tail = format!(
        r"{{\*\themedata {theme}}}{{\*\colorschememapping 3c3f786d6c}}{{\*\latentstyles\lsdstimax376\lsdlockeddef0{{\lsdlockedexcept \lsdqformat1 \lsdpriority0 \lsdlocked0 Normal;}}}}{{\*\datastore 0105000002000000}}}}"
    );
    format!("{head}{fonts}{tables}{body}{tail}").into_bytes()
}

/// The head of a document as a word processor writes it: a style block of tens of kilobytes.
fn processor_head() -> String {
    let styles: String = (1..=300)
        .map(|n| {
            format!(
                "p.MsoStyle{n}, li.MsoStyle{n} {{mso-style-name:\"Heading {n}\"; margin:0in; font-size:11.0pt; font-family:\"Times New Roman\",serif;}}\r\n"
            )
        })
        .collect();
    format!("<head>\r\n<meta http-equiv=Content-Type content=\"text/html; charset=utf-8\">\r\n<style>\r\n<!--\r\n{styles}-->\r\n</style>\r\n</head>")
}

/// The sentence in a paragraph of a word processor's class.
fn processor_paragraph(sentence: &str) -> String {
    format!("<p class=MsoNormal><b><span style='color:#C81E1E'>{sentence}</span></b></p>")
}

/// Windows' `HTML Format` of `head` and `fragment`: the header of byte offsets, then the document with the fragment between its two comments.
fn processor_html_format(head: &str, fragment: &str) -> Vec<u8> {
    let before = format!("<html>\r\n{head}\r\n<body lang=EN-US style='tab-interval:.5in'>\r\n<!--StartFragment-->");
    let after = "<!--EndFragment-->\r\n</body>\r\n</html>";
    let header = |start: usize, end: usize, from: usize, to: usize| {
        format!("Version:1.0\r\nStartHTML:{start:010}\r\nEndHTML:{end:010}\r\nStartFragment:{from:010}\r\nEndFragment:{to:010}\r\n")
    };
    let start = header(0, 0, 0, 0).len();
    let from = start + before.len();
    let to = from + fragment.len();
    let end = to + after.len();
    let mut out = format!("{}{before}{fragment}{after}", header(start, end, from, to)).into_bytes();
    out.push(0);
    out
}

/// HTML with words and a picture inside it gives the words, and one note says that the picture was left out.
#[test]
fn html_with_words_and_a_picture_inside_gives_the_words() {
    let e = emf();
    let both = cf_html(
        "<p>Quillet</p><img src='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mNkYPhfDwAChwGA60e6kgAAAABJRU5ErkJggg=='>",
    );
    let mut clip = Clip::new(Platform::Windows, &[(HTML, &both), (PLAIN, b"plain"), (METAFILE, &e)]);
    let read = external(&mut clip);
    assert_eq!(read.content, Content::Text("Quillet".into()), "{:?}", clip.asked);
    assert_eq!(read.notes.len(), 1, "{:?}", read.notes);
}

/// A word processor's own rich text and HTML, with all that it puts round one sentence, give the words though pictures of them are offered.
#[test]
fn a_sentence_of_a_word_processor_comes_as_words_beside_its_pictures() {
    let sentence = "The quick brown fox jumps over the lazy dog.";
    let e = emf();
    let rtf = processor_rtf(sentence);
    let marked = processor_html_format(&processor_head(), &processor_paragraph(sentence));
    assert!(rtf.len() > 60_000 && marked.len() > 30_000, "{} {}", rtf.len(), marked.len());
    let mut clip = Clip::new(Platform::Windows, &[(RICH, &rtf), (HTML, &marked), (PLAIN, b"plain"), (METAFILE, &e)]);
    assert_eq!(words(&mut clip).trim_end(), sentence);
    let mut clip = Clip::new(Platform::Windows, &[(RICH, &rtf), ("PNG", &png(2, 2))]);
    assert_eq!(words(&mut clip).trim_end(), sentence, "rich text alone");

    let document = format!(
        "<html>\r\n{}\r\n<body lang=EN-US>\r\n<!--StartFragment-->{}<!--EndFragment-->\r\n</body>\r\n</html>",
        processor_head(),
        processor_paragraph(sentence)
    );
    let mut clip = Clip::new(Platform::Unix, &[("text/html", document.as_bytes()), ("image/png", &png(2, 2))]);
    assert_eq!(words(&mut clip).trim_end(), sentence, "a whole document with its style block");
}
