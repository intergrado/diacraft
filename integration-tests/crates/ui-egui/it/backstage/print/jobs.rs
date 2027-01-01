//! The jobs a Print sends to a printer, or holds on the way to a PDF: what is in each, the papers and collated copies, cancelling, a spooler that
//! is slow and a printer that refuses.

use diacraft_ui_egui::PreviewHold;

use super::*;

#[test]
fn print_sends_the_pdf_of_every_sheet_to_the_printer_with_the_settings_chosen() {
    let service = Arc::new(office());
    let dir = TempDir::new("print-job");
    let mut w = window_on(drawing(&dir, &[("First", &SHEET), ("Second", &SHEET)]), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    open_print(&mut w);
    w.rest();
    let before = untouched(&w);
    // Three copies, from the buttons; black and white, from its button; two-sided on the long edge, from the box.
    press(&mut w, "print.copies.up");
    press(&mut w, "print.copies.up");
    press(&mut w, "print.color.grayscale");
    press(&mut w, "print.duplex");
    press(&mut w, "print.duplex.long");
    w.rest();
    let s = state(&w);
    assert_eq!((s["copies"].as_u64(), s["color"].as_str(), s["two_sided"].as_str()), (Some(3), Some("grayscale"), Some("long")));
    assert!(enabled(&w, "print.collate"), "several copies can be collated");
    press(&mut w, "print.start");
    w.rest();
    let jobs = service.jobs();
    assert_eq!(jobs.len(), 1, "both pages are one paper, so one job");
    let (pdf, job) = &jobs[0];
    assert!(pdf.starts_with(b"%PDF-"));
    assert_eq!(pdf_pages(pdf), 2, "a page for each sheet");
    assert_eq!(
        *job,
        PrintJob {
            printer: Some("Office".to_owned()),
            title: "print.vsdx".to_owned(),
            copies: 3,
            collate: true,
            duplex: Duplex::LongEdge,
            grayscale: true,
            paper: Some((8.5, 11.0))
        }
    );
    assert_eq!(w.state().notice(), Some("Sent print.vsdx to Office laser: 2 sheets. (request id is Office-1)"));
    assert!(w.state().open_error().is_none());
    assert_eq!(untouched(&w), before, "printing changes nothing in the drawing");
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn sheets_of_different_papers_go_as_a_job_for_each_run_in_order() {
    let service = Arc::new(office());
    let dir = TempDir::new("print-papers");
    let mut w = window_on(two_papers(&dir), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    run_command(&mut w, "window.backstage", json!({"page": "Print"}));
    w.rest();
    assert_eq!(state(&w)["sheets"], 2);
    press(&mut w, "print.start");
    w.rest();
    let jobs = service.jobs();
    assert_eq!(jobs.len(), 2, "Letter, then A4");
    assert!(jobs.iter().all(|(pdf, _)| pdf_pages(pdf) == 1));
    // Letter sideways is 792 by 612 points; A4 is 595.27 by 841.89.
    let media = |pdf: &[u8]| {
        let text = String::from_utf8_lossy(pdf).into_owned();
        let at = text.find("/MediaBox[").unwrap();
        text[at..].split(']').next().unwrap().to_owned()
    };
    assert_eq!(media(&jobs[0].0), "/MediaBox[0 0 792 612");
    assert!(media(&jobs[1].0).starts_with("/MediaBox[0 0 595.27"), "{}", media(&jobs[1].0));
    assert!(jobs[1].1.paper.is_some_and(|(a, b)| (a * 25.4 - 210.0).abs() < 1e-6 && (b * 25.4 - 297.0).abs() < 1e-6), "the A4 run names A4");
    assert_eq!(w.state().notice(), Some("Sent print.vsdx to Office laser: 2 sheets in 2 jobs. (request id is Office-1; request id is Office-2)"));
}

#[test]
fn collated_copies_of_papers_go_as_one_job_for_each_run_and_copy_in_order() {
    let service = Arc::new(office());
    let dir = TempDir::new("print-collate-papers");
    let a4: &[(&str, &str)] =
        &[("PageWidth", "7"), ("PageHeight", "10"), ("PaperKind", "9"), ("PageLeftMargin", "0.25"), ("PageRightMargin", "0.25")];
    let mut w = window_on(drawing(&dir, &[("A4", a4), ("Letter", &SHEET)]), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.copies.up");
    w.rest();
    assert_eq!((state(&w)["copies"].as_u64(), state(&w)["collate"].as_bool()), (Some(2), Some(true)));
    press(&mut w, "print.start");
    w.rest();
    let jobs = service.jobs();
    assert_eq!(jobs.len(), 4, "one job for each run and copy");
    let papers: Vec<&str> = jobs
        .iter()
        .map(|(_, job)| match job.paper {
            Some((a, b)) if (a * 25.4 - 210.0).abs() < 1e-6 && (b * 25.4 - 297.0).abs() < 1e-6 => "A4",
            Some((a, b)) if (a - 8.5).abs() < 1e-6 && (b - 11.0).abs() < 1e-6 => "Letter",
            _ => "other",
        })
        .collect();
    assert_eq!(papers, ["A4", "Letter", "A4", "Letter"]);
    assert!(jobs.iter().all(|(_, job)| job.copies == 1), "one copy each: {:?}", jobs.iter().map(|(_, job)| job.copies).collect::<Vec<_>>());
    assert!(jobs.iter().all(|(pdf, _)| pdf_pages(pdf) == 1));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn collated_copies_of_papers_say_the_sheets_of_one_copy_and_every_job() {
    let dir = TempDir::new("print-collate-sheets-one");
    let one = Arc::new(office());
    let mut w = window_on(two_papers(&dir), [1280.0, 800.0], Some(Arc::clone(&one)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    w.rest();
    let single = w.state().notice().expect("the one-copy print is told").to_owned();
    assert!(single.contains(": 2 sheets in 2 jobs."), "{single}");
    assert_eq!(one.jobs().len(), 2);

    let dir = TempDir::new("print-collate-sheets-two");
    let two = Arc::new(office());
    let mut w = window_on(two_papers(&dir), [1280.0, 800.0], Some(Arc::clone(&two)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.copies.up");
    w.rest();
    press(&mut w, "print.start");
    w.rest();
    let notice = w.state().notice().expect("the two-copy print is told").to_owned();
    assert!(notice.contains(": 2 sheets in 4 jobs."), "the notice keeps the sheets of one copy: {notice}");
    let jobs = two.jobs();
    assert_eq!(jobs.len(), 4);
    assert!(jobs.iter().all(|(_, job)| job.copies == 1));
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn cancelling_a_held_pdf_print_leaves_no_file_and_says_it_was_not_printed() {
    let dir = TempDir::new("print-cancel-pdf");
    let target = dir.file("plan.pdf");
    let hold = PreviewHold::closed();
    let held = Arc::clone(&hold);
    let app = DiacraftApp::new(blank(), None).with_inline_pictures(bundled_drawer()).with_print_hold(held);
    let mut w = fast_window(app, [1280.0, 800.0]);
    w.rest();
    w.state_mut().execute("print.set", &json!({"printer": "pdf"})).unwrap();
    open_print(&mut w);
    w.rest();
    w.state_mut().execute("print.start", &json!({"path": target.to_str().unwrap()})).unwrap();
    for _ in 0..10 {
        w.step();
        if w.state().printing_now() {
            break;
        }
    }
    assert!(w.state().printing_now(), "the PDF print is under way");
    assert!(w.state().element("print.cancel").is_some_and(|c| c.enabled));
    press(&mut w, "print.cancel");
    hold.open();
    w.rest();
    assert!(!target.exists(), "a cancelled PDF print writes no file");
    let words = w.state().open_error().expect("the end of the print is told").to_owned();
    assert!(words.contains("was not printed to plan.pdf"), "{words}");
    assert!(!w.state().printing_now());
    assert_eq!(w.state().ui_panics(), 0);
}

#[test]
fn current_page_prints_only_the_page_on_view() {
    let service = Arc::new(office());
    let dir = TempDir::new("print-current");
    let mut w = window_on(two_papers(&dir), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    run_command(&mut w, "page.select", json!({"id": 2}));
    open_print(&mut w);
    w.rest();
    assert_eq!(state(&w)["sheets"], 2);
    press(&mut w, "print.pages.current");
    w.rest();
    assert_eq!((state(&w)["pages"].as_str(), state(&w)["sheets"].as_u64()), (Some("current"), Some(1)));
    press(&mut w, "print.start");
    w.rest();
    let jobs = service.jobs();
    assert_eq!(jobs.len(), 1);
    assert_eq!(pdf_pages(&jobs[0].0), 1);
    assert!(String::from_utf8_lossy(&jobs[0].0).contains("/MediaBox[0 0 595.27"), "the second page's paper, A4");
}

#[test]
fn a_job_waiting_on_the_spooler_holds_no_frame_and_can_be_cancelled() {
    let gate = Gate::shut();
    let service = Arc::new(Fake { submitting: Some(Arc::clone(&gate)), ..office() });
    let mut w = window_on(blank(), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    // The spooler has the job and has not answered: the window draws on, says what it is doing, and offers Cancel.
    for _ in 0..10 {
        w.step();
    }
    assert!(w.state().printing_now());
    assert!(w.state().notice().is_some_and(|n| n.starts_with("Sending ")), "{:?}", w.state().notice());
    assert!(w.state().element("print.cancel").is_some_and(|c| c.enabled));
    assert!(w.state().element("print.start").is_none(), "Print gives way to Cancel while the job goes");
    // Cancelled before it reaches the spooler: nothing is sent, and the person is told.
    press(&mut w, "print.cancel");
    w.rest();
    assert!(service.jobs().is_empty());
    let words = w.state().open_error().expect("the end is shown").to_owned();
    assert!(words.contains("was not printed to Office laser") && words.contains("cancel"), "{words}");
    assert!(!w.state().printing_now());
    assert!(enabled(&w, "print.start"), "the button is back");
}

/// The notice of a job under way ("Sending ... to ...") has no lifetime of its own: it stays while the job runs, however long the window's clock goes
/// on (the status bar shows the state of a print in the background), and it goes when the job ends with no notice of its own
/// (a cancelled job is told in the banner). Left standing it would stay for good: a notice never expires.
#[test]
fn the_notice_of_a_job_stays_while_the_job_runs_and_goes_with_it() {
    let gate = Gate::shut();
    let service = Arc::new(Fake { submitting: Some(Arc::clone(&gate)), ..office() });
    let mut w = window_on(blank(), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().printing_now());
    w.advance(Duration::from_secs(60));
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().notice().is_some_and(|n| n.starts_with("Sending ")), "a minute on, the job still goes: {:?}", w.state().notice());
    press(&mut w, "print.cancel");
    w.rest();
    assert!(!w.state().printing_now() && w.state().open_error().is_some(), "the job ended, and the banner says how");
    assert_eq!(w.state().notice(), None, "and its notice went with it");
}

#[test]
fn a_job_that_is_let_through_ends_in_the_window_and_the_notice_says_so() {
    let gate = Gate::shut();
    let service = Arc::new(Fake { submitting: Some(Arc::clone(&gate)), ..office() });
    let mut w = window_on(blank(), [1280.0, 800.0], Some(Arc::clone(&service)), None);
    open_print(&mut w);
    w.rest();
    press(&mut w, "print.start");
    for _ in 0..5 {
        w.step();
    }
    assert!(w.state().printing_now());
    gate.release();
    w.rest();
    assert!(!w.state().printing_now());
    assert_eq!(service.jobs().len(), 1);
    assert_eq!(w.state().notice(), Some("Sent Drawing1 to Office laser: 1 sheet. (request id is Office-1)"));
    assert_eq!(state(&w)["last"], "Sent Drawing1 to Office laser: 1 sheet. (request id is Office-1)");
}

#[test]
fn a_printer_that_refuses_is_told_in_words_and_the_drawing_is_as_it_was() {
    let service = Arc::new(Fake { refuses: Some("the printer is offline".to_owned()), ..office() });
    let mut w = window_on(blank(), [1280.0, 800.0], Some(service), None);
    open_print(&mut w);
    w.rest();
    let before = untouched(&w);
    press(&mut w, "print.start");
    w.rest();
    let words = w.state().open_error().expect("a refusal is shown over the drawing").to_owned();
    assert_eq!(words, "Drawing1 was not printed to Office laser. The printer is offline.");
    assert!(!words.contains("print.start") && !words.contains("::"), "{words}");
    assert_eq!(untouched(&w), before);
    assert_eq!(state(&w)["last"], words.as_str());
    assert!(w.state().element("open-error.dismiss").is_none(), "the Print page says how its print ended, so no card says it a second time over it");
}
