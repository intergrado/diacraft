use super::seams::all;
use super::*;

/// All the pictures together are at most 600,000 bytes: the browser downloads them with the program.
#[test]
fn the_pictures_together_are_within_the_cap() {
    let total: usize = all().map(|(_, png)| png.len()).sum();
    assert!(total <= 600_000, "the pictures of the templates take {total} bytes, past the cap of 600,000");
    assert!(all().count() > 0, "the table holds pictures");
}

/// Every picture reads, in the generator's layout, on the frame's paper, and is no blank paper; each is a template the catalogue lists, once.
#[test]
fn every_picture_reads_as_two_sizes_of_a_drawing_on_the_frames_paper() {
    let listed: Vec<&str> = diacraft_engine::template::templates().iter().map(|t| t.id).collect();
    let mut seen = std::collections::HashSet::new();
    for (id, bytes) in all() {
        assert!(listed.contains(&id), "{id} is not a template the catalogue lists");
        assert!(seen.insert(id), "{id} has two pictures");
        let (once, twice) = decode(bytes).unwrap_or_else(|| panic!("{id}: the picture does not read"));
        assert_eq!((once.size, twice.size), (ONCE, TWICE), "{id}");
        let paper = crate::theme::folio::PAPER;
        for image in [&once, &twice] {
            assert_eq!(image.pixels[0], paper, "{id}: the corner is the frame's paper");
            // A diagram of thin lines draws few pixels (a schematic, a checklist): more than one in a hundred is no blank sheet.
            let drawn = image.pixels.iter().filter(|p| **p != paper).count();
            assert!(drawn * 100 > image.pixels.len(), "{id}: only {drawn} pixels are drawn");
        }
    }
}

/// Every template the catalogue lists has its picture, but the Blank drawing, which keeps its plain page.
#[test]
fn every_template_but_the_blank_drawing_has_a_picture() {
    let missing: Vec<&str> =
        diacraft_engine::template::templates().iter().map(|t| t.id).filter(|id| *id != "blank_drawing" && png(id).is_none()).collect();
    assert!(missing.is_empty(), "templates with no picture: {missing:?}");
    assert!(png("blank_drawing").is_none(), "the Blank drawing keeps its plain page");
}

#[test]
fn bytes_that_are_no_picture_of_the_layout_read_as_none() {
    assert!(decode(b"not a picture").is_none());
    let mut bytes = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut bytes, 4, 4);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&[200; 48]).unwrap();
    }
    assert!(decode(&bytes).is_none(), "a PNG of another size");
    assert!(png("no_such_template").is_none());
}

/// On a tile at 100% the small picture is shown at its own pixels, at 200% the large one at its own, and on the larger window of the detail, or at 125%,
/// the large one fitted to the window.
#[test]
fn the_size_that_fits_is_shown() {
    let tile = Rect::from_min_size(pos2(0.0, 0.0), vec2(114.56, 72.96));
    assert_eq!(shown_size(tile, 1.0), (vec2(112.0, 70.0), false));
    assert_eq!(shown_size(tile, 2.0), (vec2(112.0, 70.0), true));
    let (size, twice) = shown_size(tile, 1.25);
    assert!(twice && (size.x - 114.56).abs() < 0.01, "{size:?}");
    let detail = Rect::from_min_size(pos2(0.0, 0.0), vec2(179.0, 114.0));
    let (size, twice) = shown_size(detail, 1.0);
    assert!(twice && (size.x - 179.0).abs() < 0.01 && (size.y - 179.0 / 1.6).abs() < 0.01, "{size:?}");
    let small = Rect::from_min_size(pos2(0.0, 0.0), vec2(40.0, 25.0));
    assert_eq!(shown_size(small, 1.0), (vec2(40.0, 25.0), false), "a window smaller than the small picture shows it fitted");
}

/// The file the web build fetches is the header and then the pictures, to the byte, and each picture is found in it by its template.
#[test]
fn the_file_of_the_pictures_names_each_template_with_its_place_and_holds_them_in_order() {
    let file = pack::pack(&[("one", b"abc"), ("two", b""), ("three", b"de")]);
    assert_eq!(file, b"diacraft-previews 1\none\t0\t3\ntwo\t3\t0\nthree\t3\t2\n\nabcde");
    assert_eq!(pack::find(&file, "one"), Some(&b"abc"[..]));
    assert_eq!(pack::find(&file, "two"), Some(&b""[..]));
    assert_eq!(pack::find(&file, "three"), Some(&b"de"[..]));
    assert_eq!(pack::find(&file, "four"), None, "a template it does not name");
    assert_eq!(pack::find(&file, "on"), None, "a part of a name");
}

/// The file the program makes holds every picture of the table, each as it is.
#[test]
fn the_file_of_the_programs_pictures_holds_each_of_them() {
    let file = file();
    for (id, png) in all() {
        assert_eq!(pack::find(&file, id), Some(png), "{id}");
    }
}

/// A file that says a place that is not in it, one that is cut, one of another kind and one of too many lines give no picture, and nothing panics.
#[test]
fn a_file_with_a_wrong_offset_or_length_or_no_end_of_header_gives_no_picture() {
    let good = pack::pack(&[("one", b"abc")]);
    for (what, file) in [
        ("an offset past the end", &b"diacraft-previews 1\none\t100\t1\n\nabc"[..]),
        ("a length past the end", b"diacraft-previews 1\none\t1\t100\n\nabc"),
        ("an offset and a length that overflow", b"diacraft-previews 1\none\t18446744073709551615\t2\n\nabc"),
        ("an offset that is no number", b"diacraft-previews 1\none\t-1\t1\n\nabc"),
        ("a line with no length", b"diacraft-previews 1\none\t0\n\nabc"),
        ("no empty line", b"diacraft-previews 1\none\t0\t3\n"),
        ("another file", b"<html>Not found</html>"),
        ("another version", b"diacraft-previews 2\none\t0\t3\n\nabc"),
        ("nothing", b""),
    ] {
        assert_eq!(pack::find(file, "one"), None, "{what}");
    }
    assert_eq!(pack::find(&good[..good.len() - 1], "one"), None, "a file cut short");
    let endless: Vec<u8> = [&b"diacraft-previews 1\n"[..], &b"x\t0\t0\n".repeat(pack::MAX_PICTURES + 1), b"one\t0\t0\n\n"].concat();
    assert_eq!(pack::find(&endless, "one"), None, "a header past the limit is not read");
}
