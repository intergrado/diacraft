use super::*;

const UP: Change = Change { scale: Scale { paper: 1, drawing: 50 }, way: Way::ToDrawing };
const DOWN: Change = Change { scale: Scale { paper: 1, drawing: 50 }, way: Way::ToPaper };

type Of = fn(Change, &str) -> Option<String>;

/// `paper` becomes `drawing`, and `drawing` becomes `paper` again.
#[track_caller]
fn both(of: Of, paper: &str, drawing: &str) {
    assert_eq!(of(UP, paper).as_deref(), Some(drawing), "{paper} in the drawing");
    assert_eq!(of(DOWN, drawing).as_deref(), Some(paper), "{drawing} on paper");
}

#[track_caller]
fn stays(of: Of, text: &str) {
    assert_eq!((of(UP, text), of(DOWN, text)), (None, None), "{text}");
}

#[test]
fn a_length_keeps_its_unit() {
    for (paper, drawing) in [("2cm", "100cm"), ("0.25in", "12.5in"), ("-1.5mm", "-75mm"), ("0.1pt", "5pt"), ("3pc", "150pc"), ("1px", "50px")] {
        both(Change::length, paper, drawing);
    }
    for text in ["0cm", "0.000in", "50%", "12", "wide", "", "cm", "1.2.3cm"] {
        stays(Change::length, text);
    }
}

#[test]
fn each_length_of_a_list_is_changed_and_what_is_between_them_stays() {
    both(Change::lengths, "0cm 0.5cm  -1cm", "0cm 25cm  -50cm");
    both(Change::lengths, "(3.5cm -3.5cm 25cm)", "(175cm -175cm 1250cm)");
    stays(Change::lengths, "0cm 0cm");
}

#[test]
fn the_places_of_a_transform_are_changed_and_its_angles_and_factors_stay() {
    both(Change::transform, "rotate (0.5) translate (2cm 3cm)", "rotate (0.5) translate (100cm 150cm)");
    both(Change::transform, "scale(2 2) translate(1cm,2cm) skewX(0.1)", "scale(2 2) translate(50cm,100cm) skewX(0.1)");
    both(Change::transform, "matrix (1 0 0 1 2cm 3cm)", "matrix (1 0 0 1 100cm 150cm)");
    both(Change::transform, "matrix(1 2 3 4 20 30)", "matrix(1 2 3 4 1000 1500)");
    both(Change::transform, "translate (2000 3000)", "translate (100000 150000)");
    for text in ["rotate (1.5707963)", "scale (2 3)", "translate (0cm 0cm)", "", "translate"] {
        stays(Change::transform, text);
    }
}

#[test]
fn the_numbers_of_a_path_are_changed_and_the_flags_of_an_arc_stay() {
    both(Change::path, "M20 30L-4 5h6v-7z", "M1000 1500L-200 250h300v-350z");
    both(Change::path, "M1 2 a3 4 30 1 0 5 6 3 4 30 0 1 5 6", "M50 100 a150 200 30 1 0 250 300 150 200 30 0 1 250 300");
    assert_eq!(UP.path("M.02.04-.06").as_deref(), Some("M1 2-3"));
    assert_eq!(UP.path("m1e2,1").as_deref(), Some("m5000,50"));
    stays(Change::path, "M0 0Z");
    stays(Change::path, "none");
}

#[test]
fn the_numbers_of_a_view_box_are_changed() {
    both(Change::numbers, "0 0 40 6.2", "0 0 2000 310");
    stays(Change::numbers, "0 0 0 0");
}

/// The size in hundredths of a millimetre is the one on paper: a drawing's formula that names it names it so when the file is on paper again.
#[test]
fn the_size_a_formula_names_is_the_one_on_paper() {
    both(Change::formula, "logwidth/2-$0", "(logwidth*1/50)/2-$0");
    both(Change::formula, "min(logwidth,logheight)", "min((logwidth*1/50),(logheight*1/50))");
    // A formula that the drawing itself has, in its own lengths.
    assert_eq!(DOWN.formula("logheight").as_deref(), Some("(logheight*50/1)"));
    assert_eq!(UP.formula("(logheight*50/1)").as_deref(), Some("((logheight*1/50)*50/1)"));
    assert_eq!(DOWN.formula("((logheight*1/50)*50/1)").as_deref(), Some("(logheight*50/1)"));
    for text in ["width/2", "mylogwidth", "logwidth2", "$0 *3"] {
        stays(Change::formula, text);
    }
}

/// The name of an equation is the file's own, and along a side of the view box that is the frame's the size is the box's own number.
#[test]
fn a_size_stays_where_it_is_no_length_on_paper() {
    stays(Change::formula, "?logwidth+?logheight");
    assert_eq!(UP.formula("?logwidth+logwidth").as_deref(), Some("?logwidth+(logwidth*1/50)"));
    for way in [UP, DOWN] {
        assert_eq!(way.formula_beside("logwidth+logheight", (true, true)), None);
    }
    assert_eq!(UP.formula_beside("logwidth+logheight", (true, false)).as_deref(), Some("logwidth+(logheight*1/50)"));
    assert_eq!(UP.formula_beside("logwidth+logheight", (false, true)).as_deref(), Some("(logwidth*1/50)+logheight"));
}
